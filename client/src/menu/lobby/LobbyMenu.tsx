import LobbyVoicePrompt from "../../voice/LobbyVoicePrompt";
import RoomVoiceSetting from "../../components/gameModeSettings/RoomVoiceSetting";
import { ReactElement, useContext, useEffect, useMemo, useState } from "react";
import { loadSettingsParsed } from "../../game/localStorage";
import GAME_MANAGER, { DEV_ENV } from "../../index";
import LobbyPlayerList from "./LobbyPlayerList";
import "./lobbyMenu.css";
import translate from "../../game/lang";
import { StateListener } from "../../game/gameManager.d";
import { AnchorControllerContext, MobileContext } from "../Anchor";
import { RoomLinkButton } from "../GlobalMenu";
import { RoleList, getAllRoles } from "../../game/roleListState.d";
import LoadingScreen from "../LoadingScreen";
import StartMenu from "../main/StartMenu";
import { SetupContext, GameModeSetupsContext } from "../../components/gameModeSettings/GameModesEditor";
import SetupTabs from "../../components/gameModeSettings/SetupTabs";
import { Setup } from "../../game/setups";
import PhaseTimesSelector from "../../components/gameModeSettings/PhaseTimeSelector";
import { OutlineListSelector } from "../../components/gameModeSettings/OutlineSelector";
import EnabledRoleSelector from "../../components/gameModeSettings/EnabledRoleSelector";
import Icon from "../../components/Icon";
import { GameModeSelector } from "../../components/gameModeSettings/GameModeSelector";
import LobbyChatMenu from "./LobbyChatMenu";
import { useLobbyState } from "../../components/useHooks";
import { Button } from "../../components/Button";
import { ModifiersSelector } from "../../components/gameModeSettings/ModifiersSelector";
import LobbyNamePane from "./LobbyNamePane";
import { UnsafeString } from "../../game/gameState.d";
import { encodeString } from "../../components/ChatMessage";
import RandomSeedSelector from "../../components/gameModeSettings/RandomSeedSelector";
import FlushInput from "../../components/FlushInput";

export default function LobbyMenu(): ReactElement {
    const isHost = useLobbyState(
        lobbyState => {
            const myClient = lobbyState.players.get(lobbyState.myId!);
            if (myClient === null) return true;
            return myClient.ready === "host";
        },
        ["playersHost", "lobbyClients", "yourId"]
    )!;
    const mobile = useContext(MobileContext)!;

    const [advancedView, setAdvancedView] = useState<boolean>(true);

    useEffect(() => {
        // Reset, since you don't get the button on mobile or when you're the host.
        setAdvancedView(true);
    }, [mobile, isHost]);

    useEffect(() => {
        const onBeforeUnload = (e: BeforeUnloadEvent) => {
            if (!DEV_ENV) e.preventDefault()
        };

        window.addEventListener("beforeunload", onBeforeUnload);
        return () => window.removeEventListener("beforeunload", onBeforeUnload);
    }, []);

    return <div className="lm">
        <div className="graveyard-menu-colors">
            <LobbyMenuHeader isHost={isHost} advancedView={advancedView} setAdvancedView={setAdvancedView}/>
            {advancedView 
                ? <main className="chat-menu-colors">
                    <div>
                        <LobbyNamePane />
                        <LobbyPlayerList />
                    </div>
                    <div className="vertical-line-separator" />
                    <div>
                        <LobbyMenuSettings isHost={isHost}/>
                    </div>
                </main>
                : <main className="chat-menu-colors">
                    <div>
                        <LobbyNamePane />
                        <LobbyPlayerList />
                    </div>
                    <div className="vertical-line-separator" />
                    <div>
                        <LobbyChatMenu />
                    </div>
                </main>
            }
            <LobbyChatMenu />
        </div>
    </div>
}

function LobbyMenuSettings(props: Readonly<{
    isHost: boolean,
}>): JSX.Element {
    const setups = useLobbyState(
        lobbyState => lobbyState.setups,
        ["setups"]
    )!;

    const { setContent: setAnchorContent } = useContext(AnchorControllerContext)!;

    useEffect(() => {
        const listener: StateListener = (type) => {
            if(type === "rejectJoin"){
                // Kicked, probably
                setAnchorContent(<LoadingScreen type="disconnect"/>);
                GAME_MANAGER.setDisconnectedState();
                setAnchorContent(<StartMenu />);
            }
        }

        GAME_MANAGER.addStateListener(listener);
        return ()=>{GAME_MANAGER.removeStateListener(listener);}
    }, [setAnchorContent]);

    const [hideDisabledByDefault] = useState(() => loadSettingsParsed().hideDisabledByDefault.lobby);
    const [maxSetupsOpen] = useState(() => loadSettingsParsed().maxSetupsOpenEditor);

    const setupsContext = useMemo(() => ({ setups }), [setups]);

    return <GameModeSetupsContext.Provider value={setupsContext}>
        <GameModeSelector 
            disabled={!props.isHost}
            overviewButton={true}
            loadGameMode={gameMode => GAME_MANAGER.sendSetSetupsPacket(gameMode.setups)}
        />
        <SetupTabs
            setups={setups}
            maxOpen={maxSetupsOpen}
            disabled={!props.isHost}
            onAddSetup={() => GAME_MANAGER.sendAddSetupPacket()}
            onRemoveSetup={index => GAME_MANAGER.sendRemoveSetupPacket(index)}
            onSetWeight={(index, weight) => GAME_MANAGER.sendSetSetupWeightPacket(index, weight)}
            renderSetup={(setup, index) => <LobbySetupSettings
                setup={setup}
                setupIndex={index}
                isHost={props.isHost}
                hideDisabledByDefault={hideDisabledByDefault}
            />}
        />
        <section className="chat-menu-colors selector-section">
            <RoomVoiceSetting/>
        </section>
        <div className="lobby-settings">
            <RandomSeedSelector
                disabled={!props.isHost}
                onChange={randomSeed => GAME_MANAGER.sendSetRandomSeedPacket(randomSeed)}
            />
        </div>
    </GameModeSetupsContext.Provider>
}

