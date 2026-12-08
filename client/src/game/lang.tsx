import enUsJson from "../resources/lang/en_us.json";
import brokenKeyboardJson from "../resources/lang/broken_keyboard.json";
import dyslexicJson from "../resources/lang/dyslexic.json";

export let langMap: ReadonlyMap<string, string>;
export let langText: string;
export let langJson: any;

export const LANGUAGES = ["en_us", "broken_keyboard", "dyslexic"] as const;
export type Language = typeof LANGUAGES[number]

const LANGUAGE_IMPORTS: Record<Language, any> = {
    "en_us": enUsJson,
    "broken_keyboard": brokenKeyboardJson,
    "dyslexic": dyslexicJson
};

/// BCP 47 locale for each language, used to pick plural forms (see `formatLangString`).
const LANGUAGE_LOCALES: Record<Language, string> = {
    "en_us": "en-US",
    "broken_keyboard": "en-US",
    "dyslexic": "en-US"
};

let pluralRules: Intl.PluralRules;

switchLanguage("en_us");

export function switchLanguage(language: Language) {
    langJson = LANGUAGE_IMPORTS[language];
    langMap = new Map<string, string>(Object.entries(langJson));
    langText = JSON.stringify(langJson, null, 1);
    pluralRules = new Intl.PluralRules(LANGUAGE_LOCALES[language]);
}

/// Returns the translated string with the given key, replacing the placeholders with the given values.
export default function translate(langKey: string, ...valuesList: (string | number)[]): string {
    const translation = translateChecked(langKey, ...valuesList);

    if (translation === null) {
        console.error("Attempted to use non existent lang key: "+langKey);
        return "ERROR: "+langKey;
    } 

    return translation;
}

export function translateAny(langKeys: string[], ...valuesList: (string | number)[]): string {
    for (const key of langKeys) {
        const translation = translateChecked(key, ...valuesList);

        if (translation !== null) {
            return translation;
        }
    }

    console.error("Attempted to use non existent lang key: "+langKeys.at(-1));
    return "ERROR: "+langKeys.at(-1);
}

export function translateChecked(langKey: string, ...valuesList: (string | number)[]): string | null {
    const out = langMap.get(langKey);
    if(out===undefined){
        return null;
    }
    return formatLangString(out, valuesList, pluralRules);
}

// `{\N|form:text|form:text...}`: a plural block that picks a form using value N.
export const PLURAL_BLOCK = /\{\\(\d+)((?:\|[^|{}]*)+)\}/g;
// `\N`: the Nth value.
const PLACEHOLDER = /\\(\d+)/g;

/**
 * Fills in a lang string's placeholders.
 * - `\0`, `\1`, ... are replaced with the matching value.
 * - `{\0|one:bullet|other:bullets}` picks a form using value 0 and the language's
 *   plural rules (Intl.PluralRules). Forms are named by CLDR plural category
 *   (zero, one, two, few, many, other) or `=N` for an exact number, which wins over
 *   a category. `other` is the fallback, so always give it. A form's text may itself
 *   contain placeholders, e.g. `{\0|=0:no bullets|other:\0 bullets}`, but not `|`, `{` or `}`.
 *
 * Placeholders without a value are left as they are. A plural block whose value is
 * missing or isn't a number uses its `other` form.
 */
export function formatLangString(
    text: string,
    valuesList: readonly (string | number)[],
    rules: Intl.PluralRules = pluralRules
): string {
    return text
        .replace(PLURAL_BLOCK, (block, index: string, formsText: string) => {
            const forms = new Map<string, string>();
            for (const form of formsText.slice(1).split("|")) {
                const colon = form.indexOf(":");
                if (colon === -1) return block;
                forms.set(form.slice(0, colon).trim(), form.slice(colon + 1));
            }

            const value = valuesList[Number(index)];
            const count = typeof value === "number" ? value : Number(value);
            if (value === undefined || value === "" || Number.isNaN(count)) {
                return forms.get("other") ?? block;
            }

            return forms.get("=" + count)
                ?? forms.get(rules.select(count))
                ?? forms.get("other")
                ?? block;
        })
        // One pass, so a value that contains `\N` (like a player name) is never substituted again
        .replace(PLACEHOLDER, (placeholder, index: string) => {
            const value = valuesList[Number(index)];
            return value === undefined ? placeholder : String(value);
        });
}

export function languageName(language: Language): string {
    const json = LANGUAGE_IMPORTS[language];
    return json.language;
}