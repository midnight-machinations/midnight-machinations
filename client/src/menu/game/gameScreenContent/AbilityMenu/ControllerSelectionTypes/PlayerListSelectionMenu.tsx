import React, { useEffect, useState } from "react";
import { PlayerIndex } from "../../../../../game/gameState.d";
import PlayerOptionDropdown from "../../../../../components/PlayerOptionDropdown";
import { AvailablePlayerListSelection, PlayerListSelection, } from "../../../../../game/controllerInput";
import { Button } from "../../../../../components/Button";
import Icon from "../../../../../components/Icon";
import translate from "../../../../../game/lang";

export default function PlayerListSelectionMenu(props: Readonly<{
    availableSelection: AvailablePlayerListSelection
    selection: PlayerListSelection,
    onChoose: (player: PlayerListSelection) => void
}>){

    // The server rejects a selection with fewer than minPlayers players, so a partial selection is kept here until it's complete.
    const [draft, setDraft] = useState<PlayerListSelection | null>(null);
    const serverSelectionKey = props.selection.join(",");
    useEffect(() => setDraft(null), [serverSelectionKey]);
    const selection = draft ?? props.selection;
    const minPlayers = props.availableSelection.minPlayers ?? 0;

    const choose = (newSelection: PlayerListSelection) => {
        if (newSelection.length === 0 || newSelection.length >= minPlayers) {
            setDraft(null);
            props.onChoose(newSelection);
        } else {
            setDraft(newSelection);
        }
    }

    const handleSelection = (player: PlayerIndex | null, index: number) => {
        let newSelection: PlayerListSelection = selection.slice();

        if(index >= newSelection.length && player !== null){
            newSelection.push(player);
        }else{
            if(player === null){
                newSelection = newSelection.slice(0,index).concat(newSelection.slice(index+1));
            }else{
                newSelection[index] = player;
            }
        }
        
        choose(newSelection);
    }

    const newChoosablePlayers = props.availableSelection.availablePlayers.filter((p)=>
        props.availableSelection.canChooseDuplicates || !selection.includes(p)
    ) as PlayerIndex[];

    return <div className="generic-list-controller-menu">
        {draft !== null ? <div>{translate("menu.ability.playerList.minPlayers", minPlayers)}</div> : null}
        {
            selection.map((p,i)=><PlayerOptionDropdown
                key={i}
                value={p}
                onChange={(p)=>handleSelection(p,i)}
                choosablePlayers={props.availableSelection.availablePlayers.filter((p)=>
                    props.availableSelection.canChooseDuplicates || !selection.includes(p) || p === selection[i]
                ) as PlayerIndex[]}
                canChooseNone={true}
            />)
        }
        {
            ((props.availableSelection.maxPlayers??Infinity) > selection.length) && newChoosablePlayers.length !== 0 ? 
            <PlayerOptionDropdown
                value={null}
                onChange={(p)=>handleSelection(p,selection.length)}
                choosablePlayers={newChoosablePlayers}
                canChooseNone={true}
            /> : null
        }
        <div>
            {
                ((props.availableSelection.maxPlayers??Infinity) >= props.availableSelection.availablePlayers.length) && newChoosablePlayers.length !== 0
                ?
                    <Button
                        className="flush"
                        onClick={()=>props.onChoose(props.availableSelection.availablePlayers)}
                    >
                        <Icon>select_all</Icon>
                    </Button>
                :null
            }
            {
                ((props.availableSelection.maxPlayers??Infinity) > 1) &&
                props.availableSelection.availablePlayers.length > 1 &&
                selection.length > 0
                ?
                    <Button
                        className="flush"
                        onClick={()=>choose([])}
                    >
                        <Icon>deselect</Icon>
                    </Button>
                :null
            }
        </div>
    </div>
}