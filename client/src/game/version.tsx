import { ANCHOR_CONTROLLER } from "../menu/Anchor";
import translate from "./lang";

/**
 * The version string of this build: the commit hash in production (see
 * vite.config.ts). The server sends its own version when we connect, and the
 * two must match.
 */
export const CLIENT_VERSION: string = import.meta.env.VITE_VERSION || "dev";

/**
 * The date this build was made, formatted for the user's locale, or null in
 * the dev server. For display only: it plays no part in the version check.
 */
export const UPDATE_DATE: string | null = import.meta.env.VITE_UPDATE_DATE
    ? new Date(import.meta.env.VITE_UPDATE_DATE).toLocaleDateString(undefined, { dateStyle: "long", timeZone: "UTC" })
    : null;

// Remembers which server version we last reloaded for, so a page that is still
// stale after reloading (cached, or the new client isn't deployed yet) shows an
// error card instead of reloading forever.
const RELOADED_FOR_KEY = "versionMismatchReloadedFor";

export function onServerVersion(serverVersion: string) {
    let reloadedFor: string | null = null;
    try { reloadedFor = sessionStorage.getItem(RELOADED_FOR_KEY); } catch {}

    if (serverVersion === CLIENT_VERSION) {
        if (reloadedFor !== null) {
            try { sessionStorage.removeItem(RELOADED_FOR_KEY); } catch {}
        }
        return;
    }

    console.warn(`Client version ${CLIENT_VERSION} does not match server version ${serverVersion}.`);

    if (reloadedFor !== serverVersion) {
        try { sessionStorage.setItem(RELOADED_FOR_KEY, serverVersion); } catch {}
        // Reconnect data is in localStorage, so the reloaded page rejoins the room.
        window.location.reload();
        return;
    }

    ANCHOR_CONTROLLER?.pushErrorCard({
        title: translate("notification.versionMismatch"),
        body: translate("notification.versionMismatch.body", CLIENT_VERSION.slice(0, 7), serverVersion.slice(0, 7))
    });
}
