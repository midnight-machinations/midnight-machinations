import React, { ReactElement, useContext, useMemo, useState } from "react";
import translate, { translateChecked } from "../game/lang";
import { Role, roleJsonData } from "../game/roleState.d";
import { getAllRoles, RoleList, RoleSet } from "../game/roleListState.d";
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
import "./gameModeScript.css";

/// The order role sets appear in on the script.
/// Each role is listed under the most specific of these sets that it belongs to.
const SCRIPT_ROLE_SETS = [
    "townInvestigative", "townProtective", "townKilling", "townSupport", "town",
    "mafiaKilling", "mafiaSupport", "mafia",
    "neutral", "minions", "fiends", "cult"
] as const satisfies readonly RoleSet[];
type ScriptRoleSet = typeof SCRIPT_ROLE_SETS[number];

/// The broad role sets, which a role is only listed under if it has no more specific one.
const BROAD_ROLE_SETS: RoleSet[] = ["town", "townCommon", "mafia"];

function scriptRoleSet(role: Role): ScriptRoleSet {
    const roleData = roleJsonData()[role];
    const roleSets = roleData.roleSets as RoleSet[];
    const specific = roleSets.find(
        (set): set is ScriptRoleSet => !BROAD_ROLE_SETS.includes(set) && (SCRIPT_ROLE_SETS as readonly RoleSet[]).includes(set)
    );
    if (specific !== undefined) return specific;
    if ((SCRIPT_ROLE_SETS as readonly RoleSet[]).includes(roleData.mainRoleSet)) {
        return roleData.mainRoleSet as ScriptRoleSet;
    }
    return roleSets.find((set): set is ScriptRoleSet => (SCRIPT_ROLE_SETS as readonly RoleSet[]).includes(set)) ?? "neutral";
}

function wikiText(key: string): string | null {
    const text = translateChecked(key);
    if (text === null) return null;
    return replaceMentions(text, DUMMY_NAMES, DUMMY_ROLE_LIST as RoleList) as string;
}

/**
 * A Blood on the Clocktower-style script of the enabled roles, grouped by role set.
 * Opened as a cover card from the game mode menu.
 */
export default function GameModeScript(): ReactElement {
    const enabledRoles = useLobbyOrGameState(
        state => state.enabledRoles,
        ["enabledRoles"],
        getAllRoles()
    )!;
    const anchorController = useContext(AnchorControllerContext)!;
    const tooltipContext = useContext(TooltipContext)!;

    const sections = useMemo(() => {
        const grouped = new Map<ScriptRoleSet, Role[]>();
        for (const role of getAllRoles()) {
            if (!enabledRoles.includes(role)) continue;
            const set = scriptRoleSet(role);
            grouped.set(set, [...(grouped.get(set) ?? []), role]);
        }
        return SCRIPT_ROLE_SETS
            .filter(set => (grouped.get(set)?.length ?? 0) > 0)
            .map(set => ({ set, roles: grouped.get(set)! }));
    }, [enabledRoles]);

    const [expanded, setExpanded] = useState<Set<Role>>(new Set());
    const allExpanded = sections.every(section => section.roles.every(role => expanded.has(role)));

    const toggleRole = (role: Role) => setExpanded(expanded => {
        const next = new Set(expanded);
        if (next.has(role)) next.delete(role); else next.add(role);
        return next;
    });

    // Open wiki links as a wiki cover card in place of the script.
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

    return <div className="game-mode-script" onClickCapture={openWikiLink}>
        <header>
            <h1>{translate("menu.gameMode.script.title")}</h1>
            <Button
                onClick={() => setExpanded(allExpanded
                    ? new Set()
                    : new Set(sections.flatMap(section => section.roles))
                )}
            >
                <Icon size="small">{allExpanded ? "unfold_less" : "unfold_more"}</Icon>
                {translate(allExpanded ? "menu.gameMode.script.collapseAll" : "menu.gameMode.script.expandAll")}
            </Button>
        </header>
        {sections.length === 0 && <p>{translate("menu.gameMode.script.noRoles")}</p>}
        {sections.map(({ set, roles }) => <section key={set} className="game-mode-script-section">
            <h2><StyledText>{translate(set)}</StyledText></h2>
            {roles.map(role => <ScriptRole
                key={role}
                role={role}
                expanded={expanded.has(role)}
                onToggle={() => toggleRole(role)}
            />)}
        </section>)}
    </div>;
}

function ScriptRole(props: Readonly<{
    role: Role,
    expanded: boolean,
    onToggle: () => void
}>): ReactElement {
    const reminder = wikiText(`wiki.article.role.${props.role}.reminder`)
        ?? translate("wiki.article.role.noReminder");
    const guide = wikiText(`wiki.article.role.${props.role}.guide`);

    return <div className="game-mode-script-role">
        <div className="game-mode-script-role-name">
            <StyledText>{translate(`role.${props.role}.name`)}</StyledText>
        </div>
        <div className="game-mode-script-role-text">
            <WikiStyledText>{reminder}</WikiStyledText>
            {props.expanded && guide !== null && <div className="game-mode-script-role-guide">
                <WikiStyledText>{guide}</WikiStyledText>
            </div>}
        </div>
        {guide !== null && <Button
            className="flush game-mode-script-role-toggle"
            onClick={props.onToggle}
            aria-expanded={props.expanded}
            aria-label={translate(props.expanded ? "menu.gameMode.script.hideGuide" : "menu.gameMode.script.showGuide")}
        >
            <Icon size="small">{props.expanded ? "expand_less" : "expand_more"}</Icon>
        </Button>}
    </div>;
}
