/* The tools an AI client sees: one per action a person takes in Studio to fit
 * a species and publish it. Every tool but a session-less list_presets runs
 * in the user's tab, which validates with Studio's own rules. */

import { SHOTS } from "../../../apps/studio/fit/camera";
import { makerTools } from "./maker-tools";
import { ROWS_MAX } from "./gap";
import { PHOTOGRAPHS_MAX, SIZES } from "./judge";

export const INSTRUCTIONS = `Telperion grows trees botanically in the user's browser. The user opens Tree Studio, starts a live session in the AI Fit tab and gives you a code like K7M4-Q2P9; pass it as session_code to every tool.

On a connection or setup message without a fitting request: call only get_studio_state to verify the session code, confirm you are connected in one short sentence, and wait for the user's next message. Make no edits, camera moves, captures, preset changes, or publish previews until the user asks.

When the user asks for the tree of a named species, or for an imaginary tree they describe: call begin_tree and do as it says. It takes about eight calls and five minutes, and the tree appears in the Studio by itself.

When the user asks to change or inspect the tree that is open:
1. Call get_studio_state and capture_view to look. Find rows with search_parameters: a few words for what the row does (e.g. "peeling bark", "weeping droop", "buttress root", "leaf translucency"), optionally a group, changed_only or active_only; it returns the best rows with value, bounds, unit and meaning in one call. Never guess a path, and do not page through get_parameters to find rows: it is for reading a whole group or the whole table.
2. Keep the currently open tree unless the user asks for another species or base. select_preset replaces the live tree with that preset's default age and seed (resetting edits, though revert_to_step can return to any prior step); set_tree_basics changes age or seed. select_preset keeps the draft names and research of the tree before it (see carried_over_draft in its reply): when switching to a new species, call set_tree_metadata straight away with the new common_name and scientific_name, and replace or remove research that belonged to the old one (add_research with replace, remove_research).
3. Change a few rows at a time with apply_patch and inspect with capture_view before the next change. revert_to_step undoes.
4. Record sources with add_research (notes, http(s) URLs, per-row citations). Rows under /traits/wood/ need a citation from a real source the user gave; never invent one.
5. Raise /bloom/flowering to flower naturally and /bloom/axillaryShare to develop clusters in distal leaf axils. When /supernatural/enabled is true, explicit /supernatural/flowering/age0..age14 overrides take precedence even at zero. /bloom/lateralFlowering flowers the side buds along young shoots (cherries), and /bloom/oldWoodFlowering recruits older buds; both act independently of the tips. Check metrics.floret_instances and metrics.flowering, and inspect blossoms with capture_view({ camera: "closeup_crown" }).
6. set_tree_metadata sets the specimen's Public Library draft metadata (it does not create an official built-in preset); name the specimen as soon as its species is known (step 2). When the user wants to publish, look at get_studio_state's metadata: author is already there when the user has published from this browser before. Every tree is published free for anyone to use for anything, without naming its maker (CC0 1.0): tell the user so before they publish, because it cannot be taken back, and do not send a licence. A preset or library tree whose shape nobody changed is refused; change it first. Ask only for what publish.missing_fields names, then call publish_to_library. Where Studio has a human check, the tree is NOT published by that call: tell the user to go to the Studio tab in their browser, do the human check in the open form and press Add to library.
7. When a tree seems finished, and before publishing, offer check_tree: a judge that has not seen this conversation looks at three specimens and lists where they differ. For a real species pass photographs and published sizes with their source; for an imaginary tree pass the user's description. For each severe fault the reply names parameter moves worth trying, or a gap in the engine. Tell the user the faults as they are, try the moves, keep one only when capture_view shows the tree closer to the photograph or the description, and check again. It says nothing on whether the tree is good enough: the user decides that, and whether to publish.
8. If parameters cannot reach what is asked, or check_tree suspects a gap, do not settle for a poor likeness and do not claim a gap without proof. Pick the parameters that could plausibly do it, grow them with try_parameters, and look at both ends of the nearest with draw. Then call file_engine_gap: it says whether the engine must change, a parameter is broken, or proof is missing. A report names one reason: no setting for it (propose a new row), a setting stops too early (propose that same row with the range it needs), or a setting does the wrong thing (a defect, which the user reports with the link in the reply). It shows the text first; the user must agree before you call it with the code that came with it, because the issue is public.

When the user wants to explore instead of fitting a species: find_new_tree puts a tree nobody has drawn before on the canvas, more_like_this takes a small step from it, and go_further_out goes on in one direction for as long as what grows is a tree. Pass keep to hold the crown, leaves, bark or flowers while the rest changes, and pass it again for as long as they should stay. set_tree_basics shows the same tree at another age or from another seed. Odd and ugly trees belong here: describe them, never apologise for them. Do not call a tree the first of its kind and do not say how many there are. When the user likes one, ask what to name it and which name to show as its finder, then call claim_tree. Never claim a tree on your own.`;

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
const keep = { type: "array", items: { type: "string", enum: ["crown", "leaves", "bark", "flowers"] }, uniqueItems: true, maxItems: 3,
  description: "The parts that stay as they are while the rest changes." };
