import { ReactElement, ReactNode, useEffect, useState } from "react";
import { Button } from "../Button";
import Icon from "../Icon";
import translate from "../../game/lang";
import { Setup, openTabsAfterRemovingSetup, setupChance, setupLetter } from "../../game/setups";
import "./setupTabs.css";

function useOpenSetupTabs(setupCount: number, maxOpen: number): [number[], (index: number) => void, (index: number) => void, (index: number) => void] {
    const [chosenTabs, setChosenTabs] = useState<number[]>([0]);

    const max = Math.max(1, maxOpen);
    let openTabs = chosenTabs.filter(index => index < setupCount).slice(-max);
    if (openTabs.length === 0 && setupCount > 0) openTabs = [0];

    // Closes oldest tab
    const openTab = (index: number) => {
        if (!openTabs.includes(index)) setChosenTabs([...openTabs, index].slice(-max));
    };
    const toggleTab = (index: number) => {
        if (!openTabs.includes(index)) openTab(index);
        else if (openTabs.length > 1) setChosenTabs(openTabs.filter(tab => tab !== index));
    };

    const closeRemovedSetupTab = (index: number) => setChosenTabs(openTabsAfterRemovingSetup(openTabs, index));

    return [openTabs, toggleTab, openTab, closeRemovedSetupTab];
}

export default function SetupTabs(props: Readonly<{
    setups: Setup[],
    maxOpen: number,
    renderSetup: (setup: Setup, index: number) => ReactNode,
    hideTabsForSingleSetup?: boolean,
    disabled?: boolean,
    onAddSetup?: () => void,
    onRemoveSetup?: (index: number) => void,
    onSetWeight?: (index: number, weight: number) => void,
}>): ReactElement {
    const [openTabs, toggleTab, openTab, closeRemovedSetupTab] = useOpenSetupTabs(props.setups.length, props.maxOpen);
    const canEdit = props.disabled !== true;
    const showTabBar = !(props.hideTabsForSingleSetup && props.setups.length <= 1 && !(canEdit && props.onAddSetup));

    const openTabsInSetupOrder = [...openTabs].sort((a, b) => a - b);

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
                        onClick={() => {
                            props.onRemoveSetup!(index);
                            closeRemovedSetupTab(index);
                        }}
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

    return <input
        type="number" min={0} max={MAX_SETUP_WEIGHT} step={1}
        value={value}
        onChange={e => {
            setValue(e.target.value);
            const weight = Number(e.target.value);
            if (e.target.value !== "" && Number.isInteger(weight) && weight >= 0 && weight <= MAX_SETUP_WEIGHT && weight !== props.weight) {
                props.onChange(weight);
            }
        }}
        onBlur={() => setValue(props.weight.toString())}
    />
}
