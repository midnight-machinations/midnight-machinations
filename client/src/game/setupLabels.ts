export function setupLetter(setupIndex: number): string {
    let letters = "";
    let n = setupIndex + 1;
    while (n > 0) {
        const remainder = (n - 1) % 26;
        letters = String.fromCharCode(65 + remainder) + letters;
        n = Math.floor((n - 1) / 26);
    }
    return letters;
}

export function outlineLabel(setupCount: number, setupIndex: number, outlineIndex: number): string {
    return (setupCount > 1 ? setupLetter(setupIndex) : "") + (outlineIndex + 1);
}

export function setupChance(setups: readonly { weight: number }[], index: number): number {
    const total = setups.reduce((sum, setup) => sum + Math.max(0, setup.weight), 0);
    if (total === 0) return 1 / setups.length;
    return Math.max(0, setups[index].weight) / total;
}
