import { UnsafeString } from "./gameState.d";
import { RoleList, RoleOutline, translateRoleOutline } from "./roleListState.d";
import { highestOutlineCountOfRoleLists, outlineLabel, setupLetter } from "./setups";

export function find(text: string): RegExp {
    // Detect if iOS <= 16.3
    // https://bugs.webkit.org/show_bug.cgi?id=174931
    // https://stackoverflow.com/a/11129615
    if(
        /(iPhone|iPod|iPad)/i.test(navigator.userAgent) && 
        /OS ([2-9]_\d)|(1[0-5]_\d)|(16_[0-3])(_\d)? like Mac OS X/i.test(navigator.userAgent)
    ) { 
        // This won't work if a keyword starts with a symbol.
        return RegExp(`\\b${regEscape(text)}(?!\\w)`, "gi");
    } else {
        return RegExp(`(?<![a-zA-Z])${regEscape(text)}(?![a-zA-Z])`, "gi");
    }
}

export function regEscape(text: string) {
    return text.replace(/[-[\]{}()*+?.,\\^$|#\s]/g, '\\$&')
}

export function replaceMentions(rawText: UnsafeString, playerNames: UnsafeString[], roleLists: RoleList[]): UnsafeString {
    let text = rawText;
    playerNames.map((el, i) => [i, el] as [number, UnsafeString]).reverse().forEach(([i, player]) => {
        text = (text as string).replace(find(`@${i + 1}`), player as string);
    });
    playerNames.map((el, i) => [i, el] as [number, UnsafeString]).reverse().forEach(([i, player]) => {
        text = (text as string).replace(find(`@${player}`), player as string);
    });

    const setupCount = roleLists.length;
    const outlineText = (setupIndex: number, outlineIndex: number) => {
        const outline: RoleOutline | undefined = roleLists[setupIndex]?.[outlineIndex];
        if (outline === undefined) return null;
        return `${outlineLabel(setupCount, setupIndex, outlineIndex)}: ${translateRoleOutline(outline, playerNames)}`;
    };
    const outlineCount = highestOutlineCountOfRoleLists(roleLists);

    // Reversed so @o12 is replaced before @o1
    for (const outlineIndex of [...Array(outlineCount).keys()].reverse()) {
        for (let setupIndex = 0; setupIndex < setupCount; setupIndex++) {
            const replacement = outlineText(setupIndex, outlineIndex);
            if (replacement === null) continue;
            text = (text as string).replace(find(`@o${setupLetter(setupIndex)}${outlineIndex + 1}`), replacement);
        }
        const allSetups = roleLists
            .map((_, setupIndex) => outlineText(setupIndex, outlineIndex))
            .filter(replacement => replacement !== null)
            .join(" ");
        if (allSetups !== "") {
            text = (text as string).replace(find(`@o${outlineIndex + 1}`), allSetups);
        }
    }
    return text;
}
