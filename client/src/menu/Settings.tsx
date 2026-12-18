import VoiceControls from "../voice/VoiceControls";
import React, { ReactElement, useContext, useEffect, useState } from "react";
import "./settings.css";
import translate, { Language, languageName, LANGUAGES, switchLanguage } from "../game/lang";
import StyledText, { computeKeywordData } from "../components/StyledText";
import Icon from "../components/Icon";
import { getDefaultSettings, HideDisabledByDefault, loadSettingsParsed, saveSettings } from "../game/localStorage";
import { AnchorControllerContext, ANCHOR_CONTROLLER } from "./Anchor";
import AudioController from "./AudioController";
import CheckBox from "../components/CheckBox";
import { DragAndDrop } from "../components/DragAndDrop";
import { MENU_THEMES, MENU_TRANSLATION_KEYS } from "./game/GameScreen";
import { Button } from "../components/Button";
import FlushInput from "../components/FlushInput";
import Slider from "../components/Slider";
import { Theme } from "..";

type SettingsTab = "profile" | "audio" | "layout" | "accessibility";

const SETTINGS_TABS: { tab: SettingsTab, icon: string, theme: Theme }[] = [
    { tab: "audio", icon: "volume_up", theme: "chat-menu-colors" },
    { tab: "profile", icon: "person", theme: "player-list-menu-colors" },
    { tab: "layout", icon: "dashboard", theme: "graveyard-menu-colors" },
    { tab: "accessibility", icon: "accessibility", theme: "wiki-menu-colors" },
];

const HIDE_DISABLED_LISTS: (keyof HideDisabledByDefault)[] = ["wiki", "gameModeEditor", "lobby", "gameModeMenu"];

