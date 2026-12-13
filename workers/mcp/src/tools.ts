/* The tools an AI client sees: one per action a person takes in Studio to fit
 * a species and publish it. Every tool but a session-less list_presets runs
 * in the user's tab, which validates with Studio's own rules. */

import { SHOTS } from "../../../apps/studio/fit/camera";

export const INSTRUCTIONS = `Telperion grows trees botanically in the user's browser. The user opens Tree Studio, starts a live session in the AI Fit tab and gives you a code like K7M4-Q2P9; pass it as session_code to every tool.
1. get_studio_state, then capture_view to look. Read rows with get_dials; never guess a path.
2. Pick a starting tree with select_preset and its age and seed with set_tree_basics.
3. Change a few rows at a time with apply_patch, then capture_view before the next change. revert_to_step undoes.
4. Record what you rely on with add_research (notes, http(s) URLs, per-row citations). Rows under /traits/wood/ need a citation from a real source the user gave; never invent one.
5. Name the specimen with set_tree_metadata, check get_publish_payload, then publish_to_library. The user completes any human check in Studio.`;

const code = { type: "string", description: "The live session code shown in Studio's AI Fit tab, e.g. K7M4-Q2P9." };
const citations = { type: "object", additionalProperties: { type: "string" },
  description: "Source text per row path, e.g. {\"/traits/wood/rhoDry\": \"Wood Handbook, table 5-3a\"}; from the user's research, never invented." };
const view = { type: "string", enum: ["whole", "bare", "leaf"], description: "Whole tree, bare wood, or one leaf." };
const camera = { anyOf: [
  { type: "string", enum: SHOTS, description: "A named shot; front is the framed pose, side and back turn round it." },
  { type: "object", additionalProperties: false, properties: {
    yaw: { type: "number", description: "Degrees round the tree." },
    pitch: { type: "number", minimum: 1, maximum: 89, description: "Degrees above the horizon." },
    distance: { type: "number", description: "Metres from the target, inside get_studio_state's camera.distance_range." },
    target: { type: "array", items: { type: "number" }, minItems: 3, maxItems: 3, description: "[x, y, z] in metres, y up." },
  } },
] };
const rgb = (what: string) => ({ type: "array", items: { type: "number", minimum: 0 }, minItems: 3, maxItems: 3,
  description: `${what} as linear [red, green, blue]; see get_studio_state's scene for current values.` });
const text = (description: string) => ({ type: "string", description });

const read = { readOnlyHint: true, openWorldHint: false };
const edit = { readOnlyHint: false, destructiveHint: false, idempotentHint: false, openWorldHint: false };
const tool = (name: string, title: string, description: string, properties: object, required: string[] = [], annotations: object = edit) =>
  ({ name, title, description, inputSchema: { type: "object", required: ["session_code", ...required],
    properties: { session_code: code, ...properties } }, annotations });

