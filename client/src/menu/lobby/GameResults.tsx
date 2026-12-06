import { ReactElement, ReactNode, useContext, useEffect, useMemo, useState } from "react";
import "./gameResults.css"
import { PlayerSynopsis, SynopsisCrumb } from "../../game/packet";
import ChatElement, { encodeString } from "../../components/ChatMessage";
import translate from "../../game/lang";
import { Conclusion, translateConclusion, translateWinCondition } from "../../game/gameState.d";
import { RoleList, translateInsiderGroups, translateRoleOutline } from "../../game/roleListState.d";
import StyledText, { getStyledHtmlFromString, KeywordDataMap, TokenData } from "../../components/StyledText";
import GraveComponent from "../../components/grave";
import { loadStreakParsed, saveStreak, Streak } from "../../game/localStorage";
import { createPlayer } from "../../game/gameState";
import { MobileContext } from "../Anchor";
import Icon from "../../components/Icon";

const DAY_IN_MS = 86_400_000;
const WEEK_IN_MS = DAY_IN_MS * 7;

type StreakProgress = {
    length: number,
    advanced: boolean,
    lastPlayed: number,
    justDied: boolean
}

type StreakWeek = {
    weekNumber: number,
    state: "complete" | "current" | "next" | "upcoming"
}

type StreakGoal = {
    target: number,
    reachedGoal: number | null
}

export default function GameResults(props: Readonly<{
    playerSynopsis: PlayerSynopsis
    playerNames: string[],
    conclusion: Conclusion,
    roleList: RoleList
}>): ReactElement {
    const [streakProgress] = useState<StreakProgress>(() => getStreakProgress(loadStreakParsed()));

    useEffect(() => {
        saveStreak({
            length: streakProgress.length,
            lastPlayed: streakProgress.lastPlayed
        });
    }, [streakProgress]);

    return <div className="game-results">
        <GameSummary {...props}/>
        <PersonalSummary conclusion={props.conclusion} won={props.playerSynopsis.won} progress={streakProgress}/>
    </div>
}

function GameSummary(props: Readonly<{
    playerSynopsis: PlayerSynopsis
    playerNames: string[],
    conclusion: Conclusion,
    roleList: RoleList
}>): ReactElement {

    const players = useMemo(() => {
        return props.playerNames.map((name, index) => createPlayer(name, index))
    }, [props.playerNames])

    const playerNames = useMemo(() => {
        return players.map(player => player.toString())
    }, [players]);

    const PLAYER_KEYWORD_DATA: KeywordDataMap = useMemo(() => {
        return Object.fromEntries(players.map((player) => {
            return [encodeString(player.toString()), [
                { style: "keyword-player-number", replacement: (player.index + 1).toString() },
                { replacement: " " },
                { style: "keyword-player", replacement: encodeString(player.name) }
            ]] as [string, TokenData[]]
        }))
    }, [players]);
    
    const PLAYER_SENDER_KEYWORD_DATA: KeywordDataMap = useMemo(() => {
        return Object.fromEntries(players.map((player) => {
            return [encodeString(player.toString()), [
                { style: "keyword-player-number", replacement: (player.index + 1).toString() },
                { replacement: " " },
                { style: "keyword-player-sender", replacement: encodeString(player.name) }
            ]] as [string, TokenData[]]
        }))
    }, [players]);

    const ROLE_LIST_KEYWORD_DATA: KeywordDataMap = useMemo(() => {
        return Object.fromEntries(props.roleList.map((outline, index) => {
            return [`${index + 1}: ` + translateRoleOutline(outline, playerNames), [
                { style: "keyword-outline-number", replacement: (index + 1).toString() },
                { replacement: " " },
                { style: "keyword-outline", replacement: getStyledHtmlFromString(translateRoleOutline(outline, playerNames), PLAYER_KEYWORD_DATA, {}) },
            ]] as [string, TokenData[]]
        }))
    }, [props.roleList, playerNames, PLAYER_KEYWORD_DATA]);

    const crumbs = props.playerSynopsis.crumbs;

    return <div className="game-summary">
        <h2 className="game-summary-heading">
            <StyledText>
                {translate("menu.gameResults.story")}
            </StyledText>
        </h2>
        <ol className="story">
            <Beat time={translate("menu.gameResults.story.start")} className="graveyard-menu-colors">
                <StyledText>
                    {translate("menu.gameResults.story.beat.initial",
                        translateRoleOutline(props.roleList[props.playerSynopsis.outlineAssignment.roleOutlineIndex], playerNames),
                        translate("role." + props.playerSynopsis.outlineAssignment.role + ".name"),
                        translateWinCondition(props.playerSynopsis.outlineAssignment.winCondition),
                        translateInsiderGroups(props.playerSynopsis.outlineAssignment.insiderGroups, true)
                    )}
                </StyledText>
            </Beat>
            {crumbs.map((crumb, i) => <Crumb
                key={i}
                crumb={crumb}
                // Label only the first beat of each phase, so a busy night reads as one group
                showTime={i === 0 || crumbs[i - 1].night !== crumb.night}
                playerNames={props.playerNames}
                roleList={props.roleList}
            />)}
            <Beat time={translate("menu.gameResults.story.end")}>
                <StyledText>
                    {translate("menu.gameResults.story.beat.won." + props.playerSynopsis.won)}
                </StyledText>
            </Beat>
            <Beat time={null} className="will-menu-colors alibi">
                {translate("menu.gameResults.yourAlibi")}
                <ChatElement 
                    message={{ chatGroup: "all", variant: {
                        type: "normal",
                        block: true,
                        messageSender: {
                            type: "player",
                            player: props.playerSynopsis.index
                        },
                        text: props.playerSynopsis.latestAlibi
                    }}}
                    playerNames={playerNames as string[]}
                    roleList={props.roleList}
                    playerKeywordData={PLAYER_KEYWORD_DATA}
                    playerSenderKeywordData={PLAYER_SENDER_KEYWORD_DATA}
                    roleListKeywordData={ROLE_LIST_KEYWORD_DATA}
                />
            </Beat>
        </ol>
    </div>
}

