import type { Streak } from "../../game/localStorage";

const DAY_IN_MS = 86_400_000;

export type StreakProgress = {
    length: number,
    advanced: boolean,
    lastPlayed: number,
    justDied: boolean
}

export function getStreakProgress(streak: Streak, now: number = Date.now()): StreakProgress {
    const thisWeekStart = getWeekStart(now);
    // Weeks containing a daylight saving change aren't 7 * 24 hours long, so step back into the previous week
    // and take its start rather than subtracting a fixed week.
    const previousWeekStart = getWeekStart(thisWeekStart - DAY_IN_MS);
    const lastPlayedWeekStart = streak.lastPlayed === null ? null : getWeekStart(streak.lastPlayed);

    let length = streak.length;
    let advanced = false;
    let justDied = false;

    if (lastPlayedWeekStart === null) {
        length = 1;
        advanced = true;
    } else if (lastPlayedWeekStart === thisWeekStart) {
        length = Math.max(1, streak.length);
    } else if (lastPlayedWeekStart === previousWeekStart) {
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
