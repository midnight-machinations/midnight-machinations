import { ReactElement, ReactNode, useEffect, useState } from "react";
import { Button } from "../Button";
import Icon from "../Icon";
import translate from "../../game/lang";
import { Setup, setupChance, setupLetter } from "../../game/setups";
import "./setupTabs.css";

function openTabsForExistingSetupsWithinMax(openTabs: number[], setupCount: number, maxOpen: number): number[] {
    let tabs = openTabs.filter(index => index < setupCount);
    if (tabs.length > maxOpen) tabs = tabs.slice(tabs.length - maxOpen);
    if (tabs.length === 0 && setupCount > 0) tabs = [0];
    return tabs;
}

function openTabClosingOldestPastMax(openTabs: number[], index: number, maxOpen: number): number[] {
    const tabs = [...openTabs, index];
    return tabs.length > Math.max(1, maxOpen) ? tabs.slice(tabs.length - maxOpen) : tabs;
}

export function useOpenSetupTabs(setupCount: number, maxOpen: number): [number[], (index: number) => void, (index: number) => void] {
    const [openTabs, setOpenTabs] = useState<number[]>([0]);

    useEffect(() => {
        setOpenTabs(openTabs => {
            const tabs = openTabsForExistingSetupsWithinMax(openTabs, setupCount, maxOpen);
            return tabs.length === openTabs.length && tabs.every((tab, i) => tab === openTabs[i]) ? openTabs : tabs;
        });
    }, [setupCount, maxOpen]);

    const toggleTabKeepingOneOpen = (index: number) => setOpenTabs(openTabs => {
        if (openTabs.includes(index)) {
            return openTabs.length > 1 ? openTabs.filter(tab => tab !== index) : openTabs;
        }
        return openTabClosingOldestPastMax(openTabs, index, maxOpen);
    });
    const openTab = (index: number) => setOpenTabs(openTabs =>
        openTabs.includes(index) ? openTabs : openTabClosingOldestPastMax(openTabs, index, maxOpen)
    );

    return [openTabs, toggleTabKeepingOneOpen, openTab];
}

export default function SetupTabs(props: Readonly<{
    setups: Setup[],
    maxOpen: number,
    renderSetup: (setup: Setup, index: number) => ReactNode,
    hideTabBarIfOnlyOneSetupAndNoAddButton?: boolean,
    disabled?: boolean,
    onAddSetup?: () => void,
    onRemoveSetup?: (index: number) => void,
    onSetWeight?: (index: number, weight: number) => void,
}>): ReactElement {
    const [openTabs, toggleTab, openTab] = useOpenSetupTabs(props.setups.length, props.maxOpen);
    const canEdit = props.disabled !== true;
    const showTabBar = !(props.hideTabBarIfOnlyOneSetupAndNoAddButton && props.setups.length <= 1 && !(canEdit && props.onAddSetup));

    const openTabsInSetupOrder = [...openTabs].sort((a, b) => a - b).filter(index => index < props.setups.length);

    return <div className="setup-tabs">
        {showTabBar && <div className="setup-tabs-bar">
            {props.setups.map((setup, index) => <Button
                key={index}
                className="setup-tab"
                highlighted={openTabs.includes(index)}
                onClick={() => toggleTab(index)}
                aria-pressed={openTabs.includes(index)}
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
                    openTab(props.setups.length);
                }}
                aria-label={translate("menu.gameMode.setup.add")}
            >
                <Icon>add</Icon>
            </Button>}
        </div>}
        <div className="setup-tabs-content">
            {openTabsInSetupOrder.map(index => <div key={index} className="setup-tab-panel">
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

const MAX_SETUP_WEIGHT = 1_000_000;

function WeightInput(props: Readonly<{ weight: number, onChange: (weight: number) => void }>): ReactElement {
    const [value, setValue] = useState(props.weight.toString());
    useEffect(() => setValue(props.weight.toString()), [props.weight]);

    const confirm = () => {
        const weight = Number.parseInt(value);
        if (Number.isNaN(weight) || weight < 0 || weight > MAX_SETUP_WEIGHT) {
            setValue(props.weight.toString());
        } else if (weight !== props.weight) {
            props.onChange(weight);
        }
    };

    return <input
        type="number" min={0} max={MAX_SETUP_WEIGHT} step={1}
        value={value}
        onChange={e => setValue(e.target.value)}
        onBlur={confirm}
        onKeyDown={e => { if (e.key === "Enter") confirm(); }}
    />
}
