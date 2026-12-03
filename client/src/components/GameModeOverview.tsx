import React, { ReactElement, useContext, useEffect, useMemo, useRef, useState } from "react";
import Masonry from "react-responsive-masonry";
import translate, { translateChecked } from "../game/lang";
import { Role, roleJsonData } from "../game/roleState.d";
import { getAllRoles, RoleList, RoleSet } from "../game/roleListState.d";
import { MODIFIERS, ModifierID } from "../game/modifiers";
import { replaceMentions } from "..";
import DUMMY_NAMES from "../resources/dummyNames.json";
import DUMMY_ROLE_LIST from "../resources/dummyRoleList.json";
import { useLobbyOrGameState } from "./useHooks";
import StyledText from "./StyledText";
import { WikiStyledText } from "./WikiArticle";
import WikiCoverCard from "./WikiCoverCard";
import { WikiArticleLink } from "./WikiArticleLink";
import { AnchorControllerContext, TooltipContext } from "../menu/Anchor";
import { Button } from "./Button";
import Icon from "./Icon";
import "./gameModeOverview.css";

/// The order role sets appear in in the overview.
/// Each role is listed under the most specific of these sets that it belongs to.
const OVERVIEW_ROLE_SETS = [
    "townInvestigative", "townProtective", "townKilling", "townSupport", "town",
    "mafiaKilling", "mafiaSupport", "mafia",
    "neutral", "minions", "fiends", "cult"
] as const satisfies readonly RoleSet[];
type OverviewRoleSet = typeof OVERVIEW_ROLE_SETS[number];

/// The broad role sets, which a role is only listed under if it has no more specific one.
const BROAD_ROLE_SETS: RoleSet[] = ["town", "townCommon", "mafia"];

function isOverviewRoleSet(set: RoleSet): set is OverviewRoleSet {
    return (OVERVIEW_ROLE_SETS as readonly RoleSet[]).includes(set);
}

function overviewRoleSet(role: Role): OverviewRoleSet {
    const roleData = roleJsonData()[role];
    const roleSets = roleData.roleSets as RoleSet[];
    const specific = roleSets.find(set => !BROAD_ROLE_SETS.includes(set) && isOverviewRoleSet(set));
    if (specific !== undefined) return specific as OverviewRoleSet;
    if (isOverviewRoleSet(roleData.mainRoleSet)) return roleData.mainRoleSet;
    return (roleSets.find(isOverviewRoleSet) as OverviewRoleSet | undefined) ?? "neutral";
}

function wikiText(key: string): string | null {
    const text = translateChecked(key);
    if (text === null) return null;
    return replaceMentions(text, DUMMY_NAMES, DUMMY_ROLE_LIST as RoleList) as string;
}

type OverviewEntry = {
    id: WikiArticleLink,
    name: string,
    reminder: string,
    details: string | null
};

type OverviewSection = {
    key: string,
    title: string,
    entries: OverviewEntry[]
};

function roleEntry(role: Role): OverviewEntry {
    return {
        id: `role/${role}` as WikiArticleLink,
        name: translate(`role.${role}.name`),
        reminder: wikiText(`wiki.article.role.${role}.reminder`) ?? translate("wiki.article.role.noReminder"),
        details: wikiText(`wiki.article.role.${role}.guide`)
    };
}

function modifierEntry(modifier: ModifierID): OverviewEntry {
    const text = wikiText(`wiki.article.modifier.${modifier}.text`);
    return {
        id: `modifier/${modifier}` as WikiArticleLink,
        name: translate(`wiki.article.modifier.${modifier}.title`),
        reminder: wikiText(`wiki.article.modifier.${modifier}.reminder`) ?? text ?? "",
        details: text
    };
}

/**
 * An overview, like a Blood on the Clocktower script, of the enabled roles, grouped by role set,
 * followed by the enabled modifiers. Opened as a cover card from the game mode menu.
 */
