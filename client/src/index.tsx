import React from 'react';
import { createRoot } from 'react-dom/client';
import './index.css';
import Anchor from './menu/Anchor';
import { GameManager, createGameManager } from './game/gameManager';
import LoadingScreen from './menu/LoadingScreen';
import route from './routing';
import { UnsafeString } from './game/gameState.d';
import { RoleList, RoleOutline, translateRoleOutline } from './game/roleListState.d';
import { outlineLabel, setupLetter } from './game/setups';

export const DEV_ENV = import.meta.env.MODE !== 'production';

export type Theme = "chat-menu-colors" | "player-list-menu-colors" | "will-menu-colors" | "role-specific-colors" | "graveyard-menu-colors" | "wiki-menu-colors"

const THEME_CSS_ATTRIBUTES = [
    'background-color', 'fade-color', 'primary-color', 'secondary-color', 
    'text-color', 'primary-border-color', 'primary-border-shadow-color', 
    'background-border-color', 'background-border-shadow-color', 
    'hover-color', 'focus-outline-color'
];

export { THEME_CSS_ATTRIBUTES }

const ROOT = createRoot(document.querySelector("#root")!);
const GAME_MANAGER: GameManager = createGameManager();
const TIME_PERIOD = 1000;
export default GAME_MANAGER;

setInterval(() => {
    GAME_MANAGER.tick(TIME_PERIOD);
}, TIME_PERIOD);

new MutationObserver(mutations => {
    for (const mutation of mutations) {
        if (mutation.type === "childList") {
            const elem = mutation.target as Element;

            for (const glitch of elem.querySelectorAll('.glitch')) {
                if (!glitch.hasAttribute('data-text')) {
                    glitch.setAttribute('data-text', glitch.textContent ?? "")
                }
            }
        }
    }
}).observe(document.body, { subtree: true, childList: true });

ROOT.render(
    <Anchor onMount={anchorController => route(anchorController, window.location)}>
        <LoadingScreen type="default"/>
    </Anchor>
);

export function find(text: string): RegExp {
    // Detect if iOS <= 16.3
    // https://bugs.webkit.org/show_bug.cgi?id=174931
    // https://stackoverflow.com/a/11129615
    if(
        /(iPhone|iPod|iPad)/i.test(navigator.userAgent) && 
        /OS ([2-9]_\d)|(1[0-5]_\d)|(16_[0-3])(_\d)? like Mac OS X/i.test(navigator.userAgent)
    ) { 
        // This won't work if a keyword starts with a symbol.
        return RegExp(`\\b${regEscape(text)}(?!\\w)`, "gi");
    } else {
        return RegExp(`(?<![a-zA-Z])${regEscape(text)}(?![a-zA-Z])`, "gi");
    }
}

export function regEscape(text: string) {
    return text.replace(/[-[\]{}()*+?.,\\^$|#\s]/g, '\\$&')
}

/**
 * Replaces player mentions (`@3`, `@name`) and outline mentions.
 * 
 * Outlines are labeled by setup letter and number, like `B3`, unless there's only one setup,
 * when they're labeled by number. `@oB3` mentions outline 3 of setup B, and `@o3` mentions
 * outline 3 of every setup.
 * 
 * @param roleLists Every setup's role list, in setup order.
 */
export function replaceMentions(rawText: UnsafeString, playerNames: UnsafeString[], roleLists: RoleList[]): UnsafeString {
    let text = rawText;
    playerNames.map((el, i) => [i, el] as [number, UnsafeString]).reverse().forEach(([i, player]) => {
        text = (text as string).replace(find(`@${i + 1}`), player as string);
    });
    playerNames.map((el, i) => [i, el] as [number, UnsafeString]).reverse().forEach(([i, player]) => {
        text = (text as string).replace(find(`@${player}`), player as string);
    });

    const setupCount = roleLists.length;
    const outlineText = (setupIndex: number, outlineIndex: number) => {
        const outline: RoleOutline | undefined = roleLists[setupIndex]?.[outlineIndex];
        if (outline === undefined) return null;
        return `${outlineLabel(setupCount, setupIndex, outlineIndex)}: ${translateRoleOutline(outline, playerNames)}`;
    };
    const outlineCount = Math.max(0, ...roleLists.map(roleList => roleList.length));

    // Replace higher numbers first, so @o1 doesn't replace the start of @o12.
    for (let outlineIndex = outlineCount - 1; outlineIndex >= 0; outlineIndex--) {
        for (let setupIndex = 0; setupIndex < setupCount; setupIndex++) {
            const replacement = outlineText(setupIndex, outlineIndex);
            if (replacement === null) continue;
            text = (text as string).replace(find(`@o${setupLetter(setupIndex)}${outlineIndex + 1}`), replacement);
        }
        const allSetups = roleLists
            .map((_, setupIndex) => outlineText(setupIndex, outlineIndex))
            .filter(replacement => replacement !== null)
            .join(" ");
        if (allSetups !== "") {
            text = (text as string).replace(find(`@o${outlineIndex + 1}`), allSetups);
        }
    }
    return text;
}

export function modulus(n: number, m: number) {
    return ((n % m) + m) % m;
}
