import StyledText from "../components/StyledText";
import { encodeString } from "../components/ChatMessage";
import React, { useEffect, useState, useSyncExternalStore } from "react";
import translate from "../game/lang";
import { VOICE } from "./voiceManager";
import Icon from "../components/Icon";
import SpeakingIndicator from "./SpeakingIndicator";
import { VoiceSettings } from "./types";
import Select, { SelectOptionsSearch } from "../components/Select";
import CheckBox from "../components/CheckBox";
import { formatKeybind, isModifierKey, keybindFromEvent } from "./keybind";
import Slider from "../components/Slider";
import "./voice.css";

function useVoice() {
    useSyncExternalStore(VOICE.subscribe, VOICE.getRevision);
    return VOICE;
}

export function VoiceSettingsControls(props: Readonly<{ children?: React.ReactNode }>) {
    const voice = useVoice();
    const [devices, setDevices] = useState<MediaDeviceInfo[]>([]);
    const [captureKey, setCaptureKey] = useState(false);
    useEffect(() => {
        const refresh = () => {
            void navigator.mediaDevices?.enumerateDevices().then(values => setDevices(values.filter(value => value.kind === "audioinput"))).catch(() => {});
        };
        refresh();
        navigator.mediaDevices?.addEventListener("devicechange", refresh);
        return () => navigator.mediaDevices?.removeEventListener("devicechange", refresh);
    }, [voice.microphoneEnabled]);
    const modes: VoiceSettings["mode"][] = ["pushToTalk", "openMic", "toggleMute"];
    const modeOptions: SelectOptionsSearch<VoiceSettings["mode"]> = new Map(modes.map(mode => {
        const label = translate(`voice.${mode}`);
        return [mode, [<StyledText noLinks={true}>{label}</StyledText>, label]];
    }));
    const defaultDevice = translate("voice.defaultDevice");
    const deviceOptions: SelectOptionsSearch<string> = new Map([["", [<StyledText noLinks={true}>{defaultDevice}</StyledText>, defaultDevice]]]);
    devices.filter(device => device.deviceId !== "").forEach((device, index) => {
        const label = device.label || translate("voice.deviceNumber", index + 1);
        deviceOptions.set(device.deviceId, [<StyledText noLinks={true}>{encodeString(label)}</StyledText>, label]);
    });
    if (voice.settings.deviceId && !deviceOptions.has(voice.settings.deviceId)) {
        const label = translate("voice.savedMicrophone");
        deviceOptions.set(voice.settings.deviceId, [<StyledText noLinks={true}>{encodeString(label)}</StyledText>, label]);
    }
    return <fieldset className="voice-settings">
        <legend><StyledText noLinks={true}>{translate("voice.settings")}</StyledText></legend>
        {props.children}
        <label><StyledText noLinks={true}>{translate("voice.inputMode")}</StyledText>
            <Select className="voice-mode-select" value={voice.settings.mode} optionsSearch={modeOptions}
                onChange={mode => voice.setSettings({ mode })}/>
        </label>
        {voice.settings.mode !== "openMic" && <label><StyledText noLinks={true}>{translate(voice.settings.mode === "toggleMute" ? "voice.toggleMuteKey" : "voice.key")}</StyledText>
            <button type="button" onClick={() => setCaptureKey(true)} onBlur={() => setCaptureKey(false)}
                onKeyDown={event => {
                    if (!captureKey) return;
                    event.preventDefault(); event.stopPropagation();
                    if (isModifierKey(event.code) || event.repeat || event.nativeEvent.isComposing) return;
                    if (event.code !== "Escape") voice.setSettings({ key: keybindFromEvent(event) });
                    setCaptureKey(false);
                }}
                onKeyUp={event => {
                    if (!captureKey || !isModifierKey(event.code)) return;
                    event.preventDefault(); event.stopPropagation();
                    voice.setSettings({ key: keybindFromEvent(event) });
                    setCaptureKey(false);
                }}>
                <StyledText noLinks={true}>{captureKey ? translate("voice.pressKey") : encodeString(formatKeybind(voice.settings.key))}</StyledText>
            </button>
        </label>}
        <label><StyledText noLinks={true}>{translate("voice.microphone")}</StyledText>
            <Select className="voice-device-select" value={voice.settings.deviceId} optionsSearch={deviceOptions}
                onChange={deviceId => voice.setSettings({ deviceId })}/>
        </label>
        <div className="voice-setting-row">
            <span><StyledText noLinks={true}>{translate("voice.noiseSuppression")}</StyledText></span>
            <CheckBox checked={voice.settings.noiseSuppression} ariaLabel={translate("voice.noiseSuppression")}
                onChange={noiseSuppression => voice.setSettings({ noiseSuppression })}/>
        </div>
        <label htmlFor="voice-input-threshold"><StyledText noLinks={true}>{translate("voice.inputThreshold")}</StyledText>
            <output htmlFor="voice-input-threshold"><StyledText noLinks={true}>{voice.settings.thresholdDb <= -80
                ? translate("voice.thresholdOff") : `${voice.settings.thresholdDb} dB`}</StyledText></output>
        </label>
        <Slider id="voice-input-threshold" className="voice-threshold" min={-80} max={0} step={1}
            value={voice.settings.thresholdDb}
            style={{
                "--voice-level": `${Math.max(0, Math.min(100, (voice.microphoneLevelDb + 80) / 80 * 100))}%`,
                "--voice-threshold": `${(voice.settings.thresholdDb + 80) / 80 * 100}%`,
            } as React.CSSProperties}
            aria-valuetext={voice.settings.thresholdDb <= -80 ? translate("voice.thresholdOff") : `${voice.settings.thresholdDb} dB`}
            onChange={thresholdDb => voice.setSettings({ thresholdDb })}/>
        <label htmlFor="voice-master-volume"><StyledText noLinks={true}>{translate("voice.masterVolume")}</StyledText>
            <output htmlFor="voice-master-volume"><StyledText noLinks={true}>{`${Math.round(voice.settings.volume * 100)}%`}</StyledText></output>
        </label>
        <Slider id="voice-master-volume" min={0} max={2} step={0.01} value={voice.settings.volume}
            aria-valuetext={`${Math.round(voice.settings.volume * 100)}%`}
            onChange={volume => voice.setSettings({ volume })}/>
    </fieldset>;
}

