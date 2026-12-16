import { ReactElement, useContext, useState } from "react";
import { loadSettingsParsed } from "../../../game/localStorage";
import translate from "../../../game/lang";
import GAME_MANAGER from "../../../index";
import { ContentMenu, ContentTab } from "../GameScreen";
import "./graveyardMenu.css";
import StyledText from "../../../components/StyledText";
import { EnabledRolesDisplay } from "../../../components/gameModeSettings/EnabledRoleSelector";
import { useGameState, useLobbyOrGameState, usePlayerState, useSpectator } from "../../../components/useHooks";
import { translateRoleOutline } from "../../../game/roleListState.d";
import { Button } from "../../../components/Button";
import DetailsSummary from "../../../components/DetailsSummary";
import { ModifierSettingsDisplay } from "../../../components/gameModeSettings/ModifiersSelector";
import Icon from "../../../components/Icon";
import { AnchorControllerContext } from "../../Anchor";
import GameModeOverview from "../../../components/GameModeOverview";
import SetupTabs from "../../../components/gameModeSettings/SetupTabs";
import { outlineLabel } from "../../../game/setups";
import { Role } from "../../../game/roleState.d";
import { ListMapData } from "../../../ListMap";
import { ModifierID, ModifierState } from "../../../game/modifiers";

export default function GraveyardMenu(): ReactElement {
    const setups = useLobbyOrGameState(
        gameState => gameState.setups,
        ["setups"]
    )!;
    const anchorController = useContext(AnchorControllerContext)!;
    const [maxSetupsOpen] = useState(() => loadSettingsParsed().maxSetupsOpen);

    return <div className="graveyard-menu graveyard-menu-colors">
        <ContentTab close={ContentMenu.GraveyardMenu}>{translate("menu.gameMode.title")}</ContentTab>

        <Button
            className="graveyard-menu-overview-button"
            onClick={() => anchorController.setCoverCard(<GameModeOverview/>)}
        >
            <Icon>menu_book</Icon>
            {translate("menu.gameMode.overview.title")}
        </Button>
        <SetupTabs
            setups={setups}
            maxOpen={maxSetupsOpen}
            hideSingleTab={true}
            disabled={true}
            renderSetup={(setup, index) => <div className="graveyard-menu-setup">
                <DetailsSummary
                    summary={translate("menu.lobby.roleList") + ": " + setup.roleList.length}
                    defaultOpen={true}
                >
                    <RoleListDisplay setupIndex={index} />
                </DetailsSummary>
                <EnabledRoles enabledRoles={setup.enabledRoles}/>
                <EnabledModifiers modifierSettings={setup.modifierSettings}/>
            </div>}
        />
    </div>
}

function RoleListDisplay(props: Readonly<{ setupIndex: number }>): ReactElement {
    const setups = useLobbyOrGameState(
        gameState => gameState.setups,
        ["setups"]
    )!
    const crossedOutOutlines = usePlayerState(
        clientState => clientState.crossedOutOutlines,
        ["yourCrossedOutOutlines"],
        []
    )!
    const playerNames = useGameState(
        gameState => gameState.players.map(player => player.toString()),
        ["gamePlayers"]
    )!

    const spectator = useSpectator();
    const roleList = setups[props.setupIndex]?.roleList ?? [];

    return <>
        {roleList.map((entry, index)=>{
            const text = `${outlineLabel(setups.length, props.setupIndex, index)}: ` + translateRoleOutline(entry, playerNames);
            return <Button
                className="role-list-button"
                style={{ gridRow: index + 1}}
                key={index}
                onClick={()=>{
                    if (spectator) return;

                    // Crossing out an outline crosses out its slot in every setup.
                    let newCrossedOutOutlines;
                    if(crossedOutOutlines.includes(index))
                        newCrossedOutOutlines = crossedOutOutlines.filter(x=>x!==index);
                    else
                        newCrossedOutOutlines = crossedOutOutlines.concat(index);

                    GAME_MANAGER.sendSaveCrossedOutOutlinesPacket(newCrossedOutOutlines);
                }}
            >
                {
                    crossedOutOutlines.includes(index) ? 
                    <s><StyledText>{text}</StyledText></s> : 
                    <StyledText>{text}</StyledText>
                }
            </Button>
        })}
    </>
}

function EnabledRoles(props: Readonly<{ enabledRoles: Role[] }>): ReactElement {
    const enabledRoles = props.enabledRoles;

    const [hideDisabled, setHideDisabled] = useState(() => loadSettingsParsed().hideDisabledByDefault.gameModeMenu);

    return <div className="graveyard-menu-excludedRoles">
        <DetailsSummary
            summary={<span className="enabled-roles-summary-span">
                {translate("menu.enabledRoles.enabledRoles")}
                <Button
                    className="flush"
                    onClick={e => {
                        e.stopPropagation();
                        setHideDisabled(hideDisabled => !hideDisabled)
                    }}
                >
                    <Icon>{hideDisabled ? "visibility" : "visibility_off"}</Icon>
                </Button>
            </span>}
        >
            <EnabledRolesDisplay enabledRoles={enabledRoles} hideDisabled={hideDisabled}/>
        </DetailsSummary>
    </div>
}

function EnabledModifiers(props: Readonly<{ modifierSettings: ListMapData<ModifierID, ModifierState> }>): ReactElement {
    const modifierSettings = props.modifierSettings;

    const [hideDisabled, setHideDisabled] = useState(() => loadSettingsParsed().hideDisabledByDefault.gameModeMenu);

    return <div className="graveyard-menu-excludedRoles">
        <DetailsSummary
            summary={<span className="enabled-roles-summary-span">
                {translate("modifiers")}
                <Button
                    className="flush"
                    onClick={e => {
                        e.stopPropagation();
                        setHideDisabled(hideDisabled => !hideDisabled)
                    }}
                >
                    <Icon>{hideDisabled ? "visibility" : "visibility_off"}</Icon>
                </Button>
            </span>}
        >
            <ModifierSettingsDisplay disabled={true} modifierSettings={modifierSettings} hideDisabled={hideDisabled}/>
        </DetailsSummary>
    </div>
}