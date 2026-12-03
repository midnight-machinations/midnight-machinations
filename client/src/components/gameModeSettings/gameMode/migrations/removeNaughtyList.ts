/**
 * Shared transform for the "remove naughty list" migrations.
 *
 * The naughty list conclusion was removed, and Krampus (the naughty list's
 * team) became a fiend. Outline options whose `winIfAny` contains
 * "naughtyList" get "fiends" in its place, so the outline keeps the same team.
 */

function migrateWinIfAny(winIfAny: unknown): unknown {
    if (!Array.isArray(winIfAny) || !winIfAny.includes("naughtyList")) {
        return winIfAny;
    }
    const replaced = winIfAny.map(c => c === "naughtyList" ? "fiends" : c);
    return replaced.filter((c, i) => replaced.indexOf(c) === i);
}

export function removeNaughtyListFromRoleList(roleList: unknown): unknown {
    if (!Array.isArray(roleList)) return roleList;

    return roleList.map(outline =>
        Array.isArray(outline)
            ? outline.map(option =>
                option !== null && typeof option === "object" && "winIfAny" in option
                    ? { ...option, winIfAny: migrateWinIfAny(option.winIfAny) }
                    : option
            )
            : outline
    );
}
