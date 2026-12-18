import { roleListsInSetup } from "../game/setups";

import { replaceMentions } from "../game/mentions";
import { Grave, GraveInformation, translateGraveDeathCauses } from "../game/graveState";
import translate from "../game/lang";
import { encodeString } from "./ChatMessage";
import StyledText from "./StyledText";
import React, { ReactElement, useMemo } from "react";
import "./grave.css";
import { useGameState, useLobbyOrGameState } from "./useHooks";
import { UnsafeString } from "../game/gameState.d";
import { RoleList } from "../game/roleListState.d";

export function translateGraveRole(grave: Grave): string {
    if(grave.information.type === "obscured") {
        return translate("obscured");
    }else{
        return translate(`role.${grave.information.role}.name`);
    }
}

export default function GraveComponent(props: Readonly<{
    grave: Grave, 
    playerNames?: UnsafeString[],
    roleLists?: RoleList[],
    onClick?: () => void,
    noLinks?: boolean
}>): ReactElement {
    const gamePlayerNames = useGameState(
        gameState => gameState.players.map(player => encodeString(player.toString())),
        ["gamePlayers"]
    )!

    const playerNames = props.playerNames ?? gamePlayerNames;

    const gameRoleLists = useLobbyOrGameState(
        gameState => roleListsInSetup(gameState.setups),
        ["setups"]
    )!

    const roleListsToShow = props.roleLists ?? gameRoleLists;

    if(props.grave.information.type === "obscured") {
        return <ObscuredGrave noLinks={props.noLinks} grave={props.grave} playerNames={playerNames}/>
    } else {
        return <UnobscuredGrave noLinks={props.noLinks} grave={props.grave as any} playerNames={playerNames} roleLists={roleListsToShow}/>;
    }
}

function UnobscuredGrave(props: Readonly<{
    grave: Grave & { information: GraveInformation & { type: "normal" } },
    playerNames: UnsafeString[],
    roleLists: RoleList[],
    onClick?: () => void
    noLinks?: boolean
}>): ReactElement {
    const graveDeathCause = useMemo(() => {
        return translateGraveDeathCauses(props.grave.information.deathCauses);
    }, [props.grave.information.deathCauses]);

    let graveRoleString = useMemo(() => {
        return translate(`role.${props.grave.information.role}.name`);
    }, [props.grave.information.role]);

    let diedPhaseString = useMemo(() => {
        return props.grave.diedPhase === "day" ? translate("day") : translate("phase.night");
    }, [props.grave.diedPhase]);

    let diedPhaseIcon = useMemo(() => {
        return props.grave.diedPhase === "day" ? translate("day.icon") : translate("night.icon");
    }, [props.grave.diedPhase]);

    return <div className="grave graveyard-menu-colors" onClick={()=>{
        if(props.onClick!==undefined)
            props.onClick();
        }}
    >
        <div><StyledText noLinks={props.noLinks}>{`${diedPhaseString+diedPhaseIcon+props.grave.dayNumber}`}</StyledText></div>
        <div><StyledText noLinks={props.noLinks}>{`${props.playerNames[props.grave.player]+" ("+graveRoleString+")"}`}</StyledText></div>
        {graveDeathCause && <div><StyledText noLinks={props.noLinks}>{`${translate("killedBy")+" "+graveDeathCause}`}</StyledText></div>}
        {(props.grave.information.alibi as string).length === 0 || <>
            {translate("alibi")}
            <div className="note-area">
                <StyledText noLinks={props.noLinks}>
                    {encodeString(replaceMentions(
                        props.grave.information.alibi,
                        props.playerNames,
                        props.roleLists
                    ))}
                </StyledText>
            </div>
        </>}
        {
            (props.grave.information.callingCards.length === 0 || props.grave.information.callingCards.map(note => <>
                {translate("grave.callingCard")}
                <div className="note-area">
                    <StyledText noLinks={props.noLinks}>
                        {encodeString(replaceMentions(
                            note,
                            props.playerNames,
                            props.roleLists
                        ))}
                    </StyledText>
                </div>
            </>))
        }
    </div>;
}


function ObscuredGrave(props: Readonly<{noLinks?: boolean, grave: Grave, playerNames: UnsafeString[]}>): ReactElement {

    let diedPhaseString = props.grave.diedPhase === "day" ? translate("day") : translate("phase.night");
    let diedPhaseIcon = props.grave.diedPhase === "day" ? translate("day.icon") : translate("night.icon");
    let graveRoleString = translate("obscured");

    return <div className="grave graveyard-menu-colors">
        <div><StyledText noLinks={props.noLinks}>{`${diedPhaseString+diedPhaseIcon+props.grave.dayNumber}`}</StyledText></div>
        <div><StyledText noLinks={props.noLinks}>{`${props.playerNames[props.grave.player]+" ("+graveRoleString+")"}`}</StyledText></div>
    </div>;
}