import { roleLists as roleListsOf, setupLetter, translateOutlineSlot } from "../game/setups";
import { modifierInEverySetup } from "../game/setups";
import translate, { translateChecked } from "../game/lang";
import React, { ReactElement } from "react";
import GAME_MANAGER, { find, replaceMentions } from "..";
import StyledText, { KeywordDataMap, PLAYER_SENDER_KEYWORD_DATA } from "./StyledText";
import "./chatMessage.css"
import { ChatGroup, Conclusion, DefensePower, InsiderGroup, PhaseState, PlayerIndex, Tag, translateConclusion, translateVisitTag, translateWinCondition, UnsafeString, Verdict, VisitTag, WinCondition } from "../game/gameState.d";
import { AbilityID, Role, RoleState } from "../game/roleState.d";
import { Grave, translateGraveDeathCauses } from "../game/graveState";
import GraveComponent from "./grave";
import { RoleList } from "../game/roleListState.d";
import { CopyButton } from "./ClipboardButtons";
import { useLobbyOrGameState, usePlayerNames, usePlayerState, useSpectator } from "./useHooks";
import { KiraResult, KiraResultDisplay } from "../menu/game/gameScreenContent/AbilityMenu/ControllerSelectionTypes/KiraSelectionMenu";
import { AuditorResult } from "../menu/game/gameScreenContent/AbilityMenu/RoleSpecificMenus/AuditorMenu";
import { ControllerID, ControllerSelection, translateControllerID, controllerIdToLink } from "../game/controllerInput";
import DetailsSummary from "./DetailsSummary";
import ListMap from "../ListMap";
import { Button } from "./Button";
import chatMessageStylesImport from "../resources/styling/chatMessage.json" with { type: "json" };
import { PlayerSynopsis } from "../game/packet";

const chatMessageStyles = chatMessageStylesImport as Record<string, string>;


function canCopyPasteChatMessages(abilityStates?: ListMap<AbilityID, RoleState>): boolean{
    if(abilityStates===undefined) return false;
    for(const roleState of abilityStates.values()){
        if(roleState.type === "forger" || roleState.type === "counterfeiter" || roleState.type === "cerenovous"){
            return true;
        }
    }
    return false;
}

const ChatElement = React.memo((
    props: {
        canCopyPaste?: boolean,
        messageIndex?: ChatMessageIndex,
        message: ChatMessage,
        playerNames?: string[],
        playerKeywordData?: KeywordDataMap,
        playerSenderKeywordData?: KeywordDataMap
        /** Every setup's role list, in setup order. Defaults to the lobby or game's. */
        roleLists?: RoleList[],
        roleListKeywordData?: KeywordDataMap,
        noLinks?: boolean
    }, 
) => {
    const abilityStates = usePlayerState(
        playerState => playerState.abilityStates,
        ["abilityState"]
    );
    const canCopyPaste = props.noLinks !== true && (props.canCopyPaste ?? canCopyPasteChatMessages(abilityStates));
    const forwardButton = usePlayerState(
        playerState => {
            let controller = new ListMap(playerState.savedControllers, (a,b)=>a.type===b.type)
                .get({type: "forwardMessage", player: playerState.myIndex});

            return controller!==null&&!controller.parameters.grayedOut;
        },
        ["yourPlayerIndex", "yourAllowedControllers", "yourAllowedController"]
    ) && props.noLinks !== true;
    const myIndex = usePlayerState(
        playerState => playerState.myIndex,
        ["yourPlayerIndex"]
    );
    
    const realRoleLists = useLobbyOrGameState(
        state => roleListsOf(state.setups),
        ["setups"]
    );

    const [mouseHovering, setMouseHovering] = React.useState(false); 

    const message = props.message;
    const realPlayerNames = usePlayerNames();
    const playerNames = props.playerNames ?? realPlayerNames;
    const roleLists = props.roleLists ?? realRoleLists ?? [];
    if(message.variant === undefined){
        console.error("ChatElement message with undefined variant:");
        console.error(message);
    }
    let style = typeof chatMessageStyles[message.variant.type] === "string" ? chatMessageStyles[message.variant.type] : "";

    let chatGroupIcon = null;
    if(message.chatGroup !== null){
        if(message.chatGroup !== "all"){
            chatGroupIcon = translateChecked("chatGroup."+message.chatGroup+".icon");
        }else{
            chatGroupIcon = "";
        }
    }else{
        chatGroupIcon = translate("noGroup.icon");
    }

    // Special chat messages that don't play by the rules
    switch (message.variant.type) {
        case "lobbyMessage":
            return <LobbyChatMessage 
                message={message as any}
                style={style}
                chatGroupIcon={chatGroupIcon!}
                playerNames={playerNames}
                roleLists={roleLists}
                playerKeywordData={props.playerKeywordData}
                playerSenderKeywordData={props.playerSenderKeywordData}
                roleListKeywordData={props.roleListKeywordData}
                noLinks={props.noLinks}
            />
        case "normal":
            return <NormalChatMessage
                messageIndex={props.messageIndex}
                message={message as any}
                style={style}
                chatGroupIcon={chatGroupIcon!}
                playerNames={playerNames}
                canCopyPaste={canCopyPaste}
                playerKeywordData={props.playerKeywordData}
                playerSenderKeywordData={props.playerSenderKeywordData}
                roleListKeywordData={props.roleListKeywordData}
                mouseHovering={mouseHovering}
                setMouseHovering={setMouseHovering}
                myIndex={myIndex}
                forwardButton={forwardButton}
                roleLists={roleLists}
                noLinks={props.noLinks}
            />
        case "playerForwardedMessage":
        case "targetsMessage":
            return <div className={"chat-message-div"}>
                <span className="chat-message">
                    <StyledText className={"chat-message " + style}
                        playerKeywordData={props.playerKeywordData}
                        roleListKeywordData={props.roleListKeywordData}
                        noLinks={props.noLinks}
                    >
                        {(chatGroupIcon??"")} {translateChatMessage(message.variant, playerNames, roleLists)}
                    </StyledText>
                    <ChatElement {...props} message={{
                        variant: message.variant.message,
                        chatGroup: message.chatGroup,
                    }}/>
                </span>
            </div>
        case "reporterReport":
            style += " block";
        break;
        case "abilityUsed":
            switch (message.variant.selection.type){
                case "kira":
                    return <div className={"chat-message-div chat-message kira-guess-results " + style}>
                        <StyledText
                            className="chat-message result"
                            playerKeywordData={props.playerKeywordData}
                            roleListKeywordData={props.roleListKeywordData}
                            noLinks={props.noLinks}
                        >{chatGroupIcon ?? ""} {translate("chatMessage.kiraSelection")}</StyledText>
                        <KiraResultDisplay 
                            map={{
                                type: "selection",
                                map: message.variant.selection.selection
                            }}
                            playerKeywordData={props.playerKeywordData}
                            playerNames={playerNames}
                            noLinks={props.noLinks}
                        />
                    </div>
                case "string":
                    style += " block"
            }
        break;
        case "kiraResult":
            return <div className={"chat-message-div chat-message kira-guess-results " + style}>
                <StyledText
                    className="chat-message result"
                    playerKeywordData={props.playerKeywordData}
                    roleListKeywordData={props.roleListKeywordData}
                    noLinks={props.noLinks}
                >{chatGroupIcon ?? ""} {translate("chatMessage.kiraResult")}</StyledText>
                <KiraResultDisplay 
                    map={{
                        type: "reuslt",
                        map: message.variant.result.guesses
                    }}
                    playerKeywordData={props.playerKeywordData}
                    playerNames={playerNames}
                    noLinks={props.noLinks}
                />
            </div>
        case "playerDied":
            return <PlayerDiedChatMessage
                playerKeywordData={props.playerKeywordData}
                roleListKeywordData={props.roleListKeywordData}
                style={style}
                chatGroupIcon={chatGroupIcon}
                playerNames={playerNames}
                roleLists={roleLists}
                message={message as any}
                noLinks={props.noLinks}
            />
    }

    return <div
        className={"chat-message-div " + style}
        onMouseOver={() => setMouseHovering(true)}
        onMouseOut={() => setMouseHovering(false)}
    >
        <StyledText className={"chat-message " + style} 
            playerKeywordData={props.playerKeywordData}
            roleListKeywordData={props.roleListKeywordData}
            noLinks={props.noLinks}
        >
            {(chatGroupIcon??"")} {translateChatMessage(message.variant, playerNames, roleLists)}
        </StyledText>
        {mouseHovering && <div
            className="chat-message-div-small-button-div"
        >
            {
                canCopyPaste
                && <CopyButton
                    className="chat-message-div-small-button"
                    text={translateChatMessage(message.variant, playerNames, roleLists)}
                />
            }
            {
                myIndex!==undefined && mouseHovering && forwardButton && props.messageIndex !== undefined && 
                <Button
                    className="chat-message-div-small-button material-symbols-rounded"
                    onClick={()=>props.messageIndex !== undefined?GAME_MANAGER.sendControllerInput({
                        id: {type: "forwardMessage", player: myIndex}, 
                        selection: {type: "chatMessage", selection: props.messageIndex}
                    }):null}
                >forward</Button>
            }
        </div>}
        
    </div>;
});

