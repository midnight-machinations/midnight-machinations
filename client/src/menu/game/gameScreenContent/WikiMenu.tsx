import { rolesEnabledInAnySetup, modifiersEnabledInAnySetup } from "../../../game/setups";
import React, { ReactElement } from "react";
import { ContentMenu, ContentTab } from "../GameScreen";
import "./wikiMenu.css"
import translate from "../../../game/lang";
import Wiki from "../../../components/Wiki";
import { useLobbyOrGameState } from "../../../components/useHooks";
import { getAllRoles } from "../../../game/roleListState.d";
import { MODIFIERS, ModifierID } from "../../../game/modifiers";

export default function WikiMenu(): ReactElement {
    const enabledRoles = useLobbyOrGameState(
        state => rolesEnabledInAnySetup(state.setups),
        ["setups"],
        getAllRoles()
    )!;
    const enabledModifiers = useLobbyOrGameState(
        state => modifiersEnabledInAnySetup(state.setups),
        ["setups"],
        MODIFIERS as any as ModifierID[]
    )!;

    return <div className="wiki-menu wiki-menu-colors">
        <ContentTab close={ContentMenu.WikiMenu}>{translate("menu.wiki.title")}</ContentTab>
        
        <div className="wiki-menu-search">
            <Wiki enabledRoles={enabledRoles} enabledModifiers={enabledModifiers}/>
        </div>
    </div>
}