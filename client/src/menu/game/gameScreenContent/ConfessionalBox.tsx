import React, { ReactElement } from "react";
import translate from "../../../game/lang";
import GAME_MANAGER from "../../../index";
import { usePlayerState } from "../../../components/useHooks";
import { TextDropdownArea } from "../../../components/TextAreaDropdown";
import StyledText from "../../../components/StyledText";
import DetailsSummary from "../../../components/DetailsSummary";
import { encodeString } from "../../../components/ChatMessage";
import { PlayerIndex } from "../../../game/gameState.d";

/** Saves the confessional on the server without submitting it */
function saveConfessional(player: PlayerIndex, text: string) {
    GAME_MANAGER.sendControllerInput({
        id: { type: "confessional", player },
        selection: { type: "string", selection: text }
    });
}

/** Submits the saved confessional. Save the text first. */
function submitConfessional(player: PlayerIndex) {
    GAME_MANAGER.sendControllerInput({
        id: { type: "submitConfessional", player },
        selection: { type: "unit", selection: null }
    });
}

export default function ConfessionalBox(): ReactElement | null {
    const myIndex = usePlayerState(playerState => playerState.myIndex);
    // The server only gives these controllers to players who can write a confessional right now
    const saved = usePlayerState(
        playerState => {
            const controllers = playerState.savedControllers;
            if (!controllers.some(([id]) => id.type === "submitConfessional")) return null;
            const selection = controllers.find(([id]) => id.type === "confessional")?.[1].selection;
            return selection?.type === "string" ? selection.selection : "";
        },
        ["yourAllowedControllers", "yourAllowedController"]
    );
    const submitted = usePlayerState(
        playerState => playerState.confessional,
        ["yourConfessional"]
    );

    if (myIndex === undefined || saved === undefined || saved === null || submitted === undefined) return null;

    if (submitted === null) {
        return <TextDropdownArea
            titleString={translate("menu.will.confessional")}
            defaultOpen={true}
            savedText={saved}
            cantPost={false}
            onSave={text => saveConfessional(myIndex, text)}
            send={{
                icon: "assignment_turned_in",
                label: translate("menu.will.confessional.submit"),
                onSend: () => submitConfessional(myIndex)
            }}
        />
    }

    return <DetailsSummary
        className="text-area-dropdown"
        defaultOpen={true}
        summary={<div>
            <StyledText className="label-text">
                {translate("menu.will.confessional")}
            </StyledText>
        </div>}
    >
        <div className="textarea">
            <StyledText noLinks={true}>{encodeString(submitted)}</StyledText>
            <br/>
            <StyledText>{translate("menu.will.confessional.submitted")}</StyledText>
        </div>
    </DetailsSummary>
}
