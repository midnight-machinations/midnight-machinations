import { ReactElement, createContext, useMemo, useState } from "react";
import { loadSettingsParsed } from "../../game/localStorage";
import { OutlineListSelector } from "./OutlineSelector";
import { getAllRoles, RoleList, RoleOutline } from "../../game/roleListState.d";
import "./gameModesEditor.css";
import PhaseTimesSelector from "./PhaseTimeSelector";
import EnabledRoleSelector from "./EnabledRoleSelector";
import { Role } from "../../game/roleState.d";
import "./selectorSection.css";
import { defaultPhaseTimes } from "../../game/gameState";
import { GameModeSelector } from "./GameModeSelector";
import { Setup, ShareableGameMode } from "./gameMode";
import { ModifiersSelector } from "./ModifiersSelector";
import { ListMapData } from "../../ListMap";
import { ModifierID, ModifierState } from "../../game/modifiers";
import SetupTabs from "./SetupTabs";
import { defaultSetup, newSetupAfter, outlineCount, withRoleListLength } from "../../game/setups";

/** The settings of one setup, for the selectors that edit it. */
const GameModeContext = createContext({
    roleList: [] as RoleList,
    phaseTimes: defaultPhaseTimes(),
    enabledRoles: [] as Role[],
    modifierSettings: [] as ListMapData<ModifierID, ModifierState>
});
export {GameModeContext};

/** Every setup of the game mode being edited, for saving and sharing it. */
export const SetupsContext = createContext({
    setups: [] as Setup[]
});


export default function GameModesEditor(props: Readonly<{
    initialGameMode?: ShareableGameMode
}>): ReactElement {

    const [hideDisabledByDefault] = useState(() => loadSettingsParsed().hideDisabledByDefault.gameModeEditor);
    const [maxSetupsOpen] = useState(() => loadSettingsParsed().maxSetupsOpenEditor);
    const [setups, setSetups] = useState<Setup[]>(() => {
        if (props.initialGameMode && props.initialGameMode.setups.length > 0) {
            return props.initialGameMode.setups;
        }
        return [defaultSetup()];
    });

    const updateSetup = (index: number, update: (setup: Setup) => Setup) => {
        setSetups(setups => setups.map((setup, i) => i === index ? update(setup) : setup));
    };

    const setRoleList = (index: number, roleList: RoleList) => {
        setSetups(setups => withRoleListLength(
            setups.map((setup, i) => i === index ? { ...setup, roleList } : setup),
            roleList.length
        ));
    };

    // Every setup has the same number of outlines, so outlines are added and removed in all of them.
    const addOutline = () => {
        setSetups(setups => withRoleListLength(setups, outlineCount(setups) + 1));
    };
    const removeOutline = (index: number) => {
        setSetups(setups => setups.map(setup => {
            const roleList = [...setup.roleList];
            roleList.splice(index, 1);
            return { ...setup, roleList };
        }));
    };

    const setupsContextValue = useMemo(() => ({ setups }), [setups]);

    return <div className="game-modes-editor">
        <SetupsContext.Provider value={setupsContextValue}>
            <header>
                <GameModeSelector 
                    loadGameMode={gameMode => setSetups(gameMode.setups)}
                />
            </header>
            <SetupTabs
                setups={setups}
                maxOpen={maxSetupsOpen}
                onAddSetup={() => setSetups(setups => [...setups, newSetupAfter(setups)])}
                onRemoveSetup={index => setSetups(setups => setups.filter((_, i) => i !== index))}
                onSetWeight={(index, weight) => updateSetup(index, setup => ({ ...setup, weight }))}
                renderSetup={(setup, index) => <EditorSetup
                    setup={setup}
                    hideDisabledByDefault={hideDisabledByDefault}
                    updateSetup={update => updateSetup(index, update)}
                    setRoleList={roleList => setRoleList(index, roleList)}
                    addOutline={addOutline}
                    removeOutline={removeOutline}
                />}
            />
        </SetupsContext.Provider>
    </div>
}

function EditorSetup(props: Readonly<{
    setup: Setup,
    hideDisabledByDefault: boolean,
    updateSetup: (update: (setup: Setup) => Setup) => void,
    setRoleList: (roleList: RoleList) => void,
    addOutline: () => void,
    removeOutline: (index: number) => void,
}>): ReactElement {
    const { setup, updateSetup } = props;

    const onChangeRolePicker = (value: RoleOutline, index: number) => {
        updateSetup(setup => {
            const roleList = [...setup.roleList];
            roleList[index] = value;
            return { ...setup, roleList };
        });
    };

    const onEnableRoles = (roles: Role[]) => {
        updateSetup(setup => ({
            ...setup,
            enabledRoles: [...setup.enabledRoles, ...roles.filter(role => !setup.enabledRoles.includes(role))]
        }));
    };
    const onDisableRoles = (roles: Role[]) => {
        updateSetup(setup => ({ ...setup, enabledRoles: setup.enabledRoles.filter(role => !roles.includes(role)) }));
    };

    const contextValue = useMemo(() => ({
        roleList: setup.roleList,
        phaseTimes: setup.phaseTimes,
        enabledRoles: setup.enabledRoles,
        modifierSettings: setup.modifierSettings
    }), [setup]);

    return <GameModeContext.Provider value={contextValue}>
        <PhaseTimesSelector 
            onChange={phaseTimes => updateSetup(setup => ({ ...setup, phaseTimes }))}
        />
        <main>
            <div>
                <EnabledRoleSelector
                    onDisableRoles={onDisableRoles}
                    onEnableRoles={onEnableRoles}
                    onIncludeAll={() => updateSetup(setup => ({ ...setup, enabledRoles: getAllRoles() }))}
                    hideDisabledByDefault={props.hideDisabledByDefault}
                />
                <ModifiersSelector
                    disabled={false}
                    hideDisabledByDefault={props.hideDisabledByDefault}
                    setModifiers={modifierSettings => updateSetup(setup => ({ ...setup, modifierSettings }))}
                />
            </div>
            <div>
                <OutlineListSelector
                    onChangeRolePicker={onChangeRolePicker}
                    onAddNewOutline={props.addOutline}
                    onRemoveOutline={props.removeOutline}
                    setRoleList={props.setRoleList}
                />
            </div>
        </main>
    </GameModeContext.Provider>
}
