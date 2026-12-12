use serde::Serialize;
use crate::game::components::attack::night_attack::NightAttack;
use crate::vec_map::VecMap;
use crate::game::prelude::*;
use crate::vec_set::VecSet;

#[derive(Clone, Debug, Serialize, Default)]
pub struct Warden{
    pub players_in_prison: VecSet<PlayerReference>,
    pub charges: u8,
}

const MAX_PLAYERS_IN_PRISON: u8 = 3;

#[partial_enum::variant]
impl Warden {
    pub fn on_midnight(mut self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if game.day_number() == 1 {return}
        if priority != OnMidnightPriority::Kill {return}
        if actor_ref.night_blocked(midnight_variables) {return}

        let players_to_kill = self.players_to_kill(game, actor_ref);

        let any_attack_pierced_defense = Self::kill_players(
            game,
            midnight_variables,
            actor_ref, 
            if self.reached_charges_threshold(game) || self.players_in_prison.count() == 1 {
                &self.players_in_prison
            }else{
                &players_to_kill
            }
        );

        if !any_attack_pierced_defense {
            self.charges = self.charges.saturating_add(1);

            actor_ref.edit_role_ability_helper(game, self);
        }
    }
    pub fn send_player_chat_group_map(self, game: &Game, _actor_ref: PlayerReference) -> PlayerChatGroupMap {
        let mut out = PlayerChatGroupMap::new();
        
        if game.current_phase().phase() == PhaseType::Night {
            for target in self.players_in_prison {
                out.insert(target, ChatGroup::Warden);
            }
        }
        out
    }
    pub fn receive_player_chat_group_map(self, game: &Game, actor_ref: PlayerReference) -> PlayerChatGroupMap {
        let mut out = PlayerChatGroupMap::new();
        out.insert(actor_ref, ChatGroup::Warden);
        if game.current_phase().phase() == PhaseType::Night {
            for target in self.players_in_prison {
                out.insert(target, ChatGroup::Warden);
            }
        }
        out
    }
    pub fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::combine([
            // Put players in prison
            ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Warden, 0))
            .available_selection(AvailablePlayerListSelection {
                available_players: PlayerReference::all_players(game)
                    .filter(|&p| p.alive(game))
                    .collect::<VecSet<_>>(),
                can_choose_duplicates: false,
                max_players: Some(MAX_PLAYERS_IN_PRISON),
                min_players: None
            })
            .add_grayed_out_condition(actor_ref.ability_deactivated_from_death(game) || game.day_number() <= 1)
            .reset_on_phase_start(PhaseType::Night)
            .allow_players([actor_ref])
            .build_map(),

            ControllerParametersMap::combine(
                self.players_in_prison.iter().map(|&player|
                    ControllerParametersMap::builder(game)
                        .id(ControllerID::WardenCooperate{warden: actor_ref, player})
                        .available_selection(AvailableBooleanSelection)
                        .default_selection(BooleanSelection(true))
                        .allow_players([player])
                        .build_map()
                )
            )
        ])
    }
    pub fn on_phase_start(mut self, game: &mut Game, actor_ref: PlayerReference, phase: PhaseType){
        match phase {
            PhaseType::Night => {
                let Some(PlayerListSelection(players_in_prison)) = ControllerID::role(actor_ref, Role::Warden, 0)
                    .get_player_list_selection(game)
                    .cloned()
                    else {return};

                if actor_ref.ability_deactivated_from_death(game) || players_in_prison.iter().any(|p|!p.alive(game)) {return};
                
                self.players_in_prison = players_in_prison.into_iter().collect();
                
                actor_ref.edit_role_ability_helper(game, self.clone());

                game.add_message_to_chat_group(
                    crate::game::chat::ChatGroup::Warden,
                    ChatMessageVariant::WardenPlayersImprisoned{
                        players: self.players_in_prison.clone()
                    }
                );
                for &player in self.players_in_prison.iter(){
                    InsiderGroupID::send_message_in_available_insider_chat_or_private(
                        game,
                        player,
                        ChatMessageVariant::WardenPlayersImprisoned{
                            players: self.players_in_prison.clone()
                        },
                        false
                    );
                }
            },
            PhaseType::Obituary => {
                self.players_in_prison = VecSet::new();
                actor_ref.edit_role_ability_helper(game, self);
            },
            _ => {}
        }
    }
    pub fn default_maximum_count() -> Option<u8> {
        Some(1)
    }
    pub fn defense() -> DefensePower {
        DefensePower::Armored
    }
}

impl Warden {
    fn reached_charges_threshold(&self, game: &Game)->bool{
        self.charges >= game.num_players().div_ceil(2)
    }
    /// returns true if any attack pierced a defense, false if all attacks were blocked
    fn kill_players(game: &mut Game, midnight_variables: &mut OnMidnightFold, actor_ref: PlayerReference, players: &VecSet<PlayerReference>) -> bool {
        let mut any_attack_pierced_defense = false;
        for player in players.iter() {
            if 
                NightAttack::new()
                    .attackers([actor_ref])
                    .grave_killer(Role::Warden)
                    .power(AttackPower::ArmorPiercing)
                    .leave_calling_card()
                    .attack(game, midnight_variables, *player)
            {
                any_attack_pierced_defense = true;
            }
        }
        any_attack_pierced_defense
    }
    fn players_to_kill(&self, game: &Game, actor_ref: PlayerReference)->VecSet<PlayerReference>{
        let players_cooperate_map: VecMap<PlayerReference, bool> = self.players_in_prison
            .iter()
            .map(|player|(
                *player,
                (ControllerID::WardenCooperate { warden: actor_ref, player: *player })
                    .get_boolean_selection(game)
                    .map(|b|b.0)
                    .unwrap_or(true)
            ))
            .collect();

        if players_cooperate_map.iter().all(|(_,cooperate)|*cooperate) {
            VecSet::new()
        }else if players_cooperate_map.iter().all(|(_,cooperate)|!cooperate) {
            self.players_in_prison.clone()
        }else{
            players_cooperate_map
                .into_iter()
                .filter_map(|(player,cooperate)|if cooperate {Some(player)}else{None})
                .collect()
        }
    }
}
