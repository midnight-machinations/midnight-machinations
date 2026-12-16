import { ReactElement } from "react"
import React from "react"
import "./twoRoleOutlineOptionSelectionMenu.css"
import { Role } from "../../../../../game/roleState.d"
import { RoleList, translateRoleOutline } from "../../../../../game/roleListState.d"
import { outlineLabel, roleLists as roleListsOf, setupLetter } from "../../../../../game/setups"
import type { AuditorResult } from "../RoleSpecificMenus/AuditorMenu"
import StyledText from "../../../../../components/StyledText"
import translate from "../../../../../game/lang"
import { useGameState, usePlayerNames } from "../../../../../components/useHooks"
import { Button } from "../../../../../components/Button"
import { AvailableTwoRoleOutlineOptionSelection, TwoRoleOutlineOptionSelection } from "../../../../../game/controllerInput"
import { UnsafeString } from "../../../../../game/gameState.d"

type AuditorButtons = ({
    type:"notUsed",
    chosen: boolean
} | {
    type:"used",
    result: AuditorResult
})[]

export default function TwoRoleOutlineOptionSelectionMenu(props: {
    selection?: TwoRoleOutlineOptionSelection,
    available?: AvailableTwoRoleOutlineOptionSelection,
    previouslyGivenResults?: [number, AuditorResult][],
    onChoose: (chosenOutlines: TwoRoleOutlineOptionSelection)=>void
}): ReactElement {
    const roleLists = useGameState(
        (gameState)=>roleListsOf(gameState.setups),
        ["setups"]
    )!;
    const slotCount = Math.max(0, ...roleLists.map(roleList => roleList.length));

    const playerNames = usePlayerNames();

    const previouslyGivenResults = props.previouslyGivenResults ?? [];
    const chosenOutlines = props.selection ?? [null, null];
    const strikenOutlineIndexs = previouslyGivenResults.map(result=>result[0]);
    if(props.available !== undefined){
        for(let i = 0; i < slotCount; i++){
            if(strikenOutlineIndexs.includes(i)){
                continue;
            }
            if(!props.available.includes(i)){
                strikenOutlineIndexs.push(i);
            }
        }
    }
    
    const buttons: AuditorButtons = [];
    for(let i = 0; i < slotCount; i++){
        const found = previouslyGivenResults.find(result=>result[0] === i);
        if(found !== undefined){
            buttons.push({type:"used" as "used", result: found[1]});
        }else{
            buttons.push({type:"notUsed"  as "notUsed", chosen: chosenOutlines.includes(i)});
        }
    }
    
    return <div className="two-role-outline-option-input">
        <div className="grid">
            <RoleListDisplay
                roleLists={roleLists}
                slotCount={slotCount}
                strikenOutlineIndexs={strikenOutlineIndexs}
                playerNames={playerNames}
            />
            <ChooseButtons
                buttons={buttons}
                chosenOutlines={chosenOutlines}
                onChoose={props.onChoose}
            />
        </div>
    </div>
}
function RoleListDisplay(props: {
    roleLists: RoleList[],
    slotCount: number,
    playerNames: UnsafeString[],
    strikenOutlineIndexs: number[],
}): ReactElement {
    return <>
        {Array.from({ length: props.slotCount }, (_, index) => {
            // Every setup's outline in this slot, one per line.
            const text = props.roleLists
                .map((roleList, setupIndex) => roleList[index] === undefined
                    ? null
                    : `${outlineLabel(props.roleLists.length, setupIndex, index)}: ` + translateRoleOutline(roleList[index], props.playerNames))
                .filter(line => line !== null)
                .join("\n");
            return <Button 
                className="role-list-button"
                style={{ gridRow: index + 1 }} 
                key={index}
            >
                {
                    props.strikenOutlineIndexs.includes(index) ? 
                    <s><StyledText>{text}</StyledText></s> : 
                    <StyledText>{text}</StyledText>
                }
            </Button>
        })}
    </>
}
function ChooseButtons(props: Readonly<{
    //true means its selected, false means its not selected
    buttons: AuditorButtons,
    chosenOutlines: [number | null, number | null],
    onChoose: (chosenOutlines: [number | null, number | null])=>void
}>): ReactElement {
    return<> {
        props.buttons.map((button, index)=>{
            if(button.type === "notUsed"){
                return <Button 
                    className={"choose-button" + (button.chosen ? " highlighted" : "")}
                    key={index}
                    onClick={()=>{
                        let newChosenOutlines = [...props.chosenOutlines];

                        const foundIndex = newChosenOutlines.indexOf(index);
                        if(foundIndex !== -1){
                            newChosenOutlines[foundIndex] = null;
                        }
                        else if(newChosenOutlines[0] === null){
                            newChosenOutlines[0] = index;
                        }
                        else if(newChosenOutlines[1] === null){
                            newChosenOutlines[1] = index;
                        }
                        else{
                            newChosenOutlines[0] = index;
                        }
                        props.onChoose(newChosenOutlines as [number | null, number | null]);
                    }}
                >
                    <StyledText>
                        {translate("choose")}
                    </StyledText>
                </Button>
            }else{
                return <label
                    className="choose-button"
                    key={index}
                >
                    <StyledText>
                        {translateAuditorButtonResult(button.result)}
                    </StyledText>
                </label>
            }
        })
    }</>
}

/** A used slot's result: the roles shown for each setup, one setup per line. */
function translateAuditorButtonResult(result: AuditorResult): string {
    const translateRoles = (roles: Role[] | null) => roles === null
        ? translate("auditorResult.onlyOneRole")
        : roles.map(role => translate("role."+role+".name")).join(" ");
    if (result.length <= 1) return translateRoles(result[0] ?? null);
    return result.map((roles, setupIndex) => `${setupLetter(setupIndex)}: ${translateRoles(roles)}`).join("\n");
}
