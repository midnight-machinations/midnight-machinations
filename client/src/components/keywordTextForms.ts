// Markdown text (wiki articles) is HTML-escaped by marked before keywords are matched,
// so a keyword like "can't tell" appears there as "can&#39;t tell". Plain text (chat)
// keeps the raw characters. Returns every form a keyword's text can take.
const MARKED_ESCAPES: Record<string, string> = {
    "&": "&amp;",
    "<": "&lt;",
    ">": "&gt;",
    "\"": "&quot;",
    "'": "&#39;",
};

export function keywordTextForms(text: string): string[] {
    const escaped = text.replace(/[&<>"']/g, char => MARKED_ESCAPES[char]);
    return escaped === text ? [text] : [text, escaped];
}
