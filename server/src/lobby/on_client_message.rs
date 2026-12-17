use std::collections::VecDeque;

use crate::{
    game::{
        chat::{ChatMessage, ChatMessageVariant},
        game_client::{GameClient, GameClientLocation},
        phase::PhaseType, settings::MAX_SETUPS_PER_GAME_MODE, player::{PlayerIndex, PlayerInitializeParameters, PlayerReference},
        spectator::{spectator_pointer::{SpectatorIndex, SpectatorPointer},
        SpectatorInitializeParameters}, Game, RejectStartReason
    }, 
    log, packet::{ToClientPacket, ToServerPacket}, 
    room::{name_validation::{self, sanitize_server_name}, RemoveRoomClientResult,
    RoomClientID, RoomState}, strings::TidyableString, vec_map::{vec_map, VecMap},
    websocket_connections::connection::ClientSender
};

use super::{lobby_client::{LobbyClientType, Ready}, Lobby};

pub enum LobbyClientMessageResult {
    StartGame(Box<Game>),
    Close,
    None
}

impl Lobby {
    pub fn on_client_message(&mut self, send: &ClientSender, room_client_id: RoomClientID, incoming_packet: ToServerPacket) -> LobbyClientMessageResult {
        'packet_match: { match incoming_packet {
            ToServerPacket::SendLobbyMessage { text } => {
                let text = text.trim_newline().trim_whitespace().truncate(100);
                if text.is_empty() {break 'packet_match}
                
                let Some(client) = self.clients.get(&room_client_id) else {
                    break 'packet_match
                };
                let name = client.name().clone();

                self.send_to_all(ToClientPacket::AddChatMessages { chat_messages: vec_map![(
                    self.chat_message_index,
                    ChatMessage::new_non_private(
                        ChatMessageVariant::LobbyMessage { sender: name, text }, 
                        crate::game::chat::ChatGroup::All
                    )
                )]});
                self.chat_message_index = self.chat_message_index.saturating_add(1);
            }
            ToServerPacket::SetSpectator { spectator } => {
                if let Some(client) = self.clients.get_mut(&room_client_id) {
                    let name = client.name().clone();
                    client.client_type = if spectator {
                        LobbyClientType::Spectator { name }
                    } else {
                        LobbyClientType::Player { name }
                    };
                }

                self.set_rolelist_length();
                self.send_players();
                self.send_setups_to_all();
            }
            ToServerPacket::SetName{ name } => {
                self.set_player_name(room_client_id, name);
            },
            ToServerPacket::ReadyUp{ ready } => {
                if let Some(player) = self.clients.get_mut(&room_client_id) && player.ready != Ready::Host {
                    player.ready = if ready { Ready::Ready } else { Ready::NotReady }
                }


                let mut ready = Vec::new();
                for client in self.clients.iter() {
                    if client.1.ready == Ready::Ready {
                        ready.push(*client.0);
                    }
                }
                self.send_to_all(ToClientPacket::PlayersReady { ready });
            },
            ToServerPacket::SetRoomName{ name } => {
                if 
                    let Some(client) = self.clients.get(&room_client_id) && 
                    !client.is_host()
                {break 'packet_match};

                let name = sanitize_server_name(name);
                let name = if name.is_empty() {
                    name_validation::DEFAULT_SERVER_NAME.to_string()
                } else {
                    name
                };

                self.name.clone_from(&name);
                
                self.send_to_all(ToClientPacket::RoomName { name })
            },
            ToServerPacket::StartGame => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                
                let mut game_clients: VecMap<RoomClientID, GameClient> = VecMap::new();
                let mut game_player_params = Vec::new();
                let mut game_spectator_params = Vec::new();

                let mut next_player_index: PlayerIndex = 0;
                let mut next_spectator_index: SpectatorIndex = 0;

                for (room_client_id, lobby_client) in self.clients.clone() {
                    
                    game_clients.insert(room_client_id, 
                        if let LobbyClientType::Spectator { .. } = lobby_client.client_type {
                            GameClient {
                                client_location: GameClientLocation::Spectator(SpectatorPointer::new(next_spectator_index)),
                                host: lobby_client.is_host(),
                                last_message_times: VecDeque::new(),
                            }
                        } else {
                            GameClient {
                                client_location: GameClientLocation::Player(unsafe { PlayerReference::new_unchecked(next_player_index) }),
                                host: lobby_client.is_host(),
                                last_message_times: VecDeque::new(),
                            }
                        }
                    );
                    
                    match lobby_client.client_type {
                        LobbyClientType::Player { ref name } => {
                            game_player_params.push(PlayerInitializeParameters{
                                host: lobby_client.is_host(),
                                connection: lobby_client.connection,
                                name: name.clone(),
                            });
                            if let Some(new_player_index) = next_player_index.checked_add(1) {
                                next_player_index = new_player_index;
                            } else {
                                send.send(ToClientPacket::RejectStart { reason: RejectStartReason::TooManyClients });
                                break 'packet_match;
                            }
                        },
                        LobbyClientType::Spectator { ref name } => {
                            game_spectator_params.push(SpectatorInitializeParameters{
                                name: name.clone(),
                                host: lobby_client.is_host(),
                                connection: lobby_client.connection,
                            });
                            if let Some(new_spectator_index) = next_spectator_index.checked_add(1) {
                                next_spectator_index = new_spectator_index;
                            } else {
                                send.send(ToClientPacket::RejectStart { reason: RejectStartReason::TooManyClients });
                                break 'packet_match;
                            }
                        }
                    }
                }

                let game = match Game::new(self.name.clone(), self.settings.clone(), game_clients, game_player_params, game_spectator_params){
                    Ok(game) => game,
                    Err(err) => {
                        send.send(ToClientPacket::RejectStart { reason: err });
                        log!(info "Lobby"; "Failed to start game: {:?}", err);
                        break 'packet_match
                    }
                };
                        
                self.send_to_all(ToClientPacket::RoomName { name: self.name.clone() });

                return LobbyClientMessageResult::StartGame(Box::new(game));
            },
            ToServerPacket::SetPhaseTime{setup, phase, time} => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                let Some(setup) = self.settings.setup_mut(setup) else {break 'packet_match};

                match phase {
                    PhaseType::Briefing => { setup.phase_times.briefing = time; }
                    PhaseType::Obituary => { setup.phase_times.obituary = time; }
                    PhaseType::Discussion => { setup.phase_times.discussion = time; }
                    PhaseType::FinalWords => { setup.phase_times.final_words = time; }
                    PhaseType::Dusk => { setup.phase_times.dusk = time; }
                    PhaseType::Judgement => { setup.phase_times.judgement = time; }
                    PhaseType::Night => { setup.phase_times.night = time; }
                    PhaseType::Testimony => { setup.phase_times.testimony = time; }
                    PhaseType::Nomination => { setup.phase_times.nomination = time; }
                    PhaseType::Adjournment | PhaseType::Recess => { }
                };
                
                self.send_setups_to_all();
            },
            ToServerPacket::SetPhaseTimes { setup, phase_time_settings } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                let Some(setup) = self.settings.setup_mut(setup) else {break 'packet_match};

                setup.phase_times = phase_time_settings;

                self.send_setups_to_all();
            }
            ToServerPacket::SetSetups { setups } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                if setups.is_empty() || setups.len() > MAX_SETUPS_PER_GAME_MODE {break 'packet_match}

                self.settings.setups = setups;
                self.set_rolelist_length();

                self.send_setups_to_all();
            }
            ToServerPacket::AddSetup => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                if self.settings.setups.len() >= MAX_SETUPS_PER_GAME_MODE {break 'packet_match}

                let mut new_setup = self.settings.setups.last().cloned().unwrap_or_default();
                new_setup.weight = 1;
                self.settings.setups.push(new_setup);
                self.set_rolelist_length();

                self.send_setups_to_all();
            }
            ToServerPacket::RemoveSetup { setup } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                if self.settings.setups.len() <= 1 || setup as usize >= self.settings.setups.len() {break 'packet_match}

                self.settings.setups.remove(setup as usize);

                self.send_setups_to_all();
            }
            ToServerPacket::SetSetupWeight { setup, weight } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                let Some(setup) = self.settings.setup_mut(setup) else {break 'packet_match};

                setup.weight = weight;

                self.send_setups_to_all();
            }
            ToServerPacket::SetRoleList { setup, role_list } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                let Some(setup) = self.settings.setup_mut(setup) else {break 'packet_match};

                setup.role_list = role_list;
                self.set_rolelist_length();

                self.send_setups_to_all();
            }
            ToServerPacket::SetRandomSeed { random_seed } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                self.settings.random_seed = random_seed;
                self.send_to_all(ToClientPacket::RandomSeed { random_seed });
            }
            ToServerPacket::SetRoleOutline { setup, index, role_outline } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                let Some(setup) = self.settings.setup_mut(setup) else {break 'packet_match};
                let Some(unset_outline) = setup.role_list.0.get_mut(index as usize) else {break 'packet_match};
                *unset_outline = role_outline;
                
                self.send_setups_to_all();
            }
            ToServerPacket::SimplifyRoleList { setup } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                let Some(setup) = self.settings.setup_mut(setup) else {break 'packet_match};

                setup.role_list.simplify();
                
                self.send_setups_to_all();
            }
            ToServerPacket::SetEnabledRoles { setup, roles } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                let Some(setup) = self.settings.setup_mut(setup) else {break 'packet_match};

                setup.enabled_roles = roles.into_iter().collect();

                self.send_setups_to_all();
            }
            ToServerPacket::SetModifierSettings { setup, modifier_settings } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() {break 'packet_match}
                let Some(setup) = self.settings.setup_mut(setup) else {break 'packet_match};

                setup.modifiers = modifier_settings;

                self.send_setups_to_all();
            }
            ToServerPacket::Leave => {
                if let RemoveRoomClientResult::RoomShouldClose = self.remove_client(room_client_id) {
                    return LobbyClientMessageResult::Close;
                }
            }
            ToServerPacket::HostForceSetPlayerName { id, name } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() { break 'packet_match }

                self.set_player_name(id, name);
            }
            ToServerPacket::SetPlayerHost { player_id } => {
                if let Some(player) = self.clients.get(&room_client_id) && !player.is_host() { break 'packet_match }

                if let Some(player) = self.clients.get_mut(&player_id) {
                    player.set_host();
                }
                self.send_players();
            }
            ToServerPacket::RelinquishHost => {
                if let Some(player) = self.clients.get_mut(&room_client_id) {
                    if !player.is_host() { break 'packet_match }
                    player.relinquish_host();
                }
                self.ensure_host_exists(Some(room_client_id));
                self.send_players();
            }
            _ => {
                log!(error "Lobby"; "{} {:?}", "ToServerPacket not implemented for lobby was sent during lobby: ", incoming_packet);
            }
        } }

        LobbyClientMessageResult::None
    }
}