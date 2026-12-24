/* A stranger's words made safe for an issue on GitHub: they render as they
 * were typed, link nowhere and call nobody. */

const APART = "\u200b";
/** The longest one field may be. */
export const FIELD_MAX = 2000;

export const oneLine = (text: string) => text.replace(/[\p{Cc}\p{Cf}\s]+/gu, " ").trim();

export function plain(text: string): string {
  return oneLine(text).slice(0, FIELD_MAX)
    .replace(/&/g, "&amp;")
    .replace(/[\\`*_{}[\]()<>|~!#]/g, "\\$&")
    .replace(/@|#(?=\d)|\bGH-(?=\d)|:(?=\/\/)|\bwww(?=\.)/gi, found => found + APART);
}

/** A title: Markdown means little there, a mention would still be one. */
export const title = (text: string, most: number) => oneLine(text).replace(/@/g, "@" + APART).slice(0, most);

/** An address as code, which GitHub does not link; nothing where it is no address. */
export function address(text: string): string {
  try {
    const { protocol, href } = new URL(text);
    return /^https?:$/.test(protocol) ? "`" + href.replace(/`/g, "%60").slice(0, 500) + "`" : "";
  } catch { return ""; }
}