export default function GameModeOverview(): ReactElement {
    const enabledRoles = useLobbyOrGameState(
        state => state.enabledRoles,
        ["enabledRoles"],
        getAllRoles()
    )!;
    const enabledModifiers = useLobbyOrGameState(
        state => state.modifierSettings.keys(),
        ["modifierSettings"],
        [] as ModifierID[]
    )!;
    const anchorController = useContext(AnchorControllerContext)!;
    const tooltipContext = useContext(TooltipContext)!;

    // Two columns of entries per section, or one when there isn't room for two.
    const ref = useRef<HTMLDivElement>(null);
    const [columnCount, setColumnCount] = useState(2);
    useEffect(() => {
        const element = ref.current;
        if (element === null) return;
        const update = () => setColumnCount(element.clientWidth >= 600 ? 2 : 1);
        update();
        const observer = new ResizeObserver(update);
        observer.observe(element);
        return () => observer.disconnect();
    }, []);

    const sections = useMemo((): OverviewSection[] => {
        const grouped = new Map<OverviewRoleSet, Role[]>();
        for (const role of getAllRoles()) {
            if (!enabledRoles.includes(role)) continue;
            const set = overviewRoleSet(role);
            grouped.set(set, [...(grouped.get(set) ?? []), role]);
        }
        const roleSections = OVERVIEW_ROLE_SETS
            .filter(set => (grouped.get(set)?.length ?? 0) > 0)
            .map(set => ({
                key: set,
                title: translate(set),
                entries: grouped.get(set)!.map(roleEntry)
            }));

        const modifiers = MODIFIERS.filter(modifier => enabledModifiers.includes(modifier));
        if (modifiers.length === 0) return roleSections;
        return [...roleSections, {
            key: "modifiers",
            title: translate("modifiers"),
            entries: modifiers.map(modifierEntry)
        }];
    }, [enabledRoles, enabledModifiers]);

    const expandableIds = sections.flatMap(section => section.entries
        .filter(entry => entry.details !== null)
        .map(entry => entry.id)
    );
    const [expanded, setExpanded] = useState<Set<WikiArticleLink>>(new Set());
    const allExpanded = expandableIds.length > 0 && expandableIds.every(id => expanded.has(id));

    const toggle = (id: WikiArticleLink) => setExpanded(expanded => {
        const next = new Set(expanded);
        if (next.has(id)) next.delete(id); else next.add(id);
        return next;
    });

    // Open wiki links as a wiki cover card in place of the overview.
    // Without this, links clicked in-game while the wiki tab is open would
    // change the article in that tab, hidden behind this cover card.
    const openWikiLink = (event: React.MouseEvent) => {
        const anchor = (event.target as HTMLElement).closest("a[data-wiki-page]");
        if (anchor === null) return;
        const page = anchor.getAttribute("data-wiki-page") as WikiArticleLink | null;
        if (!page) return;
        event.preventDefault();
        event.stopPropagation();
        tooltipContext.close();
        anchorController.setCoverCard(<WikiCoverCard initialWikiPage={page}/>);
    };

    return <div ref={ref} className="game-mode-overview" onClickCapture={openWikiLink}>
        <header>
            <h1>{translate("menu.gameMode.overview.title")}</h1>
            {expandableIds.length > 0 && <Button
                onClick={() => setExpanded(allExpanded ? new Set() : new Set(expandableIds))}
            >
                <Icon size="small">{allExpanded ? "unfold_less" : "unfold_more"}</Icon>
                {translate(allExpanded ? "menu.gameMode.overview.collapseAll" : "menu.gameMode.overview.expandAll")}
            </Button>}
        </header>
        {sections.length === 0 && <p>{translate("menu.gameMode.overview.noRoles")}</p>}
        {sections.map(section => <section key={section.key} className="game-mode-overview-section">
            <h2><StyledText>{section.title}</StyledText></h2>
            <Masonry columnsCount={columnCount} gutter="1rem 2rem">
                {section.entries.map(entry => <OverviewEntryElement
                    key={entry.id}
                    entry={entry}
                    expanded={expanded.has(entry.id)}
                    onToggle={() => toggle(entry.id)}
                />)}
            </Masonry>
        </section>)}
    </div>;
}

function OverviewEntryElement(props: Readonly<{
    entry: OverviewEntry,
    expanded: boolean,
    onToggle: () => void
}>): ReactElement {
    const { entry } = props;

    return <div className="game-mode-overview-entry">
        <div className="game-mode-overview-entry-name">
            <StyledText>{entry.name}</StyledText>
            {entry.details !== null && <Button
                className="flush game-mode-overview-entry-toggle"
                onClick={props.onToggle}
                aria-expanded={props.expanded}
                aria-label={translate(props.expanded ? "menu.gameMode.overview.showLess" : "menu.gameMode.overview.showMore")}
            >
                <Icon size="small">{props.expanded ? "expand_less" : "expand_more"}</Icon>
            </Button>}
        </div>
        <div className="game-mode-overview-entry-text">
            <WikiStyledText>{entry.reminder}</WikiStyledText>
            {props.expanded && entry.details !== null && <div className="game-mode-overview-entry-details">
                <WikiStyledText>{entry.details}</WikiStyledText>
            </div>}
        </div>
    </div>;
}
