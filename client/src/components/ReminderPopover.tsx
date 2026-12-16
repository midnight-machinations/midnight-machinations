import React, { ReactElement, ReactNode, useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { THEME_CSS_ATTRIBUTES } from "..";
import AudioController from "../menu/AudioController";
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

/** A speech bubble shown beneath `anchorRef`'s element while `open`. It doesn't take clicks. */
export default function ReminderPopover(props: Readonly<{
    open: boolean,
    anchorRef: React.RefObject<HTMLElement>,
    children: ReactNode
}>): ReactElement | null {
    const ref = useRef<HTMLDivElement>(null);
    const [position, setPosition] = useState<{ top: number, left: number } | null>(null);

    const updatePosition = useCallback(() => {
        const anchor = props.anchorRef.current;
        if (anchor === null) {
            setPosition(null);
            return;
        }
        const bounds = anchor.getBoundingClientRect();
        setPosition(position => {
            const top = bounds.bottom;
            const left = bounds.left + bounds.width / 2;
            return position?.top === top && position.left === left ? position : { top, left };
        });

        const popover = ref.current;
        if (popover !== null) {
            const style = getComputedStyle(anchor);
            THEME_CSS_ATTRIBUTES.forEach(prop => {
                popover.style.setProperty(`--${prop}`, style.getPropertyValue(`--${prop}`));
            });
        }
    }, [props.anchorRef]);

    useLayoutEffect(() => {
        if (!props.open) return;
        updatePosition();
        // The anchor can move without a scroll or resize, such as when the layout around it changes.
        const interval = setInterval(updatePosition, 250);
        window.addEventListener("resize", updatePosition);
        window.addEventListener("scroll", updatePosition, true);
        return () => {
            clearInterval(interval);
            window.removeEventListener("resize", updatePosition);
            window.removeEventListener("scroll", updatePosition, true);
        };
    }, [props.open, updatePosition]);

    if (!props.open) return null;

    return createPortal(
        <div
            ref={ref}
            className="reminder-popover"
            role="status"
            hidden={position === null}
            style={position === null ? undefined : { top: position.top, left: position.left }}
        >
            {props.children}
        </div>,
        document.body
    );
}
