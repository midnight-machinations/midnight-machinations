import React from 'react';
import { createRoot } from 'react-dom/client';
import './index.css';
import Anchor from './menu/Anchor';
import { GameManager, createGameManager } from './game/gameManager';
import LoadingScreen from './menu/LoadingScreen';
import route from './routing';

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

export function modulus(n: number, m: number) {
    return ((n % m) + m) % m;
}