export default function SettingsMenu(): ReactElement {
    const [tab, setTab] = useState<SettingsTab>("audio");

    const [volume, setVolume] = useState<number>(loadSettingsParsed().volume);
    const [fontSizeText, setFontSizeText] = useState<number>(loadSettingsParsed().fontSize);
    const [fontSizeState, setFontSize] = useState<number>(loadSettingsParsed().fontSize);
    const [defaultName, setDefaultName] = useState<string>((loadSettingsParsed().defaultName ?? "") as string);
    const [accessibilityFontEnabled, setAccessibilityFontEnabled] = useState(loadSettingsParsed().accessibilityFont);
    const [headerEnabled, setHeaderEnabled] = useState(loadSettingsParsed().headerEnabled ?? true);
    const [menuOrder, setMenuOrder] = useState(loadSettingsParsed().menuOrder);
    const [maxMenus, setMaxMenus] = useState(loadSettingsParsed().maxMenus);
    const [maxSetupsOpen, setMaxSetupsOpen] = useState(loadSettingsParsed().maxSetupsOpenInGame);
    const [maxSetupsOpenEditor, setMaxSetupsOpenEditor] = useState(loadSettingsParsed().maxSetupsOpenEditor);
    const [maxSetupsOpenLobby, setMaxSetupsOpenLobby] = useState(loadSettingsParsed().maxSetupsOpenLobby);
    const [scanlineIntensity, setScanlineIntensity] = useState(loadSettingsParsed().scanlineIntensity);
    const [hideDisabledByDefault, setHideDisabledByDefault] = useState(loadSettingsParsed().hideDisabledByDefault);
    const anchorController = useContext(AnchorControllerContext)!;

    useEffect(() => {
        AudioController.setVolume(volume);
        ANCHOR_CONTROLLER?.setFontSize(fontSizeState);
        ANCHOR_CONTROLLER?.setAccessibilityFontEnabled(accessibilityFontEnabled);
    }, [volume, fontSizeState, accessibilityFontEnabled]);

    useEffect(() => {
        document.documentElement.style.setProperty('--scanline-opacity', `${scanlineIntensity / 100 * 0.2}`);
    }, [scanlineIntensity]);

    const saveDefaultName = (name: string) => saveSettings({defaultName: name === "" ? null : name});

    const panels: Record<SettingsTab, ReactElement> = {
        audio: <>
            <fieldset>
                <legend>{translate("menu.settings.soundEffects")}</legend>
                <div className="settings-row">
                    <label htmlFor="settings-volume">{translate("menu.settings.volume")}</label>
                    <div className="settings-row-controls">
                        <output htmlFor="settings-volume">{Math.round(volume * 100)}%</output>
                        <Button
                            className="flush"
                            aria-label={translate(volume === 0 ? "voice.unmute" : "voice.mute")}
                            title={translate(volume === 0 ? "voice.unmute" : "voice.mute")}
                            onClick={() => {
                                const newVolume = volume === 0 ? getDefaultSettings().volume : 0;
                                saveSettings({volume: newVolume});
                                setVolume(newVolume);
                            }}
                        >
                            <Icon>{volume === 0 ? "volume_off" : "volume_up"}</Icon>
                        </Button>
                    </div>
                </div>
                <Slider id="settings-volume" min={0} max={1} step={0.01}
                    value={volume}
                    aria-valuetext={`${Math.round(volume * 100)}%`}
                    onChange={volume => {
                        saveSettings({volume});
                        setVolume(volume);
                    }}
                />
            </fieldset>
            <VoiceControls/>
        </>,
        profile: <>
            {/* Escape closes the menu, which unmounts the input without blurring it, so save then too. */}
            <div className="settings-row" onKeyDown={event => { if (event.key === "Escape") saveDefaultName(defaultName); }}>
                <span>{translate("menu.settings.defaultName")}</span>
                <FlushInput
                    value={defaultName}
                    placeholder={translate("menu.lobby.field.namePlaceholder")}
                    setValue={name => setDefaultName(name.substring(0, 50))}
                    onConfirm={saveDefaultName}
                />
            </div>
            <fieldset className="role-specific-colors">
                <legend><StyledText className="keyword-evil">{translate("menu.settings.dangerZone")}</StyledText></legend>
                <div className="settings-row">
                    <span>{translate("menu.settings.eraseSaveData")}</span>
                    <Button onClick={()=>{
                        if(!window.confirm(translate("confirmDelete"))) return;
                        localStorage.clear();
                        anchorController.clearCoverCard();
                    }}><Icon>delete_forever</Icon> {translate("menu.settings.eraseSaveData.button")}</Button>
                </div>
                <p className="settings-explainer">{translate("menu.settings.eraseSaveData.description")}</p>
            </fieldset>
        </>,
        layout: <>
            <div className="settings-row">
                <span>{translate("menu.settings.menuOrder")}</span>
                <div className="menu-list">
                    <DragAndDrop
                        items={menuOrder}
                        render={(menu, i) =>
                            <Button
                                className={"placard " + (MENU_THEMES[menu[0]]??"")}
                                highlighted={menu[1] === true}
                                onClick={() => {
                                    menuOrder[i][1] = !menuOrder[i][1];
                                    let newItems = [...menuOrder];
                                    saveSettings({menuOrder: [...newItems]})
                                    setMenuOrder([...newItems])
                                }}
                            >
                                {translate(MENU_TRANSLATION_KEYS[menu[0]] + ".icon")}
                            </Button>
                        }
                        onDragEnd={newItems => {
                            saveSettings({menuOrder: [...newItems]})
                            setMenuOrder([...newItems])
                        }}
                    />
                </div>
            </div>
            <label className="settings-row">
                <span>{translate("menu.settings.maxMenus")}</span>
                <input type="number" min="1" max="6" step="1"
                    value={maxMenus}
                    onChange={(e)=>{
                        if(e.target.value === "") return;
                        const maxMenus = parseFloat(e.target.value);
                        setMaxMenus(maxMenus);
                    }}
                    onBlur={()=>{
                        if(Math.floor(maxMenus) !== maxMenus || maxMenus < 1 || maxMenus > 6) {
                            setMaxMenus(6);
                            saveSettings({maxMenus: 6});
                        }else{
                            saveSettings({maxMenus});
                        }
                    }}
                />
            </label>
            <MaxSetupsOpenSetting
                label={translate("menu.settings.maxSetupsOpen")}
                value={maxSetupsOpen}
                setValue={setMaxSetupsOpen}
                save={maxSetupsOpen => saveSettings({maxSetupsOpenInGame: maxSetupsOpen})}
            />
            <MaxSetupsOpenSetting
                label={translate("menu.settings.maxSetupsOpenEditor")}
                value={maxSetupsOpenEditor}
                setValue={setMaxSetupsOpenEditor}
                save={maxSetupsOpenEditor => saveSettings({maxSetupsOpenEditor})}
            />
            <MaxSetupsOpenSetting
                label={translate("menu.settings.maxSetupsOpenLobby")}
                value={maxSetupsOpenLobby}
                setValue={setMaxSetupsOpenLobby}
                save={maxSetupsOpenLobby => saveSettings({maxSetupsOpenLobby})}
            />
            <label className="settings-row">
                <span>{translate("menu.settings.enableHeader")}</span>
                <CheckBox checked={headerEnabled} onChange={(checked: boolean) => {
                    setHeaderEnabled(checked);
                    saveSettings({headerEnabled: checked});
                }}></CheckBox>
            </label>
            <fieldset>
                <legend>{translate("menu.settings.hideDisabledByDefault")}</legend>
                {HIDE_DISABLED_LISTS.map(list => <label className="settings-row" key={list}>
                    <span>{translate(`menu.settings.hideDisabledByDefault.${list}`)}</span>
                    <CheckBox checked={hideDisabledByDefault[list]} onChange={(checked: boolean) => {
                        const newHideDisabledByDefault = {...hideDisabledByDefault, [list]: checked};
                        setHideDisabledByDefault(newHideDisabledByDefault);
                        saveSettings({hideDisabledByDefault: newHideDisabledByDefault});
                    }}/>
                </label>)}
            </fieldset>
        </>,
        accessibility: <>
            <label className="settings-row">
                <span>{translate("menu.settings.language")}</span>
                <select
                    name="lang-select"
                    defaultValue={loadSettingsParsed().language}
                    onChange={e => {
                        const language = e.target.options[e.target.selectedIndex].value as Language;
                        switchLanguage(language);
                        saveSettings({language});
                        computeKeywordData()
                        anchorController.reload();
                    }}
                >
                    {LANGUAGES.map(lang => <option key={lang} value={lang}>{languageName(lang)}</option>)}
                </select>
            </label>
            <label className="settings-row">
                <span>{translate("menu.settings.fontSize")}</span>
                <input type="number" min="0.5" max="2" step="0.1"
                    value={fontSizeText}
                    onChange={(e)=>{
                        if(e.target.value === "") return;
                        const fontSize = parseFloat(e.target.value);
                        setFontSizeText(fontSize);
                    }}
                    onBlur={()=>{
                        if(fontSizeText < 0.5 || fontSizeText > 2) {
                            setFontSize(1);
                            setFontSizeText(1);
                            saveSettings({fontSize: 1});
                        }else{
                            setFontSize(fontSizeText);
                            saveSettings({fontSize: fontSizeText});
                        }
                    }}
                />
            </label>
            <label className="settings-row">
                <span>{translate("menu.settings.accessibilityFont")}</span>
                <CheckBox checked={accessibilityFontEnabled} onChange={(checked: boolean) => {
                    setAccessibilityFontEnabled(checked);
                    saveSettings({accessibilityFont: checked});
                }}></CheckBox>
            </label>
            <div className="settings-row">
                <label htmlFor="settings-scanline-intensity">{translate("menu.settings.scanlineIntensity")}</label>
                <output htmlFor="settings-scanline-intensity">{scanlineIntensity}%</output>
            </div>
            <Slider id="settings-scanline-intensity" min={0} max={100} step={1}
                value={scanlineIntensity}
                aria-valuetext={`${scanlineIntensity}%`}
                onChange={scanlineIntensity => {
                    saveSettings({scanlineIntensity});
                    setScanlineIntensity(scanlineIntensity);
                }}
            />
        </>,
    };

    return <div className="settings-menu-card user-settings-menu">
        <header>
            <div className="settings-tabs" role="tablist">
                {SETTINGS_TABS.map(({ tab: thisTab, icon, theme }) => <Button
                    key={thisTab}
                    id={`settings-tab-${thisTab}`}
                    role="tab"
                    aria-selected={tab === thisTab}
                    aria-controls={`settings-panel-${thisTab}`}
                    className={`settings-tab ${theme}` + (tab === thisTab ? " depressed" : "")}
                    onClick={() => setTab(thisTab)}
                >
                    <Icon size="small">{icon}</Icon> {translate(`menu.settings.tab.${thisTab}`)}
                </Button>)}
            </div>
        </header>

        {/* Every panel is rendered in the same grid cell, so the menu is sized to the largest one and doesn't resize when switching tabs. */}
        <main className="settings-menu">
            {SETTINGS_TABS.map(({ tab: thisTab, theme }) => <div
                key={thisTab}
                id={`settings-panel-${thisTab}`}
                role="tabpanel"
                aria-labelledby={`settings-tab-${thisTab}`}
                className={`settings-tab-panel ${theme}` + (tab === thisTab ? "" : " inactive")}
            >
                {panels[thisTab]}
            </div>)}
        </main>
    </div>
}


const HIGHEST_MAX_SETUPS_OPEN = 6;

function MaxSetupsOpenSetting(props: Readonly<{
    label: string,
    value: number,
    setValue: (value: number) => void,
    save: (value: number) => void,
}>): ReactElement {
    return <label className="settings-row">
        <span>{props.label}</span>
        <input type="number" min="1" max={HIGHEST_MAX_SETUPS_OPEN} step="1"
            value={props.value}
            onChange={(e)=>{
                if(e.target.value === "") return;
                props.setValue(parseFloat(e.target.value));
            }}
            onBlur={()=>{
                if(Math.floor(props.value) !== props.value || props.value < 1 || props.value > HIGHEST_MAX_SETUPS_OPEN) {
                    props.setValue(1);
                    props.save(1);
                }else{
                    props.save(props.value);
                }
            }}
        />
    </label>
}
