/**
 * Shared transform for the "multiple setups" migrations.
 *
 * A game mode used to hold one role list, phase times, enabled roles and modifier settings.
 * Now it holds a list of weighted setups, each with those settings; the old settings become its only setup.
 */
export function dataToSetup(data: any): unknown {
    return {
        weight: 1,
        roleList: data?.roleList,
        phaseTimes: data?.phaseTimes,
        enabledRoles: data?.enabledRoles,
        modifierSettings: data?.modifierSettings,
    };
}