function PlayerDiedChatMessage(props: Readonly<{
    playerKeywordData?: KeywordDataMap,
    roleListKeywordData?: KeywordDataMap,
    style: string,
    chatGroupIcon: string | null,
    playerNames: UnsafeString[],
    roleLists: RoleList[],
    message: ChatMessage & { variant: { type: "playerDied" } }
    noLinks?: boolean
}>): ReactElement {
    let graveRoleString: string;
    switch (props.message.variant.grave.information.type) {
        case "obscured":
            graveRoleString = translate("obscured");
            break;
        case "normal":
            graveRoleString = translate("role."+props.message.variant.grave.information.role+".name");
            break;
    }

    const spectator = useSpectator();

    return <div className={"chat-message-div"}>
        <DetailsSummary
            summary={
                <StyledText className={"chat-message " + props.style}
                    playerKeywordData={props.playerKeywordData}
                    roleListKeywordData={props.roleListKeywordData}
                    noLinks={props.noLinks}
                >
                    {(props.chatGroupIcon ?? "")} {translate("chatMessage.playerDied",
                        encodeString(props.playerNames[props.message.variant.grave.player]), graveRoleString
                    )}
                </StyledText>
            }
            defaultOpen={spectator}
        >
            <GraveComponent noLinks={props.noLinks} grave={props.message.variant.grave} playerNames={props.playerNames} roleLists={props.roleLists}/>
        </DetailsSummary>
    </div>;
}

function LobbyChatMessage(props: Readonly<{
    message: ChatMessage & { variant: { type: "lobbyMessage" } }
    playerNames: UnsafeString[],
    roleLists: RoleList[],
    style: string,
    playerKeywordData: KeywordDataMap | undefined,
    playerSenderKeywordData: KeywordDataMap | undefined,
    roleListKeywordData: KeywordDataMap | undefined,
    chatGroupIcon: string
    noLinks?: boolean
}>): ReactElement {
    let style = props.style;

    if (useContainsMention(props.message.variant, props.playerNames, props.roleLists)) {
        style += " mention";
    }

    return <div className={"chat-message-div"}><span className={`chat-message ${style}`}>
        <StyledText
            playerKeywordData={props.playerSenderKeywordData ?? PLAYER_SENDER_KEYWORD_DATA}
            roleListKeywordData={props.roleListKeywordData}
            noLinks={props.noLinks}
        >{props.chatGroupIcon ?? ""} {encodeString(props.message.variant.sender)}: </StyledText>
        <StyledText
            playerKeywordData={props.playerKeywordData}
            roleListKeywordData={props.roleListKeywordData}
            noLinks={props.noLinks}
        >{translateChatMessage(props.message.variant, props.playerNames, props.roleLists)}</StyledText>
    </span></div>;
}

