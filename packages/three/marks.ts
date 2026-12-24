/* The bark's shader with the marks some barks carry over their relief: the
 * pores of a smooth bark, curling plates and bark that is shed. It is the
 * plain bark's own text with the functions the marks change put in, and a
 * file of its own, fetched only for a tree whose bark has them. */
import { BARK as GLSL } from "./bark-glsl.generated";
import { BARK as WGSL } from "./bark-wgsl.generated";
import { MARKS as GLSL_MARKS } from "./marks-glsl.generated";
import { MARKS as WGSL_MARKS } from "./marks-wgsl.generated";

function marked(plain: string, marks: typeof GLSL_MARKS): string {
  const lines = plain.split("\n");
  return marks.map(part => typeof part === "string" ? part : lines.slice(...part).join("\n")).join("\n");
}
export const MARKED = { glsl: marked(GLSL, GLSL_MARKS), wgsl: marked(WGSL, WGSL_MARKS) };
