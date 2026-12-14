/**
 * Migrations for ShareableGameMode data structure.
 * 
 * These migrations parallel the GameModeStorage migrations but for single game modes
 * that are shared between users.
 */

import { registerMigration } from "./registry";
import { Success } from "../parse";
import { defaultPhaseTimes } from "../../../../game/gameState";
import { removeNaughtyListFromRoleList } from "./removeNaughtyList";
import { removeOldCultRolesFromEnabledRoles, removeOldCultRolesFromRoleList } from "./removeOldCultRoles";
import { removeRecruiterFromEnabledRoles, removeRecruiterFromRoleList } from "./removeRecruiter";

registerMigration("ShareableGameMode", {
    id: "2025-09-28-add-adjournment",
    description: "Add adjournment phase time",
    matches: (json) => json.format === "v5",
    transform: (json) => {
        const phaseTimes = { ...json.phaseTimes };
        if (phaseTimes.adjournment === undefined) {
            phaseTimes.adjournment = defaultPhaseTimes().adjournment;
        }

        return Success({
            ...json,
            format: "v6",
            phaseTimes
        });
    }
});

registerMigration("ShareableGameMode", {
    id: "2025-10-23-change-to-migration-id-format",
    description: "Change to migration ID format",
    matches: (json) => json.format === "v6",
    transform: (json) => {
        return Success({
            ...json,
            format: "2025-10-23-change-to-migration-id-format",
        });
    }
});

registerMigration("ShareableGameMode", {
    id: "2026-06-19-remove-recess-phase-time",
    description: "Remove recess from phase time settings",
    matches: (json) => json.format === "2025-10-23-change-to-migration-id-format",
    transform: (json) => {
        const { recess, ...phaseTimes } = json.phaseTimes ?? {};

        return Success({
            ...json,
            format: "2026-06-19-remove-recess-phase-time",
            phaseTimes
        });
    }
});

registerMigration("ShareableGameMode", {
    id: "2026-12-03-remove-naughty-list",
    description: "Replace the removed naughtyList conclusion with fiends in role outline win conditions",
    matches: (json) => json.format === "2026-06-19-remove-recess-phase-time",
    transform: (json) => {
        return Success({
            ...json,
            format: "2026-12-03-remove-naughty-list",
            roleList: removeNaughtyListFromRoleList(json.roleList)
        });
    }
});

registerMigration("ShareableGameMode", {
    id: "2026-12-09-remove-old-cult-roles",
    description: "Remove the Disciple and Zealot roles and the cult insider group",
    matches: (json) => json.format === "2026-12-03-remove-naughty-list",
    transform: (json) => {
        return Success({
            ...json,
            format: "2026-12-09-remove-old-cult-roles",
            roleList: removeOldCultRolesFromRoleList(json.roleList),
            enabledRoles: removeOldCultRolesFromEnabledRoles(json.enabledRoles)
        });
    }
});

registerMigration("ShareableGameMode", {
    id: "2026-12-14-remove-recruiter",
    description: "Remove the Recruiter role",
    matches: (json) => json.format === "2026-12-09-remove-old-cult-roles",
    transform: (json) => {
        return Success({
            ...json,
            format: "2026-12-14-remove-recruiter",
            roleList: removeRecruiterFromRoleList(json.roleList),
            enabledRoles: removeRecruiterFromEnabledRoles(json.enabledRoles)
        });
    }
});