export const TOOLS = [
  tool("get_studio_state", "Read the Studio state",
    "The live tree: preset or library tree, age, seed, view, camera, scene, current timeline step and recent steps, the metadata and research drafts, build metrics (height, bounds, foliage) and publish readiness.",
    {}, [], read),
  { name: "list_presets", title: "List starting trees",
    description: "Official built-in presets; with include_community and a session_code, also matching Public Tree Library trees. Pass an id to select_preset.",
    inputSchema: { type: "object", properties: { session_code: code, query: text("Words to match in the name."),
      include_community: { type: "boolean", description: "Also search the Public Tree Library (needs session_code)." } } },
    annotations: read },
  tool("get_dials", "Read parameter rows",
    "Live parameter rows: path, group, value, bounds, unit, when the row lies dormant, and its meaning. Paged; filter by a path fragment or a group (size, form, branching, leaves, flowers, bark, supernatural, advanced).",
    { filter: text("Path fragment or group name."), offset: { type: "integer", minimum: 0, description: "First row, 0 by default; the reply gives next_offset." } }, [], read),
  tool("get_timeline", "Read the Fit timeline",
    "Every Fit step: number, parent, note, the rows it changed and the citations it holds. The newest steps come last.",
    {}, [], read),
  tool("select_preset", "Start from a tree",
    "Load an official preset or a Public Tree Library tree (an id from list_presets) as the live tree, with its own age and seed, as a new timeline step.",
    { id: text("A preset slug or library tree id from list_presets.") }, ["id"]),
  tool("set_tree_basics", "Set age or seed",
    "Regrow the live tree at another age and/or seed as a new timeline step. Old trees take longer to grow.",
    { age: { type: "integer", minimum: 1, description: "Age in whole years." },
      seed: { type: "integer", minimum: 0, maximum: 4294967295, description: "Specimen seed." } }),
  tool("apply_patch", "Change parameter rows",
    "Validate and set rows on the live tree, wait for it to regrow and add a reversible timeline step. Rows under /traits/wood/ need a source or a citation.",
    { set: { type: "object", additionalProperties: { type: ["number", "boolean", "null"] },
        description: "Row paths from get_dials to values, e.g. {\"/traits/form/shootMaxM\": 0.6}; null clears an optional row." },
      note: text("One short line for the timeline saying why."),
      source: text("One citation for every cited row in this patch."), citations }, ["set"]),
  tool("revert_to_step", "Go back to a step",
    "Return the live tree to an earlier timeline step; later steps stay in the timeline.",
    { step: { type: "integer", minimum: 0, description: "Timeline step number." } }, ["step"]),
  tool("add_research", "Attach research",
    "Append research notes, http(s) reference URLs and per-row citations to the specimen (or replace them all with replace). Shown in Studio and published with the tree.",
    { notes: text("Notes and attribution, up to 4096 characters in all."),
      sources: { type: "array", items: { type: "string" }, description: "Reference URLs, http(s) only, 12 at most." },
      citations, replace: { type: "boolean", description: "Replace the research instead of appending." } }),
  tool("remove_research", "Remove research",
    "Remove one reference URL, one row citation, or clear the notes.",
    { url: text("A reference URL to remove."), citation_path: text("A row path whose citation to remove."),
      clear_notes: { type: "boolean", description: "Clear the notes." } }),
  tool("set_view", "Set view and camera",
    "Switch the drawn view and/or move the camera. Does not change the tree.",
    { view, camera }),
  tool("set_scene", "Set lighting and wind",
    "Change the sun, sky, ground and wind the tree is drawn under; inspection only, not part of the tree.",
    { wind: { type: "number", minimum: 0, maximum: 1, description: "Wind strength." },
      sun_elevation: { type: "number", minimum: 0, maximum: 90, description: "Degrees." },
      sun_azimuth: { type: "number", minimum: 0, maximum: 360, description: "Degrees." },
      sun_color: rgb("Sun radiance, 0…10 per channel"), sky_zenith: rgb("Sky overhead, 0…10"),
      sky_horizon: rgb("Sky at the horizon, 0…10"), ground_color: rgb("Ground albedo, 0…1") }),
  tool("capture_view", "Capture the viewport",
    "Wait for the tree to finish drawing, optionally after a view or camera change, and return a screenshot with build metrics.",
    { view, camera }, [], { ...edit, idempotentHint: true }),
  tool("set_tree_metadata", "Name the specimen",
    "Set the names the tree is published under; fields not sent stay as they are. Fills Studio's Publish to Library form.",
    { common_name: text("Up to 80 characters; required to publish."), scientific_name: text("Up to 120 characters."),
      tags: { type: "array", items: { type: "string" }, description: "Up to 12 tags of 32 characters." },
      author: text("Author handle, up to 64; required to publish."), licence: text("e.g. CC BY 4.0; required to publish."),
      summary: text("Up to 512 characters.") }),
  tool("get_publish_payload", "Preview the library entry",
    "The exact Public Tree Library JSON this tree would publish as (the export), checked by the library's rules, and the fields or citations still missing.",
    {}, [], read),
  tool("publish_to_library", "Publish to the library",
    "Merge any names and research sent, check them, then publish. Where Studio uses a human check, opens the filled Publish form for the user to finish. Without confirm, opens the form as a preview.",
    { common_name: text("Common name."), scientific_name: text("Scientific name."),
      tags: { type: "array", items: { type: "string" } }, author: text("Author handle."), licence: text("Licence."),
      notes: text("Research notes to append."), sources: { type: "array", items: { type: "string" }, description: "Reference URLs to add." },
      confirm: { type: "boolean", description: "Publish now where no human check is configured." } },
    [], { readOnlyHint: false, destructiveHint: false, idempotentHint: false, openWorldHint: true }),
];
