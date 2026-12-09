import VoiceControls from "../voice/VoiceControls";
import React, { ReactElement, useContext, useEffect, useState } from "react";
import "./settings.css";
import translate, { Language, languageName, LANGUAGES, switchLanguage } from "../game/lang";
import StyledText, { computeKeywordData } from "../components/StyledText";
import Icon from "../components/Icon";
import { HideDisabledByDefault, loadSettingsParsed, saveSettings } from "../game/localStorage";
import { AnchorControllerContext, ANCHOR_CONTROLLER } from "./Anchor";
import AudioController from "./AudioController";
import CheckBox from "../components/CheckBox";
import { DragAndDrop } from "../components/DragAndDrop";
import { MENU_THEMES, MENU_TRANSLATION_KEYS } from "./game/GameScreen";
import { Button } from "../components/Button";
import FlushInput from "../components/FlushInput";
import { Theme } from "..";

type SettingsTab = "profile" | "audio" | "layout" | "accessibility";

const SETTINGS_TABS: { tab: SettingsTab, icon: string, theme: Theme }[] = [
    { tab: "profile", icon: "person", theme: "player-list-menu-colors" },
    { tab: "audio", icon: "volume_up", theme: "chat-menu-colors" },
    { tab: "layout", icon: "dashboard", theme: "graveyard-menu-colors" },
    { tab: "accessibility", icon: "accessibility", theme: "wiki-menu-colors" },
];

const HIDE_DISABLED_LISTS: (keyof HideDisabledByDefault)[] = ["wiki", "gameModeEditor", "lobby", "gameModeMenu"];

export default function SettingsMenu(): ReactElement {
    const [tab, setTab] = useState<SettingsTab>("profile");

    const [volume, setVolume] = useState<number>(loadSettingsParsed().volume);
    const [fontSizeText, setFontSizeText] = useState<number>(loadSettingsParsed().fontSize);
    const [fontSizeState, setFontSize] = useState<number>(loadSettingsParsed().fontSize);
    const [defaultName, setDefaultName] = useState<string>((loadSettingsParsed().defaultName ?? "") as string);
    const [accessibilityFontEnabled, setAccessibilityFontEnabled] = useState(loadSettingsParsed().accessibilityFont);
    const [headerEnabled, setHeaderEnabled] = useState(loadSettingsParsed().headerEnabled ?? true);
    const [menuOrder, setMenuOrder] = useState(loadSettingsParsed().menuOrder);
    const [maxMenus, setMaxMenus] = useState(loadSettingsParsed().maxMenus);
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

    const panels: Record<SettingsTab, ReactElement> = {
        profile: <>
            <section>
                <h3>{translate("menu.settings.defaultName")}</h3>
                <div className="settings-default-name">
                    <FlushInput
                        value={defaultName}
                        placeholder={translate("menu.lobby.field.namePlaceholder")}
                        setValue={name => setDefaultName(name.substring(0, 50))}
                        onConfirm={name => saveSettings({defaultName: name === "" ? null : name})}
                    />
                </div>
            </section>
            <section className="role-specific-colors">
                <h3><StyledText className="keyword-evil">{translate("menu.settings.dangerZone")}</StyledText></h3>
                <p>{translate("menu.settings.eraseSaveData.description")}</p>
                <Button onClick={()=>{
                    if(!window.confirm(translate("confirmDelete"))) return;
                    localStorage.clear();
                    anchorController.clearCoverCard();
                }}><Icon>delete_forever</Icon> {translate('menu.settings.eraseSaveData')}</Button>
            </section>
        </>,
        audio: <>
            <section>
                <div className="settings-volume-container">
                    <Icon>volume_up</Icon>
                    <input className="settings-volume" type="range" min="0" max="1" step="0.01"
                        aria-label={translate("menu.settings.volume")}
                        value={volume}
                        onChange={(e) => {
                            const volume = parseFloat(e.target.value);
                            saveSettings({volume});
                            setVolume(volume);
                        }
                    }/>
                </div>
            </section>
            <VoiceControls/>
        </>,
        layout: <>
            <section>
                <div className="menu-order">
                    {translate("menu.settings.menuOrder")}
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
                <label>
                    {translate("menu.settings.maxMenus")}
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
                <label>
                    {translate("menu.settings.enableHeader")}
                    {" "}
                    <CheckBox checked={headerEnabled} onChange={(checked: boolean) => {
                        setHeaderEnabled(checked);
                        saveSettings({headerEnabled: checked});
                    }}></CheckBox>
                </label>
            </section>
            <section>
                <h3>{translate("menu.settings.hideDisabledByDefault")}</h3>
                {HIDE_DISABLED_LISTS.map(list => <label key={list}>
                    {translate(`menu.settings.hideDisabledByDefault.${list}`)}
                    <CheckBox checked={hideDisabledByDefault[list]} onChange={(checked: boolean) => {
                        const newHideDisabledByDefault = {...hideDisabledByDefault, [list]: checked};
                        setHideDisabledByDefault(newHideDisabledByDefault);
                        saveSettings({hideDisabledByDefault: newHideDisabledByDefault});
                    }}/>
                </label>)}
            </section>
        </>,
        accessibility: <>
            <section>
                <div className="settings-language-container">
                    <Icon>language</Icon>
                    <select
                        name="lang-select"
                        aria-label={translate("menu.settings.language")}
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
                </div>
                <label>
                    {translate("menu.settings.fontSize")}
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
                <label>
                    {translate("menu.settings.accessibilityFont")}
                    {" "}
                    <CheckBox checked={accessibilityFontEnabled} onChange={(checked: boolean) => {
                        setAccessibilityFontEnabled(checked);
                        saveSettings({accessibilityFont: checked});
                    }}></CheckBox>
                </label>
                <label>
                    {translate("menu.settings.scanlineIntensity")} ({scanlineIntensity}%)
                    <input type="range" min="0" max="100" step="1"
                        value={scanlineIntensity}
                        onChange={(e) => {
                            const scanlineIntensity = parseInt(e.target.value, 10);
                            saveSettings({scanlineIntensity});
                            setScanlineIntensity(scanlineIntensity);
                        }}
                    />
                </label>
            </section>
        </>,
    };

    return <div className="settings-menu-card user-settings-menu">
        <header>
            <h2><Icon size="tiny">settings</Icon> {translate("menu.settings.title")}</h2>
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