const text = (description: string) => ({ type: "string", description });

const read = { readOnlyHint: true, openWorldHint: false };
const edit = { readOnlyHint: false, destructiveHint: false, idempotentHint: false, openWorldHint: false };
const tool = (name: string, title: string, description: string, properties: object, required: string[] = [], annotations: object = edit) =>
  ({ name, title, description, inputSchema: { type: "object", required: ["session_code", ...required],
    properties: { session_code: code, ...properties } }, annotations });

export const TOOLS = [
  ...makerTools(tool, read),
  tool("get_studio_state", "Read the Studio state",
    "The live tree: draft_name vs base_preset, changed_rows, age, seed, view, camera, scene, current timeline step and recent steps, metadata and research drafts, build metrics (height, bounds, foliage_instances, floret_instances, flowering status) and publish readiness.",
    {}, [], read),
  { name: "list_presets", title: "List starting trees",
    description: "Official built-in presets; with include_community and a session_code, also matching Public Tree Library trees. Pass an id to select_preset.",
    inputSchema: { type: "object", properties: { session_code: code, query: text("Words to match in the name."),
      include_community: { type: "boolean", description: "Also search the Public Tree Library (needs session_code)." } } },
    annotations: read },
  tool("get_parameters", "Read parameter rows",
    "Live parameter rows in catalogue order, 60 a page: path, group, value, bounds, unit, when the row lies dormant, and its meaning. To find rows by what they do, use search_parameters instead. filter takes a path fragment or a group (size, form, branching, leaves, flowers [initiation, seating, shape and colour], bark, supernatural, advanced), or several words that must all match; case does not matter. The first unfiltered page lists every group with its row count.",
    { filter: { type: "string", maxLength: 200, description: "Path fragment, group name, or words that must all match a row's path, group or meaning." }, offset: { type: "integer", minimum: 0, description: "First row, 0 by default; the reply gives next_offset." } }, [], read),
  { name: "search_parameters", title: "Search parameter rows",
    description: "Find live parameter rows by what they do. query words are matched, whatever their case or ending, against each row's path (storageParenchyma answers to storage and parenchyma), group, meaning, unit and dormancy condition; rows answering to more of the words come first, then the higher score. Returns total_matches, returned, groups (matches per group) and rows with the same fields as get_parameters. Without a query it lists rows in catalogue order, which with changed_only reads what was edited since the starting preset. At most limit rows come back: when total_matches is larger, narrow by group or add a word.",
    inputSchema: { type: "object", required: ["session_code"], additionalProperties: false, properties: { session_code: code,
      query: { type: "string", maxLength: 200, description: "Up to 12 words for what the row does, e.g. \"peeling bark\", \"multi stem basal\", \"wood density\"." },
      group: text("Only rows of this group, whatever its case: size, form, branching, leaves, flowers, bark, supernatural or advanced."),
      changed_only: { type: "boolean", description: "Only rows whose value differs from the starting preset." },
      active_only: { type: "boolean", description: "Leave out rows whose dormancy condition holds on the current tree, where the row values can settle it; a condition they cannot settle keeps the row." },
      limit: { type: "integer", minimum: 1, maximum: 60, description: "Rows returned, 25 by default." } } },
    annotations: read },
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
        description: "Row paths from search_parameters or get_parameters to values, e.g. {\"/traits/form/shootMaxM\": 0.6}; null clears an optional row." },
      note: text("One short line for the timeline saying why."),
      source: text("One citation for every cited row in this patch."), citations }, ["set"]),
  tool("revert_to_step", "Go back to a step",
    "Return the live tree to an earlier timeline step; later steps stay in the timeline.",
    { step: { type: "integer", minimum: 0, description: "Timeline step number." } }, ["step"]),
  tool("find_new_tree", "Find a tree nobody has named",
    "Grow a tree from its own point in the space of trees, as the Explore page does, and make it the live tree as a new timeline step. Another tree at every call. A mood narrows what comes. May answer running: call it again with the same input.",
    { mood: { type: "string", enum: ["blossom", "umbrellas", "red-and-gold", "small"], description: "Trees in blossom, wide flat crowns, red and gold leaves, or trees under 8 m." } }),
  tool("more_like_this", "Take a small step",
    "Change the live tree a little, another way at every call, as a new timeline step; revert_to_step goes back. May answer running: call it again with the same input.",
    { keep }),
  tool("go_further_out", "Go further out",
    "Go one step on from the live tree in a direction, past the known species, as a new timeline step. The reply gives the direction: pass it again, with the same keep, to go on the same way. Where the next step would be no tree or cannot be grown, it is walked back to the last one that stands and ended says why; leave direction out to go on another way. May answer running: call it again with the direction it gives.",
    { direction: { type: "integer", minimum: 0, maximum: 4294967295, description: "The direction an earlier step gave. Without it a new one is chosen." }, keep }),
  tool("claim_tree", "Claim the tree for the user",
    "Name the live tree and stand it in the public library on the shelf of trees people found. Only for a tree as it was found, and only when the user asked for it and gave the name. Claiming is the user's own act: where Studio has a human check nothing is claimed until they do it in the Studio tab and press Add to library; elsewhere the filled form opens first and confirm: true claims it. It cannot be taken back.",
    { name: text("What the user calls the tree, up to 80 characters."), finder: text("The name to show as its finder, up to 64. A nickname is fine; ask the user."),
      confirm: { type: "boolean", description: "Claim it now, once the user has seen the form." } },
    ["name", "finder"], { readOnlyHint: false, destructiveHint: false, idempotentHint: false, openWorldHint: true }),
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
    "Set the names the tree is published under; fields not sent stay as they are. Fills Studio's Add to library form.",
    { common_name: text("Up to 80 characters; required to publish."), scientific_name: text("Up to 120 characters."),
      tags: { type: "array", items: { type: "string" }, description: "Up to 12 tags of 32 characters." },
      author: text("The name to show as the tree's maker, up to 64; required to publish. A nickname is fine."),
      summary: text("Up to 512 characters.") }),
  tool("get_publish_payload", "Preview the library entry",
    "The exact Public Tree Library JSON this tree would publish as (the export), checked by the library's rules, and the fields or citations still missing.",
    {}, [], read),
  tool("publish_to_library", "Publish to the library",
    "Merge any names and research sent, check them, then publish. Without confirm, returns incomplete_draft when required fields or citations are missing, or opens the filled Add to library form as a ready_to_publish preview when complete. Where Studio uses a human check it always returns awaiting_user_confirmation: nothing is published until the user does the check in the Studio tab and presses Add to library, so tell them that.",
    { common_name: text("Common name."), scientific_name: text("Scientific name."),
      tags: { type: "array", items: { type: "string" } }, author: text("Author handle."),
      notes: text("Research notes to append."), sources: { type: "array", items: { type: "string" }, description: "Reference URLs to add." },
      confirm: { type: "boolean", description: "Publish now where no human check is configured." } },
    [], { readOnlyHint: false, destructiveHint: false, idempotentHint: false, openWorldHint: true }),
  tool("try_parameters", "Try parameters at their ends",
    "Grow the live tree, off the page, with each named parameter alone at both its ends and at two values between, and report what each changed: whether the shape differs, whether it is still a tree at all, height, spread, trunk, leaves. With draw it also returns one picture of the tree as it is and with that parameter at each end, in the current view and camera, which takes the page for a moment. Adds no timeline step. Takes a while: it answers with status running and how far it is; call it again with the same paths until status is done.",
    { paths: { type: "array", items: { type: "string" }, minItems: 1, maxItems: 12, description: "Row paths from search_parameters." },
      draw: text("One of the paths, to see both its ends: the one that comes nearest.") }, ["paths"], read),
  tool("check_tree", "Find what differs and what to try",
    "An independent judge looks at three specimens of the live tree, whole and close, with their measurements, and names where they differ from the real plant or the description. Each severe fault comes with parameter moves worth trying (row, value now, value to try; none of them tried yet), or with the gap the engine seems to have and the open issue for it if there is one, or with neither when it is not known. A fault marked measured comes from the numbers and has moves only. It gives no verdict: the user decides whether a tree is good enough. The judge sees nothing of this conversation. Studio must stay visible while the pictures are drawn. Takes a few minutes: call it again with the same input until status is done. Needs a judge on the server; without one it returns the numbers and says so.",
    { kind: { type: "string", enum: ["real", "imaginary"], description: "A real species, or a tree somebody imagined." },
      description: text("For an imaginary tree: what it should be, in the user's words. Up to 2000 characters."),
      sizes: { type: "object", additionalProperties: false, description: "For a real species: sizes published sources give, in metres.",
        properties: Object.fromEntries(SIZES.map(key => [key, { type: "object", additionalProperties: false, required: ["source"], properties: {
          low: { type: "number", exclusiveMinimum: 0 }, high: { type: "number", exclusiveMinimum: 0 },
          source: text("Where it is published, with the words it uses. Never invented.") } }])) },
      photographs: { type: "array", maxItems: PHOTOGRAPHS_MAX, description: "Photographs of the real plant, best at the age shown: the whole plant, its leaves or flowers, its trunk.",
        items: { type: "object", additionalProperties: false, required: ["url", "shows"], properties: {
          url: text("The picture file itself, on upload.wikimedia.org or iNaturalist's open data."), shows: text("The part, and the plant's age or size if known.") } } } },
    ["kind"], { ...read, openWorldHint: true }),
  tool("file_engine_gap", "Report what the engine cannot do",
    "For a fault no parameter mends. Checks the proof from try_parameters on the tree as it stands and answers engine_change, defect (a parameter that should act and does not) or not_known with what is missing. With an engine change it returns the text of a public GitHub issue and a code; after the user agreed to that text, the same input with confirm: that code files it, or adds this tree to the issue that has the gap already. The issue holds the tree and its values, never the session code or anything about the user.",
    { title: text("The missing ability in a few words, without the species."),
      fault: text("What is wrong with the tree, as one sees it beside the real plant or the description."),
      severity: { type: "string", enum: ["fatal", "major"], description: "How bad the fault is. A minor one is not filed." },
      rows: { type: "array", minItems: 1, maxItems: ROWS_MAX, description: "Every parameter that could plausibly do it, each tried with try_parameters, and at least the nearest one drawn.",
        items: { type: "object", additionalProperties: false, required: ["path", "why"], properties: { path: text("Row path."), why: text("Why no value of it reaches the tree."),
          awake: text("If it changes nothing and may be asleep: why it is awake here."), flat: text("If several values give one tree: why that is right."),
          seen: text("If it changes looks and not shape: what changed in the pictures.") } } },
      missing: text("What the engine lacks: the growth or the organ, not the look."),
      proposal: { type: "object", additionalProperties: false, required: ["row", "meaning", "unit", "low", "high"], description: "One continuous parameter that would do it, for every tree: a new one, or one that exists and stops too early, with a range that holds today's and reaches further.",
        properties: { row: text("A new path, e.g. /canopy/petioleTwist, or the path of the row that stops too early; that row is then among `rows` too."), meaning: text("What it does, naming no species."), unit: text("Its unit."),
          low: { type: "number", description: "For a new row 0 or less." }, high: { type: "number", description: "For a new row above 0; at 0 every tree is as today." } } },
      cause: text("The cause in the plant's development."), organ: text("Which organ the engine has comes nearest, and why it does not do."),
      seeds: text("How trees of different seeds would differ."), acceptance: text("A test that fails today and passes once it is built."),
      values: { type: "boolean", description: "false leaves the tree's values and link out of the issue." },
      same_as: { type: "integer", minimum: 0, description: "The number of the open issue that is the same gap, or 0 for none of them, when asked." },
      confirm: text("The code returned with the text, once the user has read it and wants it filed.") },
    ["title", "fault", "severity", "rows", "missing", "proposal", "cause", "organ", "seeds", "acceptance"],
    { readOnlyHint: false, destructiveHint: false, idempotentHint: true, openWorldHint: true }),
];
