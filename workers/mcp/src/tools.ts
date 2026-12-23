/* The tools an AI client sees: one per action a person takes in Studio to fit
 * a species and publish it. Every tool but a session-less list_presets runs
 * in the user's tab, which validates with Studio's own rules. */

import { SHOTS } from "../../../apps/studio/fit/camera";

export const INSTRUCTIONS = `Telperion grows trees botanically in the user's browser. The user opens Tree Studio, starts a live session in the AI Fit tab and gives you a code like K7M4-Q2P9; pass it as session_code to every tool.

On a connection or setup message without a fitting request: call only get_studio_state to verify the session code, confirm you are connected in one short sentence, and wait for the user's next message. Make no edits, camera moves, captures, preset changes, or publish previews until the user asks.

Once the user asks to fit or inspect a tree:
1. Call get_studio_state and capture_view to look. Find rows with search_parameters: a few words for what the row does (e.g. "peeling bark", "weeping droop", "buttress root", "leaf translucency"), optionally a group, changed_only or active_only; it returns the best rows with value, bounds, unit and meaning in one call. Never guess a path, and do not page through get_parameters to find rows: it is for reading a whole group or the whole table.
2. Keep the currently open tree unless the user asks for another species or base. select_preset replaces the live tree with that preset's default age and seed (resetting edits, though revert_to_step can return to any prior step); set_tree_basics changes age or seed. select_preset keeps the draft names and research of the tree before it (see carried_over_draft in its reply): when switching to a new species, call set_tree_metadata straight away with the new common_name and scientific_name, and replace or remove research that belonged to the old one (add_research with replace, remove_research).
3. Change a few rows at a time with apply_patch and inspect with capture_view before the next change. revert_to_step undoes.
4. Record sources with add_research (notes, http(s) URLs, per-row citations). Rows under /traits/wood/ need a citation from a real source the user gave; never invent one.
5. Raise /bloom/flowering to flower naturally and /bloom/axillaryShare to develop clusters in distal leaf axils. When /supernatural/enabled is true, explicit /supernatural/flowering/age0..age14 overrides take precedence even at zero. /bloom/lateralFlowering flowers the side buds along young shoots (cherries), and /bloom/oldWoodFlowering recruits older buds; both act independently of the tips. Check metrics.floret_instances and metrics.flowering, and inspect blossoms with capture_view({ camera: "closeup_crown" }).
6. set_tree_metadata sets the specimen's Public Library draft metadata (it does not create an official built-in preset); name the specimen as soon as its species is known (step 2). When the user wants to publish, look at get_studio_state's metadata: author and licence are already there when the user has published from this browser before, and the licence is CC BY 4.0 (anyone may use the tree if they name its maker) unless they choose another. A preset or library tree whose shape nobody changed is refused; change it first. Ask only for what publish.missing_fields names, then call publish_to_library. Where Studio has a human check, the tree is NOT published by that call: tell the user to go to the Studio tab in their browser, do the human check in the open form and press Add to library.
7. Engine gaps: if a requested species or tree form genuinely cannot be reached by any parameter combination, do not silently settle for a poor approximation or file an unsubstantiated complaint. Follow the report-engine-gap MCP prompt (fetch it with prompts/get; it is a prompt, not a tool: audit search_parameters and get_parameters, run at least one concrete boundary experiment with apply_patch + capture_view + get_studio_state, prove why it is structurally unreachable, and propose a continuous dormant-at-0 tree-space capability), then call the draft_engine_gap_issue tool with tools/call (passing session_code when live), show the full draft to the user, and require explicit confirmation before filing.`;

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
      author: text("The name to show as the tree's maker, up to 64; required to publish. A nickname is fine."), licence: text("CC BY 4.0 unless the user chooses another."),
      summary: text("Up to 512 characters.") }),
  tool("get_publish_payload", "Preview the library entry",
    "The exact Public Tree Library JSON this tree would publish as (the export), checked by the library's rules, and the fields or citations still missing.",
    {}, [], read),
  tool("publish_to_library", "Publish to the library",
    "Merge any names and research sent, check them, then publish. Without confirm, returns incomplete_draft when required fields or citations are missing, or opens the filled Add to library form as a ready_to_publish preview when complete. Where Studio uses a human check it always returns awaiting_user_confirmation: nothing is published until the user does the check in the Studio tab and presses Add to library, so tell them that.",
    { common_name: text("Common name."), scientific_name: text("Scientific name."),
      tags: { type: "array", items: { type: "string" } }, author: text("Author handle."), licence: text("Licence."),
      notes: text("Research notes to append."), sources: { type: "array", items: { type: "string" }, description: "Reference URLs to add." },
      confirm: { type: "boolean", description: "Publish now where no human check is configured." } },
    [], { readOnlyHint: false, destructiveHint: false, idempotentHint: false, openWorldHint: true }),
  { name: "draft_engine_gap_issue", title: "Draft an engine-gap GitHub issue",
    description: "Zero-side-effect proof-enforcing drafter for a missing Telperion engine capability: the callable tool that follows the report-engine-gap MCP prompt (prompts/get). Refuses unproven drafts; validates audited parameters, concrete boundary experiments, structural proof, and a continuous dormant-at-0 tree-space proposal, optionally enriches with live get_studio_state when session_code is provided, and returns standardized Markdown, a 1-click GitHub new-issue URL, and a shell-safe gh CLI command. Never posts an issue; always show the full draft and get explicit user approval before filing.",
    inputSchema: {
      type: "object",
      required: ["target_species", "missing_capability", "dials_checked", "boundary_attempts", "why_unreachable", "proposed_continuous_fix"],
      properties: {
        target_species: text("Target species or tree form that could not be reached, e.g. 'Weeping willow (Salix babylonica)'."),
        missing_capability: text("Short summary of the missing core engine capability."),
        dials_checked: {
          type: "array", minItems: 1,
          description: "Non-empty audit of relevant get_parameters rows checked before claiming a gap.",
          items: {
            type: "object",
            required: ["path", "bounds_or_behavior", "why_insufficient"],
            properties: {
              path: text("Parameter path from get_parameters."),
              bounds_or_behavior: text("Observed bounds, unit, or dormancy behaviour."),
              why_insufficient: text("Why this parameter cannot reach the requested species or form."),
            },
          },
        },
        boundary_attempts: {
          type: "array", minItems: 1,
          description: "Non-empty record of concrete boundary/extreme experiments run in live Studio (apply_patch + capture_view + get_studio_state).",
          items: {
            type: "object",
            required: ["preset", "age", "seed", "patch", "observed_result"],
            properties: {
              preset: text("Starting preset slug or tree name."),
              age: { type: "integer", minimum: 1, description: "Tested age in whole years." },
              seed: { type: "integer", minimum: 0, maximum: 4294967295, description: "Tested specimen seed." },
              patch: { type: "object", additionalProperties: { type: ["number", "boolean", "null"] },
                description: "Non-empty map of tested parameter paths to extreme/boundary values." },
              observed_result: text("Measured metrics (height, bounds, foliage/floret counts) and visual observations."),
            },
          },
        },
        why_unreachable: text("Concrete structural, geometric, or botanical proof of why no valid parameter combination can reach the target."),
        proposed_continuous_fix: text("Proposed continuous tree-space mechanism (dormant at 0, zero species switches/fallbacks) and verifiable acceptance check."),
        references: {
          type: "array",
          description: "Optional botanical or architectural references supporting the gap and proposed fix.",
          items: {
            type: "object",
            required: ["title"],
            properties: {
              title: text("Reference title or citation."),
              url: text("Optional http(s) reference URL."),
              excerpt: text("Optional brief relevant excerpt or measurement."),
            },
          },
        },
        session_code: { type: "string", description: "Optional live Studio session code (e.g. K7M4-Q2P9) to attach a live get_studio_state snapshot; falls back gracefully if offline." },
      },
    },
    annotations: read },
];
