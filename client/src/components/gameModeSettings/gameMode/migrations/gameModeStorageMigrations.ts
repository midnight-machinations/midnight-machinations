/**
 * Migrations for GameModeStorage data structure.
 * 
 * Each migration transforms the data from one format to the next.
 * Migrations are applied sequentially in registration order.
 */

import { registerMigration } from "./registry";
import { Success, Failure } from "../parse";
import { defaultPhaseTimes } from "../../../../game/gameState";
import { removeNaughtyListFromRoleList } from "./removeNaughtyList";
import { removeOldCultRolesFromEnabledRoles, removeOldCultRolesFromRoleList } from "./removeOldCultRoles";
import { removeRecruiterFromEnabledRoles, removeRecruiterFromRoleList } from "./removeRecruiter";

registerMigration("GameModeStorage", {
    id: "2025-09-28-add-adjournment",
    description: "Add adjournment phase time",
    matches: (json) => json.format === "v5",
    transform: (json) => {
        if (!json.gameModes || !Array.isArray(json.gameModes)) {
            return Failure("gameModesMissing", json);
        }

        const gameModes = json.gameModes.map((gameMode: any) => {
            const newData: Record<number, any> = {};
            
            for (const [players, data] of Object.entries(gameMode.data) as [string, any][]) {
                const phaseTimes = { ...data.phaseTimes };
                if (phaseTimes.adjournment === undefined) {
                    phaseTimes.adjournment = defaultPhaseTimes().adjournment;
                }

                newData[players as any] = {
                    ...data,
                    phaseTimes
                };
            }

            return {
                name: gameMode.name,
                data: newData
            };
        });

        return Success({
            format: "v6",
            gameModes
        });
    }
});

registerMigration("GameModeStorage", {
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

registerMigration("GameModeStorage", {
    id: "2026-06-19-remove-recess-phase-time",
    description: "Remove recess from phase time settings",
    matches: (json) => json.format === "2025-10-23-change-to-migration-id-format",
    transform: (json) => {
        if (!json.gameModes || !Array.isArray(json.gameModes)) {
            return Failure("gameModesMissing", json);
        }

        const gameModes = json.gameModes.map((gameMode: any) => ({
            ...gameMode,
            data: Object.fromEntries(
                Object.entries(gameMode.data).map(([players, data]: [string, any]) => {
                    const { recess, ...phaseTimes } = data.phaseTimes ?? {};

                    return [
                        players,
                        {
                            ...data,
                            phaseTimes
                        }
                    ];
                })
            )
        }));

        return Success({
            ...json,
            format: "2026-06-19-remove-recess-phase-time",
            gameModes
        });
    }
});

registerMigration("GameModeStorage", {
    id: "2026-12-03-remove-naughty-list",
    description: "Replace the removed naughtyList conclusion with fiends in role outline win conditions",
    matches: (json) => json.format === "2026-06-19-remove-recess-phase-time",
    transform: (json) => {
        if (!json.gameModes || !Array.isArray(json.gameModes)) {
            return Failure("gameModesMissing", json);
        }

        const gameModes = json.gameModes.map((gameMode: any) => ({
            ...gameMode,
            data: Object.fromEntries(
                Object.entries(gameMode.data).map(([players, data]: [string, any]) => [
                    players,
                    {
                        ...data,
                        roleList: removeNaughtyListFromRoleList(data.roleList)
                    }
                ])
            )
        }));

        return Success({
            ...json,
            format: "2026-12-03-remove-naughty-list",
            gameModes
        });
    }
});

registerMigration("GameModeStorage", {
    id: "2026-12-09-remove-old-cult-roles",
    description: "Remove the Disciple and Zealot roles and the cult insider group",
    matches: (json) => json.format === "2026-12-03-remove-naughty-list",
    transform: (json) => {
        if (!json.gameModes || !Array.isArray(json.gameModes)) {
            return Failure("gameModesMissing", json);
        }

        const gameModes = json.gameModes.map((gameMode: any) => ({
            ...gameMode,
            data: Object.fromEntries(
                Object.entries(gameMode.data).map(([players, data]: [string, any]) => [
                    players,
                    {
                        ...data,
                        roleList: removeOldCultRolesFromRoleList(data.roleList),
                        enabledRoles: removeOldCultRolesFromEnabledRoles(data.enabledRoles)
                    }
                ])
            )
        }));

        return Success({
            ...json,
            format: "2026-12-09-remove-old-cult-roles",
            gameModes
        });
    }
});

registerMigration("GameModeStorage", {
    id: "2026-12-14-remove-recruiter",
    description: "Remove the Recruiter role",
    matches: (json) => json.format === "2026-12-09-remove-old-cult-roles",
    transform: (json) => {
        if (!json.gameModes || !Array.isArray(json.gameModes)) {
            return Failure("gameModesMissing", json);
        }

        const gameModes = json.gameModes.map((gameMode: any) => ({
            ...gameMode,
            data: Object.fromEntries(
                Object.entries(gameMode.data).map(([players, data]: [string, any]) => [
                    players,
                    {
                        ...data,
                        roleList: removeRecruiterFromRoleList(data.roleList),
                        enabledRoles: removeRecruiterFromEnabledRoles(data.enabledRoles)
                    }
                ])
            )
        }));

        return Success({
            ...json,
            format: "2026-12-14-remove-recruiter",
            gameModes
        });
    }
});
