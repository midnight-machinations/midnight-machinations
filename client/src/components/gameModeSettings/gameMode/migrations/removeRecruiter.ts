/**
 * Shared transform for the "remove recruiter" migrations.
 *
 * The Recruiter role was removed. Game mode data that still names it is
 * changed so it stays valid:
 * - Recruiter is dropped from the enabled roles.
 * - Outline options for Recruiter become the mafiaKilling role set, so the
 *   slot is still a syndicate killing slot.
 */

const REMOVED_ROLE = "recruiter";

function migrateOption(option: unknown): unknown {
    if (option === null || typeof option !== "object") return option;
    if (!("role" in option) || option.role !== REMOVED_ROLE) return option;

    const { role, ...rest } = option;
    return { ...rest, roleSet: "mafiaKilling" };
}

export function removeRecruiterFromRoleList(roleList: unknown): unknown {
    if (!Array.isArray(roleList)) return roleList;

    return roleList.map(outline => {
        if (!Array.isArray(outline)) return outline;
        // An outline that already had a mafiaKilling option would otherwise get it twice.
        const seen = new Set<string>();
        return outline.map(migrateOption).filter(option => {
            const key = JSON.stringify(option);
            if (seen.has(key)) return false;
            seen.add(key);
            return true;
        });
    });
}

export function removeRecruiterFromEnabledRoles(enabledRoles: unknown): unknown {
    if (!Array.isArray(enabledRoles)) return enabledRoles;

    return enabledRoles.filter(role => role !== REMOVED_ROLE);
}
