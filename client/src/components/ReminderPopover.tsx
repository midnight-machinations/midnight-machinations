import React, { ReactElement, ReactNode, useCallback, useEffect, useRef, useState } from "react";
import AudioController from "../menu/AudioController";
import Popover from "./Popover";
import { keepPopoverOnScreen } from "./Select";
import "./reminderPopover.css";

/** How long a player can go without acting before they're reminded. */
export const REMINDER_DELAY_MS = 5000;

/**
 * Starts a reminder once `eligible` has stayed true for `REMINDER_DELAY_MS`, playing a chime when it starts.
 * The reminder stays on until `reset` changes. Any value in `restartOn` changing restarts the countdown.
 */
export function useReminder(eligible: boolean, reset: unknown, restartOn: unknown = null): boolean {
    const [reminding, setReminding] = useState(false);

    useEffect(() => {
        setReminding(false);
    }, [reset]);

    useEffect(() => {
        if (!eligible || reminding) return;
        const timeout = setTimeout(() => {
            setReminding(true);
            AudioController.playReminderChime();
        }, REMINDER_DELAY_MS);
        return () => clearTimeout(timeout);
    }, [eligible, reminding, reset, restartOn]);

    return reminding;
}

/**
 * Counts mouse movement, typing and touches. The count changes on each one, so it can be passed to
 * `useReminder`'s `restartOn` to remind only idle players.
 */
export function useActivityCounter(enabled: boolean): number {
    const [activity, setActivity] = useState(0);

    useEffect(() => {
        if (!enabled) return;
        let lastUpdate = 0;
        const onActivity = () => {
            // Mouse movement fires constantly; a fresh count every half second is plenty for a 5 second timer.
            const now = Date.now();
            if (now - lastUpdate < 500) return;
            lastUpdate = now;
            setActivity(activity => activity + 1);
        };
        const events = ["mousemove", "keydown", "pointerdown", "touchstart", "wheel"] as const;
        events.forEach(event => window.addEventListener(event, onActivity, { passive: true }));
        return () => events.forEach(event => window.removeEventListener(event, onActivity));
    }, [enabled]);

    return activity;
}

/**
 * A speech bubble shown beneath `anchorRef`'s element while `open`, kept on screen with `keepPopoverOnScreen`.
 * It doesn't take clicks, and unlike other popovers, clicking elsewhere, scrolling or resizing doesn't close it.
 */
export default function ReminderPopover(props: Readonly<{
    open: boolean,
    anchorRef: React.RefObject<HTMLElement>,
    children: ReactNode
}>): ReactElement {
    const popoverRef = useRef<HTMLDivElement | null>(null);

    const placeBeneathAnchor = useCallback((popover: HTMLDivElement, anchor?: HTMLElement) => {
        popoverRef.current = popover;
        popover.setAttribute("role", "status");

        const bounds = anchor?.getBoundingClientRect();
        if (anchor === undefined || bounds === undefined || (bounds.width === 0 && bounds.height === 0)) {
            popover.style.visibility = "hidden";
            return;
        }

        const oneRem = parseFloat(getComputedStyle(document.documentElement).fontSize);
        const anchorCenter = bounds.left + bounds.width / 2;
        popover.style.top = `${bounds.bottom + .5 * oneRem}px`;
        popover.style.left = `${anchorCenter - popover.offsetWidth / 2}px`;
        keepPopoverOnScreen(popover, anchor);

        // Keep the arrow pointing at the anchor when the bubble has been pushed sideways.
        const arrowLeft = Math.min(
            Math.max(anchorCenter - popover.getBoundingClientRect().left, oneRem),
            popover.offsetWidth - oneRem
        );
        popover.style.setProperty("--arrow-left", `${arrowLeft}px`);
        popover.style.visibility = "visible";
    }, []);

    // Popover places the bubble when it opens. Keep it under the anchor after that: the anchor can also move
    // without a scroll or resize, such as when the layout around it changes.
    useEffect(() => {
        if (!props.open) return;
        const update = () => {
            if (popoverRef.current !== null) {
                placeBeneathAnchor(popoverRef.current, props.anchorRef.current ?? undefined);
            }
        };
        const interval = setInterval(update, 250);
        window.addEventListener("resize", update);
        window.addEventListener("scroll", update, true);
        return () => {
            clearInterval(interval);
            window.removeEventListener("resize", update);
            window.removeEventListener("scroll", update, true);
        };
    }, [props.open, props.anchorRef, placeBeneathAnchor]);

    return <Popover
        open={props.open}
        setOpenOrClosed={() => {}}
        doNotCloseOnOutsideClick={true}
        anchorForPositionRef={props.anchorRef}
        onRender={placeBeneathAnchor}
        className="reminder-popover"
    >
        {props.children}
    </Popover>;
}