/** Voice settings, connection status, and, while in a room with voice, its channels. */
export default function VoiceControls() {
    const voice = useVoice();
    const session = voice.session;
    const groups = [...new Set([...(session?.sendGroups ?? []), ...(session?.receiveGroups ?? [])])];
    return <>
        <VoiceSettingsControls>
            <div className="voice-setting-row">
                <span><StyledText noLinks={true}>{translate("voice.status")}</StyledText></span>
                <div className="voice-buttons">
                    {session && <SpeakingIndicator roomClientId={session.selfId}/>}
                    <span><StyledText noLinks={true}>{translate(`voice.status.${voice.status}`)}</StyledText></span>
                    {session && (voice.status === "disconnected" || voice.status === "error"
                        ? <button type="button" onClick={() => void voice.join()}><StyledText noLinks={true}>{translate("voice.join")}</StyledText></button>
                        : <button type="button" onClick={() => voice.leave()}><StyledText noLinks={true}>{translate("voice.leave")}</StyledText></button>)}
                </div>
            </div>
            {!voice.roomEnabled && <p className="voice-note"><StyledText noLinks={true}>{translate("voice.disabledByHost")}</StyledText></p>}
            {voice.roomEnabled && !session && <p className="voice-note"><StyledText noLinks={true}>{translate("voice.unavailable")}</StyledText></p>}
            {session && voice.error && <p className="voice-note" role="alert"><StyledText noLinks={true}>{translate(voice.error)}</StyledText></p>}
            {session && voice.error === "voice.error.playback" && <button type="button" onClick={() => void voice.resumePlayback()}>
                <StyledText noLinks={true}>{translate("voice.resumePlayback")}</StyledText>
            </button>}
        </VoiceSettingsControls>
        {session && <fieldset className="voice-channels">
            <legend><StyledText noLinks={true}>{translate("voice.channels")}</StyledText></legend>
            {session.forcedSilenced && <p className="voice-note"><StyledText noLinks={true}>{translate("voice.forcedSilenced")}</StyledText></p>}
            {voice.settings.mode === "pushToTalk" && voice.microphoneEnabled && <button type="button"
                className="voice-talk" disabled={voice.status !== "connected" || voice.selfMuted || session.forcedSilenced || session.sendGroups.length === 0}
                onPointerDown={event => { event.currentTarget.setPointerCapture(event.pointerId); voice.holdToTalk(true); }}
                onPointerUp={() => voice.holdToTalk(false)} onPointerCancel={() => voice.holdToTalk(false)}
                onLostPointerCapture={() => voice.holdToTalk(false)} onBlur={() => voice.holdToTalk(false)}>
                <StyledText noLinks={true}>{translate("voice.holdToTalk")}</StyledText>
            </button>}
            <h4><StyledText noLinks={true}>{translate("voice.groups")}</StyledText></h4>
            {groups.length === 0 && <p className="voice-note"><StyledText noLinks={true}>{translate("voice.noGroups")}</StyledText></p>}
            {groups.map(group => {
                const name = group === "lobby" ? translate("voice.lobby") : translate(`chatGroup.${group}.name`);
                const preference = voice.group(group);
                const deafenLabel = `${translate(preference.deafened ? "voice.undeafen" : "voice.deafen")} ${name}`;
                return <div className="voice-group" key={group}>
                    <span title={session.sendGroups.includes(group) ? name : `${name}: ${translate("voice.listenOnly")}`}><StyledText noLinks={true}>{name}</StyledText></span>
                    <button type="button" className="voice-icon-button" aria-pressed={preference.deafened}
                        aria-label={deafenLabel} title={deafenLabel}
                        onClick={() => voice.setGroup(group, { deafened: !preference.deafened })}>
                        <Icon size="small">{preference.deafened ? "headset_off" : "headset"}</Icon>
                    </button>
                </div>;
            })}
            {voice.status === "connected" && <details>
                <summary><StyledText noLinks={true}>{translate("voice.playerVolumes")}</StyledText></summary>
                {session.peers.filter(peer => peer.id !== session.selfId).map(peer => <div className="voice-person" key={peer.id}>
                    <span title={peer.name}><StyledText noLinks={true}>{encodeString(peer.name)}</StyledText></span>
                    <SpeakingIndicator roomClientId={peer.id}/>
                    <Slider min={0} max={1} step={0.05} value={voice.person(peer.id).volume}
                        aria-label={translate("voice.playerVolume", peer.name)}
                        onChange={volume => voice.setPerson(peer.id, { volume })}/>
                </div>)}
            </details>}
        </fieldset>}
    </>;
}
