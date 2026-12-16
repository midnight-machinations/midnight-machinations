// Pure helpers for labeling setups, with no imports, so tests can load this file directly.

/**
 * The letter a setup is labeled with: A to Z, then AA, AB, and so on.
 * @param index The setup's index, from 0.
 */
export function setupLetter(index: number): string {
    let letters = "";
    let n = index + 1;
    while (n > 0) {
        const remainder = (n - 1) % 26;
        letters = String.fromCharCode(65 + remainder) + letters;
        n = Math.floor((n - 1) / 26);
    }
    return letters;
}

/** The label of an outline in a setup, like "B3". With only one setup, it's just the outline's number. */
export function outlineLabel(setupCount: number, setupIndex: number, outlineIndex: number): string {
    return (setupCount > 1 ? setupLetter(setupIndex) : "") + (outlineIndex + 1);
}

/**
 * The chance, from 0 to 1, that a game picks the setup at `index`, like the server picks:
 * proportional to weight, or equally likely if every weight is zero.
 */
export function setupChance(setups: readonly { weight: number }[], index: number): number {
    const total = setups.reduce((sum, setup) => sum + Math.max(0, setup.weight), 0);
    if (total === 0) return 1 / setups.length;
    return Math.max(0, setups[index].weight) / total;
}
