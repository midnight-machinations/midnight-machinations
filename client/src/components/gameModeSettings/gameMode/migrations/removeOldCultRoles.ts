/**
 * Shared transform for the "remove old cult roles" migrations.
 *
 * The cult rework removed the Disciple and Zealot roles and the cult insider
 * group. Game mode data that still names them is changed so it stays valid:
 * - Disciple and Zealot are dropped from the enabled roles.
 * - Outline options for Disciple or Zealot become the cult role set, so the
 *   slot is still a cult slot.
 * - "cult" is dropped from outline options' insider groups.
 */

const REMOVED_ROLES = ["disciple", "zealot"];

function migrateOption(option: unknown): unknown {
    if (option === null || typeof option !== "object") return option;

    let migrated: Record<string, unknown> = { ...option };

    if ("role" in migrated && REMOVED_ROLES.includes(migrated.role as string)) {
        const { role, ...rest } = migrated;
        migrated = { ...rest, roleSet: "cult" };
    }

    if (Array.isArray(migrated.insiderGroups)) {
        migrated.insiderGroups = migrated.insiderGroups.filter(group => group !== "cult");
    }

    return migrated;
}

export function removeOldCultRolesFromRoleList(roleList: unknown): unknown {
    if (!Array.isArray(roleList)) return roleList;

    return roleList.map(outline => {
        if (!Array.isArray(outline)) return outline;
        // An outline with both disciple and zealot would otherwise get two identical cult options.
        const seen = new Set<string>();
        return outline.map(migrateOption).filter(option => {
            const key = JSON.stringify(option);
            if (seen.has(key)) return false;
            seen.add(key);
            return true;
        });
    });
}

export function removeOldCultRolesFromEnabledRoles(enabledRoles: unknown): unknown {
    if (!Array.isArray(enabledRoles)) return enabledRoles;

    return enabledRoles.filter(role => !REMOVED_ROLES.includes(role));
}
