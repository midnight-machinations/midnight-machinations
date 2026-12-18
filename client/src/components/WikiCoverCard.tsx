import { rolesEnabledInAnySetup, modifiersEnabledInAnySetup } from "../game/setups";
import React, { ReactElement } from 'react';
import translate from '../game/lang';
import Wiki from '../components/Wiki';
import "./wiki.css";
import { WikiArticleLink } from './WikiArticleLink';
import { useLobbyOrGameState } from './useHooks';
import { MODIFIERS, ModifierID } from '../game/modifiers';
import { getAllRoles } from '../game/roleListState.d';

export default function WikiCoverCard(props: Readonly<{
    initialWikiPage?: WikiArticleLink
}>): ReactElement {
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

    return <div className='wiki-cover-card'>
        <h1>{translate("menu.wiki.title")}</h1>
        <Wiki enabledRoles={enabledRoles} enabledModifiers={enabledModifiers} initialWikiPage={props.initialWikiPage}/>
    </div>;
}
