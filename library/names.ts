/* What may not stand in a tree's name or its maker's. Both are read by
 * everybody and go up at once, so neither carries a link nor a character
 * nobody can see. The page and the server ask here alike. */

/** An address with its scheme, with www, with a path, or a word under a common ending. */
const LINK = new RegExp(String.raw`[a-z][a-z\d+.-]*:\/\/|\bmailto:|\bwww\d?\.|[\p{L}\d-]\.\p{L}{2,}\/|[\p{L}\d-]\.(?:` +
  "com|net|org|info|biz|io|dev|app|ai|co|me|xyz|shop|store|online|site|top|club|link|live|tv|gg|ly|cc|to|eu|uk|us|ch|de|at|fr|it|es|nl|pl|ru|cn|jp|br|in" +
  String.raw`)(?![\p{L}\d])`, "iu");
/** Controls, formatting marks, and letters that are drawn as nothing. */
const HIDDEN = /[\p{Cc}\p{Cf}\p{Co}\p{Cs}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}\u2800]/u;
/** The joiners emoji, Arabic and Indic writing are spelt with. */
const SPELLING = /(?<=\p{Extended_Pictographic})[\uFE0E\uFE0F]|(?<=[\d#*])\uFE0F(?=\u20E3)|(?<=[\p{Extended_Pictographic}\p{Emoji_Modifier}\uFE0F])\u200D(?=\p{Extended_Pictographic})|(?<=[\p{Script=Arabic}\p{M}])[\u200C\u200D](?=\p{L})/gu;

/** Why this name cannot stand in the library, or null. */
export function unfit(name: string): "a link" | "a hidden character" | null {
  if (HIDDEN.test(name.replace(SPELLING, ""))) return "a hidden character";
  return LINK.test(name.normalize("NFKC")) ? "a link" : null;
}