function Beat(props: Readonly<{
    time: string | null,
    className?: string,
    children: ReactNode
}>): ReactElement {
    return <li className="beat-row">
        <span className="beat-time">{props.time}</span>
        <span className="beat-rail" aria-hidden="true"/>
        <div className={"beat " + (props.className ?? "")}>
            {props.children}
        </div>
    </li>
}

function PersonalSummary(props: Readonly<{
    conclusion: Conclusion,
    won: boolean,
    progress: StreakProgress
}>): ReactElement {
    const mobile = useContext(MobileContext)!;

    return <div className="personal-summary">
        <section className={"game-outcome " + (props.won ? "won" : "lost")}>
            <h2 className="game-outcome-title">{translate("menu.gameResults.title")}</h2>
            <StyledText className="game-outcome-result">
                {props.won ? translate("menu.gameResults.youWon") : translate("menu.gameResults.youLost")}
            </StyledText>
            <StyledText className="game-outcome-conclusion">
                {translate("menu.gameResults.conclusion", translateConclusion(props.conclusion))}
            </StyledText>
        </section>
        <StreakTracker progress={props.progress}/>
        {mobile && <section className="summary-below-indicator">
            <Icon>arrow_downward</Icon>{translate("menu.gameResults.gameResultsBelow")}
        </section>}
    </div>
}

function StreakTracker(props: Readonly<{
    progress: StreakProgress
}>): ReactElement {
    const streakGoal = useMemo<StreakGoal>(() => getStreakGoal(props.progress.length), [props.progress.length]);

    const streakWeeks = useMemo<StreakWeek[]>(
        () => getStreakWeeks(props.progress.length, streakGoal.target),
        [props.progress.length, streakGoal.target]
    );

    return <section className="streak-tracker">
        <div className="streak-headline">
            <Icon className="streak-flame" aria-hidden="true">local_fire_department</Icon>
            <div className="streak-count">
                <strong>{props.progress.length}</strong>
                <span>{translate("menu.gameResults.streak.weeks")}</span>
            </div>
        </div>
        <p className="streak-status">
            {props.progress.justDied
                ? translate("menu.gameResults.streak.justDied")
                : streakGoal.reachedGoal !== null
                    ? translate("menu.gameResults.streak.goalReached", streakGoal.reachedGoal, streakGoal.target)
                    : (
                        props.progress.advanced
                            ? translate("menu.gameResults.streak.advanced")
                            : translate("menu.gameResults.streak.saved")
                    )
            }
        </p>
        <div className="streak-goal">
            <span className="streak-goal-label">{translate("menu.gameResults.streak.goal", streakGoal.target)}</span>
            <ol
                className="streak-week-grid"
                role="progressbar"
                aria-label={translate("menu.gameResults.streak.weekLabel")}
                aria-valuemin={0}
                aria-valuemax={streakGoal.target}
                aria-valuenow={props.progress.length}
            >
                {streakWeeks.map(week => <li
                    key={week.weekNumber}
                    className={"streak-week " + week.state}
                    title={translate(
                        week.state === "complete" || week.state === "current"
                            ? "menu.gameResults.streak.weekNumber"
                            : week.state === "next"
                                ? "menu.gameResults.streak.nextWeek"
                                : "menu.gameResults.streak.weekUpcoming",
                        week.weekNumber
                    )}
                >
                    {week.weekNumber}
                </li>)}
            </ol>
        </div>
    </section>
}