function NormalChatMessage(props: Readonly<{
    messageIndex?: ChatMessageIndex,
    message: ChatMessage & { variant: { type: "normal" } }
    style: string,
    chatGroupIcon: string,
    playerNames: UnsafeString[],
    canCopyPaste: boolean,
    playerKeywordData: KeywordDataMap | undefined,
    playerSenderKeywordData: KeywordDataMap | undefined,
    roleListKeywordData?: KeywordDataMap,
    mouseHovering: boolean,
    setMouseHovering: (hovering: boolean) => void,
    myIndex: PlayerIndex | undefined,
    forwardButton: boolean | undefined,
    roleLists: RoleList[],
    noLinks?: boolean
}>): ReactElement {
    let style = props.style;
    let chatGroupIcon = props.chatGroupIcon;

    if(props.message.variant.messageSender.type !== "player" && props.message.variant.messageSender.type !== "livingToDead" && props.message.variant.messageSender.type !== "spectator"){
        style += " discreet";
    } else if (props.message.chatGroup === "dead") {
        style += " dead player";
    } else {
        style += " player"
    }
    
    if (props.message.variant.messageSender.type === "livingToDead") {
        chatGroupIcon += translate("messageSender.livingToDead.icon")
    }

    let messageSender = "";
    let senderKeywordData = props.playerSenderKeywordData ?? PLAYER_SENDER_KEYWORD_DATA;
    if (props.message.variant.messageSender.type === "player" || props.message.variant.messageSender.type === "livingToDead") {
        messageSender = encodeString(props.playerNames[props.message.variant.messageSender.player]);
    }else if(props.message.variant.messageSender.type === "spectator"){
        messageSender = encodeString(props.message.variant.messageSender.name);
        // Spectator names aren't player keywords, so style this sender's name like a player's.
        senderKeywordData = {
            ...senderKeywordData,
            [messageSender]: [{ style: "keyword-player-sender", replacement: messageSender }]
        };
    }else if(props.message.variant.messageSender.type === "jailor" || props.message.variant.messageSender.type === "reporter"){
        messageSender = translate("role."+props.message.variant.messageSender.type+".name");
    }
    
    if (useContainsMention(props.message.variant, props.playerNames, props.roleLists)) {
        style += " mention";
    }


    if (props.message.variant.block) {
        style += " block";
    }


    return <div
        className={"chat-message-div"}
        onMouseOver={() => props.setMouseHovering(true)}
        onMouseOut={() => props.setMouseHovering(false)}
    >
        <span className={`chat-message ${style} will-menu-colors`}>
            <StyledText
                playerKeywordData={senderKeywordData}
                roleListKeywordData={props.roleListKeywordData}
                noLinks={props.noLinks}
            >
                {chatGroupIcon ?? ""} {messageSender}: </StyledText>
            <StyledText
                playerKeywordData={props.playerKeywordData}
                roleListKeywordData={props.roleListKeywordData}
                noLinks={props.noLinks}
            >
                {props.message.variant.block===true?"\n":""}{translateChatMessage(props.message.variant, props.playerNames, props.roleLists)}
            </StyledText>
        </span>
        {props.mouseHovering && <div
            className="chat-message-div-small-button-div"
        >
            {
                props.canCopyPaste
                && <CopyButton
                    className="chat-message-div-small-button"
                    text={translateChatMessage(props.message.variant, props.playerNames, props.roleLists)}
                />
            }
            {
                props.myIndex!==undefined && props.mouseHovering && props.forwardButton && props.messageIndex !== undefined
                && <Button
                    className="chat-message-div-small-button material-symbols-rounded"
                    onClick={()=>props.messageIndex !== undefined?GAME_MANAGER.sendControllerInput({
                        id: {type: "forwardMessage", player: props.myIndex?props.myIndex:0}, 
                        selection: {type: "chatMessage", selection: props.messageIndex}
                    }):null}
                >forward</Button>
            }
        </div>}
    </div>;
}

function useContainsMention(message: ChatMessageVariant & { text: string | UnsafeString }, playerNames: UnsafeString[], roleLists: RoleList[]): boolean {
    const myName = useLobbyOrGameState(
        state => {
            if (state.stateType === "game" && state.clientState.type === "player")
                return state.players[state.clientState.myIndex].name
            else if (state.stateType === "lobby" && state.myId) {
                const me = state.players.get(state.myId)
                if (me?.clientType.type === "player") {
                    return me.clientType.name
                }
            } else {
                return undefined;
            }
        },
        ["lobbyClients", "yourId", "yourPlayerIndex", "gamePlayers"]
    );

    const myRole = useLobbyOrGameState(
        state => {
            if (state.stateType === "game" && state.clientState.type === "player") {
                return state.clientState.myRole
            } else {
                return undefined
            }
        },
        ["yourPlayerIndex", "yourRole", "abilityState"]
    );

    const text = encodeString(replaceMentions(message.text, playerNames, roleLists));

    return (
        (myName !== undefined && find(encodeString(myName)).test(text)) ||
        (myRole !== undefined && find('@' + translate('role.' + myRole + '.name')).test(text))
    )
}

export default ChatElement;

function playerListToString(playerList: PlayerIndex[], playerNames: UnsafeString[]): string {
    if (playerList.length === 0) {
        return translate("nobody");
    }
    return playerList.map((playerIndex) => {
        return encodeString(playerNames[playerIndex]);
    }).join(", ");
}
function visitTagListToString(visitTags: VisitTag[]): string {
    if (visitTags === null || visitTags.length === 0) {
        return translate("none");
    }
    return visitTags.map((vT) => {
        return translateVisitTag(vT);
    }).join(", ");
}
function roleListToString(roleList: Role[]): string {
    if (roleList === null || roleList.length === 0) {
        return translate("none");
    }
    return roleList.map((role) => {
        return translate("role."+role+".name")
    }).join(", ");
}