function LobbySetupSettings(props: Readonly<{
    setup: Setup,
    setupIndex: number,
    isHost: boolean,
    hideDisabledByDefault: boolean,
}>): JSX.Element {
    const { setup, setupIndex } = props;

    const sendRoleList = (newRoleList: RoleList) => {
        const combinedRoleList = structuredClone(setup.roleList);
        newRoleList.forEach((role, index) => {
            combinedRoleList[index] = role
        })
        GAME_MANAGER.sendSetRoleListPacket(setupIndex, combinedRoleList);
    };

    const context = useMemo(() => ({
        roleList: setup.roleList,
        enabledRoles: setup.enabledRoles,
        phaseTimes: setup.phaseTimes,
        modifierSettings: setup.modifierSettings
    }), [setup]);

    return <SetupContext.Provider value={context}>
        <div className="lobby-settings">
            <PhaseTimesSelector 
                disabled={!props.isHost}
                onChange={pts => GAME_MANAGER.sendSetPhaseTimesPacket(setupIndex, pts)}
            />
            <OutlineListSelector
                disabled={!props.isHost}
                onChangeRolePicker={(value, index) => GAME_MANAGER.sendSetRoleOutlinePacket(setupIndex, index, value)}
                onAddNewOutline={undefined}
                onRemoveOutline={undefined}
                setRoleList={sendRoleList}
            />
            <EnabledRoleSelector
                onEnableRoles={roles => GAME_MANAGER.sendEnabledRolesPacket(setupIndex, [...setup.enabledRoles, ...roles])}
                onDisableRoles={roles => GAME_MANAGER.sendEnabledRolesPacket(setupIndex, setup.enabledRoles.filter(role => !roles.includes(role)))}
                onIncludeAll={() => GAME_MANAGER.sendEnabledRolesPacket(setupIndex, getAllRoles())}
                disabled={!props.isHost}
                hideDisabledByDefault={props.hideDisabledByDefault}
            />
            <ModifiersSelector
                disabled={!props.isHost}
                hideDisabledByDefault={props.hideDisabledByDefault}
                setModifiers={modifiers => GAME_MANAGER.sendModifierSettingsPacket(setupIndex, modifiers)}
            />
        </div>
    </SetupContext.Provider>
}

// There's probably a better way to do this that doesn't need the mobile check.
function LobbyMenuHeader(props: Readonly<{
    isHost: boolean,
    advancedView: boolean,
    setAdvancedView: (advancedView: boolean) => void
}>): JSX.Element {
    const [lobbyName, setLobbyName] = useState<UnsafeString>(GAME_MANAGER.state.stateType === "lobby" ? GAME_MANAGER.state.lobbyName : "Midnight Machinations Lobby");
    const { setContent: setAnchorContent } = useContext(AnchorControllerContext)!;

    useEffect(() => {
        const listener: StateListener = (type) => {
            if (type === "lobbyName" && GAME_MANAGER.state.stateType === "lobby") {
                setLobbyName(GAME_MANAGER.state.lobbyName);
            }
        };

        if(GAME_MANAGER.state.stateType === "lobby")
            setLobbyName(GAME_MANAGER.state.lobbyName);

        GAME_MANAGER.addStateListener(listener)
        return ()=>{GAME_MANAGER.removeStateListener(listener);}
    }, [setLobbyName]);

    return <header>
        <div>
            <Button disabled={!props.isHost} className="start brand" onClick={async ()=>{
                setAnchorContent(<LoadingScreen type="default"/>);
                if (!await GAME_MANAGER.sendStartGamePacket()) {
                    setAnchorContent(<LobbyMenu/>)
                }
            }}>
                <Icon>play_arrow</Icon>{translate("menu.lobby.button.start")}
            </Button>
            <RoomLinkButton/>
            <LobbyVoicePrompt/>
        </div>
        {props.isHost ? 
            <FlushInput
                className="lobby-name-field"
                value={lobbyName as string}
                setValue={setLobbyName}
                onConfirm={(value) => {
                    setLobbyName(value);
                    GAME_MANAGER.sendSetLobbyNamePacket(value);
                }}
            /> : 
            <h3>{encodeString(lobbyName)}</h3>
        }
        
    </header>
}

