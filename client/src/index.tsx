import React from 'react';
import { createRoot } from 'react-dom/client';
import './index.css';
import Anchor from './menu/Anchor';
import { GameManager, createGameManager } from './game/gameManager';
import LoadingScreen from './menu/LoadingScreen';
import route from './routing';
import { Auth0Provider } from '@auth0/auth0-react';
import { UnsafeString } from './game/gameState.d';
import { RoleList, RoleOutline, translateRoleOutline } from './game/roleListState.d';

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

const AUTH0_DOMAIN = import.meta.env.VITE_AUTH0_DOMAIN;
const AUTH0_CLIENT_ID = import.meta.env.VITE_AUTH0_CLIENT_ID;
if (!AUTH0_DOMAIN || !AUTH0_CLIENT_ID) {
    throw new Error("Missing env var VITE_AUTH0_DOMAIN or VITE_AUTH0_CLIENT_ID, make sure you defined them in .env");
}

ROOT.render(
    <Auth0Provider
        domain={AUTH0_DOMAIN}
        clientId={AUTH0_CLIENT_ID}
        authorizationParams={{
            redirect_uri: `${window.location.origin}/loginSuccess`
        }}
    >
        <Anchor onMount={anchorController => route(anchorController, window.location)}>
            <LoadingScreen type="default"/>
        </Anchor>
    </Auth0Provider>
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

export function replaceMentions(rawText: UnsafeString, playerNames: UnsafeString[], roleList: RoleList): UnsafeString {
    let text = rawText;
    playerNames.map((el, i) => [i, el] as [number, UnsafeString]).reverse().forEach(([i, player]) => {
        text = (text as string).replace(find(`@${i + 1}`), player as string);
    });
    playerNames.map((el, i) => [i, el] as [number, UnsafeString]).reverse().forEach(([i, player]) => {
        text = (text as string).replace(find(`@${player}`), player as string);
    });
    roleList.map((el, i) => [i, el] as [number, RoleOutline]).reverse().forEach(([i, outline]) => {
        text = (text as string).replace(find(`@o${i + 1}`), `${i + 1}: ${translateRoleOutline(outline, playerNames)}`);
    })
    return text;
}

export function modulus(n: number, m: number) {
    return ((n % m) + m) % m;
}
