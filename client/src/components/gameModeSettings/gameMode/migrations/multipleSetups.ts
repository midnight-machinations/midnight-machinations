export function gameModeSettingsBeforeSetupsToOnlySetup(data: any): unknown {
    return {
        weight: 1,
        roleList: data?.roleList,
        phaseTimes: data?.phaseTimes,
        enabledRoles: data?.enabledRoles,
        modifierSettings: data?.modifierSettings,
    };
}
