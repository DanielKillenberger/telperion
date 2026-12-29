/* The tree maker's tools as an AI client sees them: a named species in a few
 * calls. The maker's own words for them are `crates/telperion-maker/src/tools.rs`. */

const text = (description: string) => ({ type: "string", description });
const number = (description: string) => ({ type: "number", description });
const colour = (what: string) => ({ type: "string", pattern: "^#[0-9a-fA-F]{6}$", description: `${what}, #rrggbb as a photograph shows it` });

const SEEN: Record<string, string> = {
  width_at_10: "crown width at a tenth of the height, as a share of the tree's height",
  width_at_30: "the same at three tenths", width_at_50: "the same at half the height",
  width_at_70: "the same at seven tenths", width_at_90: "the same at nine tenths",
  clear_share: "height the leaves begin at, as a share of the tree's height",
  limb_low_deg: "how far the lowest limbs stand from upright: 0 upright, 90 level, more hangs",
  limb_middle_deg: "the same for limbs at mid crown", limb_high_deg: "the same for limbs near the top",
  sky: "share of the crown's outline that is holes where sky shows: 0.02 solid, 0.1 airy, 0.2 thin",
  shoots: "share of the outline that is lone shoots standing out: 0.04 closed, 0.1 loose, 0.2 ragged with whips",
  layers: "how the leafy masses lie: 0 rounded, 0.1 flat layers, 0.2 level shelves, -0.1 upright plumes",
  trunk_share: "trunk thickness at breast height as a share of the height, where no trunk size is given: 0.02 slender, 0.04 usual, 0.08 stout",
  stems: "stems from the ground", fork_at: "height the trunk divides at, as a share of the height; 1 where one leader runs to the top",
  leaf_hang_deg: "how far leaves point below level; negative where they stand up",
  twig_hang_deg: "only for a tree that weeps or stands up like a broom: how far thin twigs point below level: 25 a weeping willow, 10 a silver birch, -45 a poplar",
};
const seen = { type: "object", additionalProperties: false, description: "What photographs or descriptions of the open-grown tree show; only what you know",
  properties: Object.fromEntries(Object.entries(SEEN).map(([name, about]) => [name, number(about)])) };
const size = (unit: string) => ({ type: "object", additionalProperties: false, required: ["source"], description: unit,
  properties: { low: { type: "number", minimum: 0 }, high: { type: "number", minimum: 0 }, source: text("Where it is published, never invented; for an imaginary tree: the user's words") } });
const WORDS = ["right", "off", "unreached"];
const PARTS = ["habit", "crown", "leaves", "bark", "fruit"];

type Declared = { name: string; title: string; description: string; inputSchema: object; annotations: object };
type Tool = (name: string, title: string, description: string, properties: object, required?: string[], annotations?: object) => Declared;
export const makerTools = (tool: Tool, read: object) => [
  tool("begin_tree", "Begin a tree of a species",
    "How to make the tree of a named species, or an imaginary one, in a few calls, and a picture of the trees it can start from. Call it first.", {}, [], read),
  tool("start_tree", "Make the first look",
    "Starts from one known tree or a blend, fits every measure in the user's browser and returns look 1 as a picture. May answer making: then call look_at_tree.",
    { species: text("Common name; for an imaginary tree a short name from the user's words"), scientific_name: text("Scientific name; none for an imaginary tree"), age: number("Years, 40 where nothing speaks for another"),
      from: { type: "object", additionalProperties: { type: "number" }, description: "Names from begin_tree with their weights: the build nearest" },
      sizes: { type: "object", additionalProperties: false, description: "Published sizes at about that age, grown in the open", properties: {
        height_m: size("metres"), crown_width_m: size("metres"), trunk_diameter_m: size("metres, at breast height"), clear_trunk_open_m: size("metres of bare trunk"),
        leaf_length_m: size("metres of one blade or needle"), leaf_width_m: size("metres of one blade") } },
      seen, bark: text("The start whose bark is nearest"),
      keep_bark: { type: "boolean", description: "Only where the user wants that start's bark as it is: no colour and no size fitted, and no bark row can be moved" }, leaves: text("The start whose leaves are nearest in shape"),
      wood: text("The start whose timber is nearest, whatever its habit: the species' kin, or one as hard and heavy. It sets how thick a trunk the crown needs"),
      bark_colour: colour("The bark"), leaf_colour: colour("The leaves' front"),
      leaf_breadth: number("Width of one blade as a share of its length: a needle 0.05, a lime's 0.9"),
      leaflets: { type: "object", required: ["count", "axis_m", "long_m"], description: "Only for compound leaves", properties: {
        count: number("Leaflets of one leaf"), axis_m: number("Metres of stalk and axis together"), long_m: number("Metres of one leaflet"), hand: { type: "boolean", description: "Whether all leave one point" } } },
      flowers: { type: "object", required: ["at", "colour"], description: "Only for showy flowers", properties: {
        at: number("When they stand open, a share of the year (May 0.38)"), colour: colour("The petals"), like: text("The start whose cluster is nearest") } },
      fruit: { type: "object", additionalProperties: false, description: "Fruit or cones, asked of every tree: at, flowers, until, long_m, wide_m, colour and together; or none alone, with season or unseen", properties: {
        at: number("When it hangs ripe, a share of the year"), flowers: number("When the tree flowers before it, a share of the year, showy or not; not needed where flowers.at is given"), until: number("When the last have fallen, a share of the year"),
        long_m: number("Metres"), wide_m: number("Metres"), colour: colour("The fruit"),
        together: { type: "number", minimum: 1, description: "How many hang in one bunch; a single cone 1" }, none: { enum: ["season", "unseen"] } } } },
    ["species", "from", "seen", "fruit", "wood"]),
  tool("look_at_tree", "Wait for the look",
    "Waits for the look that start_tree, improve_tree or finish_tree is still making. Call it again while it answers making.", {}),
  tool("tree_causes", "Find what to move",
    "Parameters that act on each fault, with what moving them did to this kind of tree. Once, with all faults.",
    { faults: { type: "array", items: { type: "string" }, description: "One cause each, in plain words" } }, ["faults"], read),
  tool("improve_tree", "Make the next look",
    "Moves parameters by degree, fits the measures again, returns the next look. May answer making: then call look_at_tree.",
    { why: text("One plain sentence for the user: what is wrong with the tree and what you do about it"), seen,
      back_to: { type: "integer", minimum: 1, description: "Step from this look, not the last" },
      moves: { type: "array", items: { type: "object", required: ["parameter"], properties: { parameter: text("As tree_causes names it"),
        by: number("Tenths of its scale, -10 to 10"), colour: colour("A colour it shall have, in place of by") } } } }, ["why", "moves"]),
  tool("finish_tree", "Finish the tree",
    "Grows the best look from four seeds, checks for severe faults and leaves the tree in the Studio. Publishes nothing.",
    { look: { type: "integer", minimum: 1, description: "The best look; the last where left out" },
      stands: { type: "object", required: PARTS, description: "Each part of the best look beside the real plant: right, off where another look might mend it, unreached where no parameter did",
        properties: Object.fromEntries(PARTS.map(part => [part, { enum: WORDS }])) },
      gaps: { type: "array", items: { type: "string" }, description: "What no parameter reached, and what was tried" },
      left: { type: "array", items: { type: "string" }, description: "Faults that remain" } }, ["stands", "gaps", "left"]),
];
