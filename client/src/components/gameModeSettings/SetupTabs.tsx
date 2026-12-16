import { ReactElement, ReactNode, useEffect, useState } from "react";
import { Button } from "../Button";
import Icon from "../Icon";
import translate from "../../game/lang";
import { Setup, setupChance, setupLetter } from "../../game/setups";
import "./setupTabs.css";

/**
 * Which setup tabs are open. Opening a tab past `maxOpen` closes the tab that was opened longest ago.
 * At least one tab stays open.
 */
export function useOpenSetups(setupCount: number, maxOpen: number): [number[], (index: number) => void, (index: number) => void] {
    const [open, setOpen] = useState<number[]>([0]);

    // Drop tabs for setups that no longer exist, and keep at most maxOpen tabs.
    useEffect(() => {
        setOpen(open => {
            let valid = open.filter(index => index < setupCount);
            if (valid.length > maxOpen) valid = valid.slice(valid.length - maxOpen);
            if (valid.length === 0 && setupCount > 0) valid = [0];
            return valid.length === open.length && valid.every((v, i) => v === open[i]) ? open : valid;
        });
    }, [setupCount, maxOpen]);

    const toggle = (index: number) => setOpen(open => {
        if (open.includes(index)) {
            return open.length > 1 ? open.filter(i => i !== index) : open;
        }
        const next = [...open, index];
        return next.length > maxOpen ? next.slice(next.length - maxOpen) : next;
    });
    const openOnly = (index: number) => setOpen(open => {
        if (open.includes(index)) return open;
        const next = [...open, index];
        return next.length > Math.max(1, maxOpen) ? next.slice(next.length - maxOpen) : next;
    });

    return [open, toggle, openOnly];
}

/**
 * A tab for each of a game mode's setups, labeled A, B, C... More than one can be open at once,
 * shown side by side in setup order, up to `maxOpen`.
 */
export default function SetupTabs(props: Readonly<{
    setups: Setup[],
    maxOpen: number,
    /** Renders the contents of an open setup's tab. */
    renderSetup: (setup: Setup, index: number) => ReactNode,
    /** Hide the tab bar when there's only one setup and nothing to add. */
    hideSingleTab?: boolean,
    disabled?: boolean,
    onAddSetup?: () => void,
    onRemoveSetup?: (index: number) => void,
    onSetWeight?: (index: number, weight: number) => void,
}>): ReactElement {
    const [open, toggle, openOnly] = useOpenSetups(props.setups.length, props.maxOpen);
    const canEdit = props.disabled !== true;
    const showTabBar = !(props.hideSingleTab && props.setups.length <= 1 && !(canEdit && props.onAddSetup));

    const sortedOpen = [...open].sort((a, b) => a - b).filter(index => index < props.setups.length);

    return <div className="setup-tabs">
        {showTabBar && <div className="setup-tabs-bar">
            {props.setups.map((setup, index) => <Button
                key={index}
                className="setup-tab"
                highlighted={open.includes(index)}
                onClick={() => toggle(index)}
                aria-pressed={open.includes(index)}
            >
                {setupLetter(index)}
                {props.setups.length > 1 && <span className="setup-tab-chance">
                    {formatChance(setupChance(props.setups, index))}
                </span>}
            </Button>)}
            {canEdit && props.onAddSetup && <Button
                className="setup-tab setup-tab-add"
                onClick={() => {
                    props.onAddSetup!();
                    openOnly(props.setups.length);
                }}
                aria-label={translate("menu.gameMode.setup.add")}
            >
                <Icon>add</Icon>
            </Button>}
        </div>}
        <div className="setup-tabs-content">
            {sortedOpen.map(index => <div key={index} className="setup-tab-panel">
                {(props.setups.length > 1 || (canEdit && props.onSetWeight)) && <div className="setup-tab-panel-header">
                    <span className="setup-tab-panel-title">{translate("menu.gameMode.setup", setupLetter(index))}</span>
                    {props.setups.length > 1 && <span className="setup-tab-chance">
                        {formatChance(setupChance(props.setups, index))}
                    </span>}
                    {props.setups.length > 1 && <label className="setup-tab-weight">
                        {translate("menu.gameMode.setup.weight")}
                        {canEdit && props.onSetWeight
                            ? <WeightInput
                                weight={props.setups[index].weight}
                                onChange={weight => props.onSetWeight!(index, weight)}
                            />
                            : <span>{props.setups[index].weight}</span>}
                    </label>}
                    {canEdit && props.onRemoveSetup && props.setups.length > 1 && <Button
                        className="flush"
                        onClick={() => props.onRemoveSetup!(index)}
                        aria-label={translate("menu.gameMode.setup.remove")}
                    >
                        <Icon>delete</Icon>
                    </Button>}
                </div>}
                {props.renderSetup(props.setups[index], index)}
            </div>)}
        </div>
    </div>
}

function formatChance(chance: number): string {
    return `${Math.round(chance * 100)}%`;
}

/** The largest weight a setup can have. The server stores weights as 32-bit unsigned integers. */
const MAX_WEIGHT = 1_000_000;

function WeightInput(props: Readonly<{ weight: number, onChange: (weight: number) => void }>): ReactElement {
    const [value, setValue] = useState(props.weight.toString());
    useEffect(() => setValue(props.weight.toString()), [props.weight]);

    const confirm = () => {
        const weight = Number.parseInt(value);
        if (Number.isNaN(weight) || weight < 0 || weight > MAX_WEIGHT) {
            setValue(props.weight.toString());
        } else if (weight !== props.weight) {
            props.onChange(weight);
        }
    };

    return <input
        type="number" min={0} max={MAX_WEIGHT} step={1}
        value={value}
        onChange={e => setValue(e.target.value)}
        onBlur={confirm}
        onKeyDown={e => { if (e.key === "Enter") confirm(); }}
    />
}
