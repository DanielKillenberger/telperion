/* The bark's shader with the marks some barks carry over their relief: the
 * pores of a smooth bark, curling plates and bark that is shed. It is the
 * plain bark's own text with the functions the marks change put in, and a
 * file of its own, fetched only for a tree whose bark has them. */
import { BARK as GLSL } from "./bark-glsl.generated";
import { BARK as WGSL } from "./bark-wgsl.generated";
import { MARKS as GLSL_MARKS } from "./marks-glsl.generated";
import { MARKS as WGSL_MARKS } from "./marks-wgsl.generated";

// Both are cut behind each `;` and line, as `three/text.rs` cut them to compare them.
function marked(plain: string, marks: typeof GLSL_MARKS): string {
  const said = plain.match(/[^;\n]*[;\n]|[^;\n]+$/g) ?? [];
  return marks.map(part => typeof part === "string" ? part : said.slice(...part).join("")).join("");
}
export const MARKED = { glsl: marked(GLSL, GLSL_MARKS), wgsl: marked(WGSL, WGSL_MARKS) };