function htmlEncode(str: string): string {
    const div = document.createElement('div');
    div.appendChild(document.createTextNode(str));
    return div.innerHTML;
}

export function encodeString(text: UnsafeString): string {
    return htmlEncode(text as string);
}

function translatePhaseChange(phase: PhaseState, dayNumber: number, playerNames: UnsafeString[]): string {
    switch (phase.type) {
        case "nomination":
            return translate("chatMessage.phaseChange.nomination",
                translate("phase."+phase.type),
                dayNumber,
                phase.trialsLeft
            );
        case "testimony":
        case "judgement":
        case "finalWords":
            return translate("chatMessage.phaseChange.trial",
                translate("phase."+phase.type),
                dayNumber,
                encodeString(playerNames[phase.playerOnTrial])
            );
        case "recess":
            return translate("chatMessage.phaseChange.recess");
        default:
            return translate("chatMessage.phaseChange",
                translate("phase."+phase.type),
                dayNumber
            );
    }
}

export function translateChatMessage(
    message: ChatMessageVariant,
    playerNames: UnsafeString[],
    roleLists: RoleList[]
): string {
    
    switch (message.type) {
        case "lobbyMessage":
            return encodeString(replaceMentions(message.text, playerNames, roleLists));
        case "normal":
            return encodeString(replaceMentions(message.text, playerNames, roleLists));
        case "whisper":
            return translate("chatMessage.whisper", 
                encodeString(playerNames[message.fromPlayerIndex]),
                encodeString(playerNames[message.toPlayerIndex]),
                encodeString(replaceMentions(message.text, playerNames, roleLists))
            );
        case "broadcastWhisper":
            return translate("chatMessage.broadcastWhisper",
                encodeString(playerNames[message.whisperer]),
                encodeString(playerNames[message.whisperee]),
            );
        case "roleAssignment":
            return translate("chatMessage.roleAssignment", 
                translate("role."+message.role+".name")
            );
        case "gainedRoleAbility":
            return translate("chatMessage.gainedRoleAbility", 
                translate("role."+message.role+".name")
            );
        case "playersRoleRevealed":
            return translate("chatMessage.playersRoleRevealed",
                encodeString(playerNames[message.player]),
                translate("role."+message.role+".name")
            );
        case "playersRoleConcealed":
            return translate("chatMessage.playersRoleConcealed",
                encodeString(playerNames[message.player])
            );
        case "tagAdded":
            return translate("chatMessage.tagAdded",
                encodeString(playerNames[message.player]),
                translate("tag."+message.tag+".name"),
                translate("tag."+message.tag)
            );
        case "tagRemoved":
            return translate("chatMessage.tagRemoved",
                encodeString(playerNames[message.player]),
                translate("tag."+message.tag+".name"),
                translate("tag."+message.tag)
            );
        case "playerWonOrLost":
            if(message.won){
                return translate("chatMessage.playerWon",
                    encodeString(playerNames[message.player]), translate("role."+message.role+".name")
                );
            }else{
                return translate("chatMessage.playerLost",
                    encodeString(playerNames[message.player]), translate("role."+message.role+".name")
                );
            }
        case "playerQuit":
            return translate(`chatMessage.playerQuit${message.gameOver ? ".gameOver" : ""}`,
                encodeString(playerNames[message.playerIndex])
            );
        case "youDied":
            return translate("chatMessage.youDied");
        case "phaseChange":
            return translatePhaseChange(message.phase, message.dayNumber, playerNames);
        case "confessionalsPhase":
            return translate("chatMessage.confessionalsPhase",
                translatePhaseChange(message.phase, message.dayNumber, playerNames)
            );
        case "votesHidden":
            if(message.value){
                return translate("chatMessage.votesHidden.true");
            }else{
                return translate("chatMessage.votesHidden.false");
            }
        case "trialInformation":
            return translate("chatMessage.trialInformation",
                message.requiredVotes,
                message.trialsLeft
            );
        case "voted":
            if (message.votee !== null) {
                return translate("chatMessage.voted",
                    encodeString(playerNames[message.voter]),
                    encodeString(playerNames[message.votee]),
                );
            } else {
                return translate("chatMessage.voted.cleared",
                    encodeString(playerNames[message.voter]),
                );
            }
        case "witnessesCalled":
            return translate("chatMessage.witnessesCalled",
                encodeString(playerNames[message.playerOnTrial]),
                playerListToString(message.witnesses, playerNames)
            );
        case "playerNominated":
            return translate("chatMessage.playerNominated",
                encodeString(playerNames[message.playerIndex]),
                playerListToString(message.playersVoted, playerNames)
            );
        case "judgementVerdict":
            return translate("chatMessage.judgementVerdict",
                encodeString(playerNames[message.voterPlayerIndex]),
                translate("verdict."+message.verdict.toLowerCase())
            );
        case "trialVerdict":{
            let hang;
            // Damn
            if (GAME_MANAGER.state.stateType === "game" && modifierInEverySetup(GAME_MANAGER.state.setups, "twoThirdsMajority")) {
                hang = message.innocent <= 2 * message.guilty
            } else {
                hang = message.innocent < message.guilty
            }
            return translate("chatMessage.trialVerdict",
                encodeString(playerNames[message.playerOnTrial]),
                hang?translate("verdict.guilty"):translate("verdict.innocent"),
                message.innocent,
                message.guilty
            );
        }
        case "abilityUsed":

            let out;

            switch (message.selection.type) {
                case "chatGroup":
                    out = message.selection.selection === null ? translate("none") : translate(`chatGroup.${message.selection.selection}.name`);
                    break;
                case "unit":
                    out = translate("chatMessage.abilityUsed.selection.unit");
                    break;
                case "boolean":{
                    let text = null;
                    if(message.selection.selection===true){
                        text = translateChecked("controllerId."+controllerIdToLink(message.abilityId).replace(/\//g, ".") + ".boolean.true");
                        if(text===null)
                            text = " "+translate("on");
                        else
                            text = " "+text;
                    }else{
                        text = translateChecked("controllerId."+controllerIdToLink(message.abilityId).replace(/\//g, ".") + ".boolean.false");
                        if(text===null)
                            text = " "+translate("off");
                        else
                            text = " "+text;
                    }
                    out = translate("chatMessage.abilityUsed.selection.boolean", text);
                    break;
                }
                case "playerList":
                    out = translate("chatMessage.abilityUsed.selection.playerList",
                        playerListToString(message.selection.selection, playerNames)
                    );
                    break;
                case "twoPlayerOption":
                    out = translate("chatMessage.abilityUsed.selection.twoPlayerOption",
                        playerListToString(message.selection.selection===null?[]:message.selection.selection, playerNames)
                    );
                    break;
                case "roleList":
                    out = translate("chatMessage.abilityUsed.selection.roleList",
                        roleListToString(message.selection.selection)
                    );
                    break;
                case "twoRoleOption":
                    out = translate("chatMessage.abilityUsed.selection.twoRoleOption",
                        message.selection.selection[0]===null?translate("none"):translate("role."+message.selection.selection[0]+".name"),
                        message.selection.selection[1]===null?translate("none"):translate("role."+message.selection.selection[1]+".name"),
                    );
                    break;
                case "graveDeathCauses":
                    out = translate("chatMessage.abilityUsed.selection.graveDeathCauses",
                        translateGraveDeathCauses(message.selection.selection)
                    );
                    break;
                case "twoRoleOutlineOption":                    
                    let first = message.selection.selection[0] === null ? 
                        translate("none") :
                        translateOutlineSlot(roleLists, message.selection.selection[0], playerNames);

                    let second = message.selection.selection[1] === null ? 
                        translate("none") :
                        translateOutlineSlot(roleLists, message.selection.selection[1], playerNames);

                    

                    out = translate("chatMessage.abilityUsed.selection.twoRoleOutlineOption", first, second);
                    break;
                case "string":
                    out = translate("chatMessage.abilityUsed.selection.string", encodeString(replaceMentions(message.selection.selection, playerNames, roleLists)));
                    break;
                case "integer":
                    let text = translateChecked("controllerId."+controllerIdToLink(message.abilityId).replace(/\//g, ".") + ".integer." + message.selection.selection);
                    
                    if(text === null){
                        text = message.selection.selection.toString()
                    }

                    out = translate("chatMessage.abilityUsed.selection.integer", text);
                    break;
                default:
                    out = "";
            }
            
            let abilityIdString = translateControllerID(message.abilityId);

            return translate("chatMessage.abilityUsed", encodeString(playerNames[message.player]), abilityIdString, out);
        case "playerEnfranchised":
            return translate("chatMessage.playerEnfranchised",
                encodeString(playerNames[message.playerIndex]),
            );
        case "martyrRevealed":
            return translate("chatMessage.martyrRevealed",
                encodeString(playerNames[message.martyr]),
            );
        case "reporterReport":
            return translate("chatMessage.reporterReport",
                encodeString(replaceMentions(message.report, playerNames, roleLists))
            );
        case "playerIsBeingInterviewed":
            return translate("chatMessage.playerIsBeingInterviewed",
                encodeString(playerNames[message.playerIndex]),
            );
        case "jailedTarget":
            return translate("chatMessage.jailedTarget",
                encodeString(playerNames[message.playerIndex]),
            );
        case "jailedSomeone":
            return translate("chatMessage.jailedSomeone",
                encodeString(playerNames[message.playerIndex])
            );
        case "wardenPlayersImprisoned":
            return translate("chatMessage.wardenPlayersImprisoned",
                playerListToString(message.players, playerNames)
            )
        case "deputyKilled":
            return translate("chatMessage.deputyKilled",
                encodeString(playerNames[message.shot])
            );
        case "puppeteerPlayerIsNowMarionette":
            return translate("chatMessage.puppeteerPlayerIsNowMarionette",
                encodeString(playerNames[message.player])
            );
        case "recruiterPlayerIsNowRecruit":
            return translate("chatMessage.recruiterPlayerIsNowRecruit",
                encodeString(playerNames[message.player])
            );
        case "godfatherBackup":
            if (message.backup !== null) {
                return translate("chatMessage.godfatherBackup", encodeString(playerNames[message.backup]));
            } else {
                return translate("chatMessage.godfatherBackup.nobody");
            }
        /* NIGHT */
        case "godfatherBackupKilled":
            return translate("chatMessage.godfatherBackupKilled", encodeString(playerNames[message.backup]));
        case "detectiveResult":
            return translate("chatMessage.detectiveResult." + (message.suspicious ? "suspicious" : "innocent"));
        case "snoopResult":
            return translate("chatMessage.snoopResult." + (message.townie ? "townie" : "inconclusive"));
        case "potionMasterLoyalists":
            if (message.counts.length === 0) {
                return translate("chatMessage.potionMasterLoyalists.none");
            }
            return translate("chatMessage.potionMasterLoyalists",
                message.counts.map(([conclusion, count]) =>
                    count + " " + translate("conclusion.loyalist." + conclusion + (count === 1 ? "" : ":var.0"))
                ).join(", ")
            );
        case "seerRoleChanges":
            return translate("chatMessage.seerRoleChanges", message.roleChanges, message.roleChangesTonight);
        case "polymathSnoopResult":
            return translate(message.inno ? "chatMessage.detectiveResult.innocent" : "chatMessage.snoopResult.inconclusive");
        case "gossipResult":
            return translate("chatMessage.gossipResult." + (message.enemies ? "enemies" : "none"));
        case "tallyClerkResult":
            return translate("chatMessage.tallyClerkResult", message.evilCount);
        case "dreamwalkerTarget":
            return translate("chatMessage.dreamwalkerTarget", encodeString(playerNames[message.target]));
        case "dreamwalkerResult":
            if (message.result.length == 0) {
                return translate("chatMessage.dreamwalkerResult.none");
            }else{
                return encodeString(replaceMentions(translate("chatMessage.dreamwalkerResult",
                    message.result.map((role)=>translate("role."+role+".name")).join(", ")
                ), playerNames, roleLists))
            }
        case "lookoutResult":
            return translate("chatMessage.lookoutResult", playerListToString(message.players, playerNames));
        case "spyMafiaVisit":
            return translate("chatMessage.spyMafiaVisit", playerListToString(message.players, playerNames));
        case "spyBug":
            return translate("chatMessage.spyBug", visitTagListToString(message.visitTags));
        case "trackerResult":
            return translate("chatMessage.trackerResult", playerListToString(message.players, playerNames));
        case "seerResult":
            return translate("chatMessage.seerResult." + (message.enemies ? "enemies" : "friends"));
        case "psychicEvil":
            return translate(
                "chatMessage.psychicEvil",
                encodeString(playerNames[message.first]),
                encodeString(playerNames[message.second])
            );
        case "psychicGood":
            return translate(
                "chatMessage.psychicGood",
                encodeString(playerNames[message.player])
            );
        case "auditorResult":
            return encodeString(replaceMentions(translateAuditorResult(message.outlineIndex, message.result, roleLists.length), playerNames, roleLists));
        case "trapState":
            return translate("chatMessage.trapState."+message.state.type);
        case "trapStateEndOfNight":
            return translate("chatMessage.trapStateEndOfNight."+message.state.type);
        case "playerRoleAndAlibi":
            return translate("chatMessage.playerRoleAndAlibi",
                encodeString(playerNames[message.player]),
                translate("role."+message.role+".name"),
                encodeString(replaceMentions(message.will, playerNames, roleLists))
            );
        case "informantResult":
            return translate("chatMessage.informantResult",
                encodeString(playerNames[message.player]),
                translate("role."+message.role+".name"),
                translate("chatMessage.informantResult.visited", playerListToString(message.visited, playerNames)),
                translate("chatMessage.informantResult.visitedBy", playerListToString(message.visitedBy, playerNames)),
                translate("chatMessage.informantResult.winCondition", translateWinCondition(message.winCondition))
            );
        case "ambusherCaught":
            return translate("chatMessage.ambusherCaught",
                encodeString(playerNames[message.ambusher])
            );
        case "mercenaryHits":
            return translate("chatMessage.mercenaryHits", roleListToString(message.roles));
        case "mercenaryResult":
            return translate("chatMessage.mercenaryResult."+(message.hit?"hit":"notHit"));
        case "mediumHauntStarted":
            return translate("chatMessage.mediumHauntStarted", encodeString(playerNames[message.medium]), encodeString(playerNames[message.player]));
        case "mediumSeance":
            return translate("chatMessage.mediumSeance", encodeString(playerNames[message.medium]), encodeString(playerNames[message.player]));
        case "youWerePossessed":
            return translate("chatMessage.youWerePossessed");
        case "targetHasRole":
            return translate("chatMessage.targetHasRole", translate("role."+message.role+".name"));
        case "targetHasWinCondition":
            return translate("chatMessage.targetHasWinCondition", translateWinCondition(message.winCondition));
        case "werewolfTrackingResult":
            return translate("chatMessage.werewolfTrackingResult", 
                encodeString(playerNames[message.trackedPlayer]),
                playerListToString(message.players, playerNames)
            );
        case "wildcardConvertFailed":
            return translate("chatMessage.wildcardConvertFailed", translate("role."+message.role+".name"));
        case "chronokaiserSpeedUp":
            return translate("chatMessage.chronokaiserSpeedUp", message.percent);
        case "nextKrampusAbility":
            return translate(`chatMessage.nextKrampusAbility.${message.ability}`);
        case "gameOver": {
            return translateGameOverConclusions(message.synopsis.conclusions) + '\n'
                + message.synopsis.playerSynopses
                    .map((synopsis, index) => 
                        translate(`chatMessage.gameOver.player.won.${synopsis.won}`, encodeString(playerNames![index]))
                            + ` (${translateOutlineSlot(roleLists, synopsis.outlineAssignment.roleOutlineIndex, playerNames)}`
                            + `: ${getPlayerSynopsisStates(synopsis)
                                .map(crumb => 
                                    translate("chatMessage.gameOver.player.crumb",
                                        crumb.insiderGroups.map(group => translate("chatGroup."+group+".icon")).join("|") || translate("chatGroup.all.icon"),
                                        translateWinCondition(crumb.winCondition), 
                                        translate(`role.${crumb.role}.name`)
                                    )
                                )
                                .join(" → ")}`
                            + `)`
                    ).join('\n');
        }
        case "playerForwardedMessage":
            return translate(`chatMessage.playerForwardedMessage`, encodeString(playerNames[message.forwarder]));
        case "fragileVestBreak":
            return translate(
                `chatMessage.fragileVestBreak`,
                translate("defense."+message.defense),
                encodeString(playerNames[message.playerWithVest])
            );
        case "mercenaryYouAreAHit":
        case "deputyShotYou":
        case "mediumExists":
        case "youGuardedSomeone":
        case "youWereGuarded":
        case "revolutionaryWon":
        case "wardblocked":
        case "roleBlocked":
        case "someoneSurvivedYourAttack":
        case "transported":
        case "youSurvivedAttack":
        case "youArePoisoned":
        case "silenced":
        case "brained":
        case "martyrFailed":
        case "martyrWon":
        case "targetsMessage":
        case "psychicFailed":
        case "phaseFastForwarded":
        case "gamePaused":
        case "gameResumed":
        case "pawnVisitedYou":
        case "invalidWhisper":
        case "politicianCountdownStarted":
        case "youAttackedSomeone":
        case "youWereAttacked":
        case "werewolfTracked":
            return translate("chatMessage."+message.type);
        case "playerDied":
        case "kiraResult":
        default:
            console.error("Unknown message type " + (message as any).type + ":");
            console.error(message);
            return "FIXME: " + translate("chatMessage." + message);
    }
}
interface PlayerSynopsisState {
    night: number | null,
    role: Role,
    winCondition: WinCondition,
    insiderGroups: InsiderGroup[]
}
export function getPlayerSynopsisStates(playerSynopsis: PlayerSynopsis): PlayerSynopsisState[] {
    const states: PlayerSynopsisState[] = [
        { ...playerSynopsis.outlineAssignment, night: null }
    ];
    for (const crumb of playerSynopsis.crumbs) {
        const previous = states.at(-1)!;
        const modify = previous.night !== null && previous.night === crumb.night; 
        const state = modify ? previous : { ...previous };
        state.night = crumb.night;
        if ("roleChange" in crumb)
            state.role = crumb.roleChange
        else if ("winConditionChange" in crumb)
            state.winCondition = crumb.winConditionChange
        else if ("insiderGroupChange" in crumb)
            state.insiderGroups = crumb.insiderGroupChange
        else {
            // We probably don't care about what happened
            continue;
        }

        if (!modify) {
            states.push(state)
        }
    }
    return states;
}

export type ChatMessageIndex = number;
export type ChatMessage = {
    nightResult?: boolean
    variant: ChatMessageVariant
    chatGroup: ChatGroup | null
}
export type ChatMessageVariant = {
    type: "lobbyMessage",
    sender: UnsafeString,
    text: UnsafeString
} | {
    type: "normal", 
    messageSender: MessageSender,
    text: UnsafeString,
    block: boolean
} | {
    type: "whisper", 
    fromPlayerIndex: PlayerIndex, 
    toPlayerIndex: PlayerIndex, 
    text: UnsafeString
} | {
    type: "broadcastWhisper", 
    whisperer: PlayerIndex, 
    whisperee: PlayerIndex 
} | 
// System
{
    type: "roleAssignment", 
    role: Role
} | {
    type: "gainedRoleAbility", 
    role: Role
} | {
    type: "playerDied", 
    grave: Grave
} | {
    type: "playersRoleRevealed",
    role: Role,
    player: PlayerIndex
} | {
    type: "playersRoleConcealed",
    player: PlayerIndex
} | {
    type: "tagAdded",
    player: PlayerIndex,
    tag: Tag
} | {
    type: "tagRemoved",
    player: PlayerIndex,
    tag: Tag
} | {
    type: "gameOver"
    synopsis: {
        playerSynopses: PlayerSynopsis[],
        conclusions: Conclusion[]
    }
} | {
    type: "playerWonOrLost",
    player: PlayerIndex,
    won: boolean,
    role: Role
} | {
    type: "playerQuit",
    playerIndex: PlayerIndex
    gameOver: boolean,
} | {
    type: "phaseChange", 
    phase: PhaseState,
    dayNumber: number
} | {
    type: "confessionalsPhase",
    phase: PhaseState,
    dayNumber: number
} | 
// Trial
{
    type: "votesHidden",
    value: boolean
} | {
    type: "trialInformation", 
    requiredVotes: number, 
    trialsLeft: number
} | {
    type: "voted", 
    voter: PlayerIndex, 
    votee: PlayerIndex | null 
} | {
    type: "witnessesCalled", 
    playerOnTrial: PlayerIndex, 
    witnesses: PlayerIndex[] 
} | {
    type: "playerNominated", 
    playerIndex: PlayerIndex,
    playersVoted: PlayerIndex[]
} | {
    type: "judgementVerdict", 
    voterPlayerIndex: PlayerIndex, 
    verdict: Verdict
} | {
    type: "trialVerdict", 
    playerOnTrial: PlayerIndex, 
    innocent: number, 
    guilty: number
} | 
// Misc.
{
    type: "abilityUsed", 
    player: PlayerIndex,
    abilityId: ControllerID,
    selection: ControllerSelection
    
} | {
    type: "phaseFastForwarded"
} | {
    type: "gamePaused"
} | {
    type: "gameResumed"
} |
// Role-specific
{
    type: "playerEnfranchised", 
    playerIndex: PlayerIndex
} | {
    type: "invalidWhisper"
} | {
    type: "politicianCountdownStarted"
} | {
    type: "reporterReport",
    report: UnsafeString
} | {
    type: "playerIsBeingInterviewed",
    playerIndex: PlayerIndex
} | {
    type: "jailedTarget"
    playerIndex: PlayerIndex
} | {
    type: "jailedSomeone",
    playerIndex: PlayerIndex
} | {
    type: "wardenPlayersImprisoned",
    players: PlayerIndex[]
} | {
    type: "mediumHauntStarted",
    medium: PlayerIndex,
    player: PlayerIndex
} | {
    type: "mediumSeance",
    medium: PlayerIndex,
    player: PlayerIndex
} | {
    type: "mediumExists"
} | {
    type: "deputyKilled",
    shot: PlayerIndex
} | {
    type: "deputyShotYou"
} | {
    type: "puppeteerPlayerIsNowMarionette",
    player: PlayerIndex
} | {
    type: "recruiterPlayerIsNowRecruit",
    player: PlayerIndex
} | {
    type: "roleBlocked"
} | {
    type: "someoneSurvivedYourAttack"
} | {
    type: "youSurvivedAttack"
} | {
    type: "youWereAttacked"
} | {
    type: "youAttackedSomeone"
} | {
    type: "youArePoisoned"
} |
/* Role-specific */
{
    type: "wardblocked"
} | {
    type: "detectiveResult", 
    suspicious: boolean
} | {
    type: "snoopResult", 
    townie: boolean
} | {
    type: "polymathSnoopResult", 
    inno: boolean
} | {
    type: "potionMasterLoyalists",
    counts: [Conclusion, number][]
} | {
    type: "seerRoleChanges",
    roleChanges: number,
    roleChangesTonight: number
} | {
    type: "gossipResult",
    enemies: boolean
} | {
    type: "tallyClerkResult",
    evilCount: number
} | {
    type: "lookoutResult", 
    players: PlayerIndex[]
} | {
    type: "spyMafiaVisit", 
    players: PlayerIndex[]
} | {
    type: "spyBug", 
    visitTags: VisitTag[]
} | {
    type: "trackerResult",
    players: PlayerIndex[]
} | {
    type: "seerResult",
    enemies: boolean
} | {
    type: "psychicGood",
    player: PlayerIndex
} | {
    type: "psychicEvil",
    first: PlayerIndex,
    second: PlayerIndex
} | {
    type: "psychicFailed"
} | {
    type: "auditorResult",
    outlineIndex: number,
    result: AuditorResult,
} | {
    type: "dreamwalkerResult",
    result: Role[],
} | {
    type: "dreamwalkerTarget",
    target: PlayerIndex,
} | {
    type: "engineerVisitorsRole",
    role: Role
} | {
    type: "trapState",
    state: {
        type: "dismantled" | "ready" | "set"
    }
} | {
    type: "trapStateEndOfNight",
    state: {
        type: "dismantled" | "ready" | "set"
    }
} | {
    type: "fragileVestBreak",
    playerWithVest: PlayerIndex,
    defense: DefensePower
} | {
    type: "youGuardedSomeone"
} | {
    type: "youWereGuarded"
} | {
    type: "youDied"
} | {
    type: "transported"
} | {
    type: "godfatherBackup",
    backup: PlayerIndex | null
} | {
    type: "godfatherBackupKilled",
    backup: PlayerIndex
} | {
    type: "silenced"
} | {
    type: "brained"
} | {
    type: "playerRoleAndAlibi",
    player: PlayerIndex,
    role: Role,
    will: UnsafeString
} | {
    type: "informantResult", 
    player: PlayerIndex
    role: Role,
    visitedBy: PlayerIndex[],
    visited: PlayerIndex[],
    winCondition: WinCondition
} | {
    type: "ambusherCaught",
    ambusher: PlayerIndex
} | {
    type: "youWerePossessed"
} | {
    type: "targetHasRole",
    role: Role
} | {
    type: "targetHasWinCondition",
    winCondition: WinCondition
} | {
    type: "targetsMessage",
    message: ChatMessageVariant
} | {
    type: "playerForwardedMessage",
    forwarder: PlayerIndex,
    message: ChatMessageVariant
} | {
    type: "werewolfTrackingResult",
    trackedPlayer: PlayerIndex
    players: PlayerIndex[]
} | {
    type: "wildcardConvertFailed",
    role: Role
} | {
    type: "revolutionaryWon"
} | {
    type: "chronokaiserSpeedUp"
    percent: number
} | {
    type: "mercenaryHits",
    roles: Role[]
} | {
    type: "mercenaryResult",
    hit: boolean
} | {
    type: "mercenaryYouAreAHit"
} | {
    type: "pawnVisitedYou"
} | {
    type: "kiraResult",
    result: {
        guesses: KiraResult
    }
} | {
    type: "martyrFailed"
} | {
    type: "martyrWon"
} | {
    type: "martyrRevealed",
    martyr: PlayerIndex
} | {
    type: "nextKrampusAbility",
    ability: "doNothing" | "kill"
} | {
    type: "werewolfTracked"
}

export type MessageSender = {
    type: "player", 
    player: PlayerIndex
} | {
    type: "spectator",
    name: string
} | {
    type: "livingToDead",
    player: PlayerIndex,
} | {
    type: "jailor" | "reporter"
}

function translateGameOverConclusions(conclusions: Conclusion[]): string {
    if (conclusions.length === 1) {
        const conclusion = conclusions[0];
        return translateChecked(`chatMessage.gameOver.conclusion.${conclusion}`)
            ?? translate(`chatMessage.gameOver.conclusion.unknown`, translateConclusion(conclusion));
    }

    // The nice list paired with one other conclusion can have its own message
    if (conclusions.length === 2 && conclusions.includes("niceList")) {
        const other = conclusions.find(conclusion => conclusion !== "niceList")!;
        const special = translateChecked(`chatMessage.gameOver.conclusions.niceList.${other}`);
        if (special !== null) return special;
    }

    return translate(
        "chatMessage.gameOver.conclusions.multiple",
        conclusions.map(conclusion => translateConclusion(conclusion)).join(", ")
    );
}


/**
 * The Auditor's result, with outline mentions (`@o3`, `@oB3`) for replaceMentions.
 * With one setup, it's one line. With more, it's a line for each setup.
 */
export function translateAuditorResult(outlineIndex: number, result: AuditorResult, setupCount: number): string {
    const translateRoles = (roles: Role[]) => roles.map(role => translate("role."+role+".name")).join(", ");

    if (setupCount <= 1 && result.length <= 1) {
        const roles = result[0];
        return roles === null || roles === undefined
            ? translate("chatMessage.auditorResult.onlyOneRole", outlineIndex + 1)
            : translate("chatMessage.auditorResult", outlineIndex + 1, translateRoles(roles));
    }

    return [
        translate("chatMessage.auditorResult.setups", outlineIndex + 1),
        ...result.map((roles, setupIndex) => {
            const outline = setupLetter(setupIndex) + (outlineIndex + 1);
            return roles === null
                ? translate("chatMessage.auditorResult.setup.onlyOneRole", outline)
                : translate("chatMessage.auditorResult.setup", outline, translateRoles(roles));
        })
    ].join("\n");
}