/**
 * The weeks shown in the progress grid: those between the previous milestone and the next one.
 */
function getStreakWeeks(length: number, target: number): StreakWeek[] {
    const first = getPreviousStreakGoal(target) + 1;
    return Array.from({ length: target - first + 1 }, (_, index) => {
        const weekNumber = first + index;
        let state: StreakWeek["state"];
        if (weekNumber < length) state = "complete";
        else if (weekNumber === length) state = "current";
        else if (weekNumber === length + 1) state = "next";
        else state = "upcoming";
        return { weekNumber, state };
    });
}

function getStreakGoal(length: number): StreakGoal {
    const reachedGoal = isStreakGoal(length) ? length : null;
    const target = reachedGoal === null ? getCurrentStreakGoal(length) : getNextStreakGoal(length);

    return {
        target,
        reachedGoal
    };
}

function getCurrentStreakGoal(length: number): number {
    if (length < 5) return 5;
    if (length < 10) return 10;

    return Math.ceil(length / 10) * 10;
}

function getNextStreakGoal(length: number): number {
    if (length < 5) return 5;
    if (length < 10) return 10;

    return length + 10;
}

function getPreviousStreakGoal(target: number): number {
    if (target <= 5) return 0;
    if (target <= 10) return 5;

    return target - 10;
}

function isStreakGoal(length: number): boolean {
    return length === 5 || length === 10 || (length > 10 && length % 10 === 0);
}

function getStreakProgress(streak: Streak): StreakProgress {
    const now = Date.now();
    const thisWeekStart = getWeekStart(now);
    const lastPlayedWeekStart = streak.lastPlayed === null ? null : getWeekStart(streak.lastPlayed);

    let length = streak.length;
    let advanced = false;
    let justDied = false;

    if (lastPlayedWeekStart === null) {
        length = 1;
        advanced = true;
    } else if (lastPlayedWeekStart === thisWeekStart) {
        length = Math.max(1, streak.length);
    } else if (lastPlayedWeekStart === thisWeekStart - WEEK_IN_MS) {
        length = Math.max(1, streak.length) + 1;
        advanced = true;
    } else {
        length = 1;
        justDied = true;
        advanced = true;
    }

    return {
        length,
        advanced,
        lastPlayed: now,
        justDied
    }
}

function getDayStart(time: number): number {
    const date = new Date(time);
    date.setHours(0, 0, 0, 0);
    return date.getTime();
}

function getWeekStart(time: number): number {
    const date = new Date(getDayStart(time));
    date.setDate(date.getDate() - date.getDay());
    return date.getTime();
}

function Crumb(props: Readonly<{
    showTime: boolean,
    playerNames: string[],
    roleList: RoleList,
    crumb: SynopsisCrumb
}>): ReactElement {
    const crumb = props.crumb;

    const [className, inner]: [string, ReactNode] = useMemo(() => {
        if ("roleChange" in crumb) {
            return [
                'role-specific-colors',
                <StyledText>
                    {translate("menu.gameResults.story.beat.roleChange", translate("role." + crumb.roleChange + ".name"))}
                </StyledText>
            ]
        } else if ("winConditionChange" in crumb) {
            return [
                'will-menu-colors',
                <StyledText>
                    {translate("menu.gameResults.story.beat.winConditionChange", translateWinCondition(crumb.winConditionChange))}
                </StyledText>
            ] 
        } else if ("insiderGroupChange" in crumb) {
            return [
                'chat-menu-colors',
                <StyledText>
                    {translate("menu.gameResults.story.beat.insiderGroupChange", translateInsiderGroups(crumb.insiderGroupChange, true))}
                </StyledText>
            ]
        } else if ("died" in crumb) {
            return [
                'graveyard-menu-colors',
                <StyledText>
                    {translate("menu.gameResults.story.beat.died")}
                </StyledText>
            ]
        } else if ("grave" in crumb) {
            return [
                'graveyard-menu-colors',
                <>
                    {translate("menu.gameResults.story.beat.grave")}
                    <GraveComponent grave={crumb.grave} playerNames={props.playerNames} roleList={props.roleList}/>
                </>
            ]
        } else {
            return ['', "ERROR"]
        }
    }, [crumb, props.playerNames, props.roleList])

    const time = props.showTime
        ? (crumb.night === null
            ? translate("menu.gameResults.story.day")
            : translate("menu.gameResults.story.night", crumb.night))
        : "";

    return <Beat time={time} className={className}>
        {inner}
    </Beat>
}
