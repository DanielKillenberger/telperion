import { describe, expect, it } from "vitest";
import { OPENING_PARAMS } from "@telperion/render/params";
import type { LiveTool } from "../../../workers/mcp/src/protocol";
import { aim, pose } from "./camera";
import { addResearch, EMPTY, missing, removeResearch, setMetadata } from "./draft";
import { run, type Host } from "./mcp-tools";
import { fakeStudio } from "./testing";

const go = async (host: Host, tool: LiveTool, args: Record<string, unknown> = {}) =>
  (await run(host, tool, args)).result as Record<string, any>;
const refusal = (host: Host, tool: LiveTool, args: Record<string, unknown> = {}) =>
  run(host, tool, args).then(() => "", (error: Error) => error.message);
/** Changes the tree's shape, so it is the person's own. */
const own = (host: Parameters<typeof run>[0]) => go(host, "apply_patch", { set: { "/traits/form/shootMaxM": 1 }, note: "shape" });
const wood = "/traits/wood/rhoDry";

describe("Draft", () => {
  it("appends and replaces research under the library's own rules", () => {
    let draft = addResearch(EMPTY, { notes: "Hedgerow beech", sources: ["https://example.org/a"] });
    draft = addResearch(draft, { notes: "Measured 2024", sources: ["https://example.org/a", "https://example.org/b"],
      citations: { [wood]: "Wood Handbook" } });
    expect(draft).toMatchObject({ notes: "Hedgerow beech\n\nMeasured 2024", sources: ["https://example.org/a", "https://example.org/b"],
      citations: { [wood]: "Wood Handbook" } });
    expect(addResearch(draft, { sources: ["https://example.org/c"], replace: true })).toMatchObject({ notes: "", sources: ["https://example.org/c"], citations: {} });
    expect(() => addResearch(draft, { sources: ["ftp://example.org"] })).toThrow("invalid-research · Invalid reference URL");
    expect(() => addResearch(draft, { citations: { "/traits/nope": "x" } })).toThrow("invalid-research · Unknown citation row /traits/nope");
    expect(() => addResearch(draft, { citations: { "/material/plateElongation": "x" } })).toThrow("is now /material/plateStretch");
    expect(() => addResearch(draft, { notes: "x".repeat(5000) })).toThrow("invalid-research · Invalid notes");
    expect(() => addResearch(draft, { sources: "https://example.org" })).toThrow("bad-argument · sources");
    expect(() => addResearch(draft, {})).toThrow("empty-research");
    const less = removeResearch(draft, { url: "https://example.org/a", citation_path: wood });
    expect(less).toMatchObject({ sources: ["https://example.org/b"], citations: {}, notes: draft.notes });
    expect(removeResearch(draft, { clear_notes: true }).notes).toBe("");
    expect(() => removeResearch(draft, { url: "https://nowhere.example" })).toThrow("not-attached");
  });

  it("holds names to the library's limits and lists what publishing still needs", () => {
    const named = setMetadata(EMPTY, { common_name: " European beech ", tags: ["Beech", "beech", "Hedge"] });
    expect(named).toMatchObject({ common_name: "European beech", tags: ["beech", "hedge"] });
    expect(() => setMetadata(named, { author: "a".repeat(65) })).toThrow("invalid-metadata · Invalid author");
    expect(() => setMetadata(named, { tags: "oak" })).toThrow("bad-argument · tags");
    expect(missing(OPENING_PARAMS, named, {})).toEqual(["author"]);
    const cut = { ...OPENING_PARAMS, family: { ...OPENING_PARAMS.family, traits: { ...OPENING_PARAMS.family.traits,
      wood: { ...OPENING_PARAMS.family.traits.wood, rhoDry: 600 } } } };
    expect(missing(cut, named, {})).toContain("citation " + wood);
    expect(missing(cut, named, { [wood]: "Wood Handbook" })).not.toContain("citation " + wood);
  });
});

describe("Camera", () => {
  const framed = { target: [0, 6, 0] as const, yaw: 0, elevation: 0.3, distance: 20, closest: 1.25, furthest: 160 };
  const bounds = { min: [-3, 0, -3] as const, max: [3, 12, 3] as const };
  it("turns named shots round the framed pose and refuses angles outside the stage's limits", () => {
    expect(aim(framed, "side", bounds).yaw).toBeCloseTo(Math.PI / 2);
    expect(aim(framed, "back", bounds).yaw).toBeCloseTo(Math.PI);
    expect(aim(framed, "closeup_bark", bounds)).toMatchObject({ target: [0, 1.3, 0], distance: 2.4 });
    expect(aim(framed, { yaw: 90, pitch: 45, distance: 30 }, bounds)).toMatchObject({ distance: 30 });
    expect(() => aim(framed, "under", bounds)).toThrow("bad-camera");
    expect(() => aim(framed, { pitch: 95 }, bounds)).toThrow("bad-camera · pitch is 1…89 degrees");
    expect(() => aim(framed, { distance: 500 }, bounds)).toThrow("bad-camera · distance is 1.25…160 m in this view");
    expect(() => aim(framed, { roll: 3 }, bounds)).toThrow("bad-camera · unknown field roll");
    // The advertised range rounds inward, so both of its ends are accepted.
    const odd = { ...framed, closest: 1.254, furthest: 160.009 };
    const [near, far] = pose(odd)!.distance_range;
    expect([near, far]).toEqual([1.26, 160]);
    for (const distance of [near, far]) expect(aim(odd, { distance }, bounds).distance).toBe(distance);
  });
});

describe("MCP tools", () => {
  it("reports natural flowering unless an enabled age overrides it", async () => {
    const { host } = fakeStudio();
    const patch = (set: Record<string, number | boolean>) =>
      go(host, "apply_patch", { set, note: "flowering" });
    const natural = await patch({ "/supernatural/enabled": false, "/bloom/flowering": 0.42, "/bloom/axillaryShare": 1 });
    expect(natural.metrics.flowering).toMatchObject({
      enabled: true, max_share: 0.42, active_paths: ["/bloom/flowering"],
    });
    const off = await patch({ "/supernatural/enabled": true, "/supernatural/flowering/age2": 0 });
    expect(off.metrics.flowering.enabled).toBe(false);
  });
  it("reads state, presets, parameters in pages and the timeline", async () => {
    const { host } = fakeStudio();
    const state = await go(host, "get_studio_state");
    expect(state).toMatchObject({
      tree: { name: "European beech", draft_name: null, base_preset: "european-beech", base_name: "European beech", preset: "european-beech", changed_rows: 0 },
      age: 40, step: 0, view: "whole",
      camera: { distance: 20 }, scene: { sunElevation: 30 },
      metrics: { height_m: 12.5, foliage_instances: 1200, floret_instances: 0, flowering: { enabled: false, floret_instances: 0 } },
      publish: { ready: false, missing_fields: ["common_name", "author"], human_check: false },
    });
    expect(state.metrics.flowering.hint).toContain("/bloom/flowering");
    const presets = await go(host, "list_presets", { query: "birch", include_community: true });
    expect(presets.presets.map((p: { id: string }) => p.id)).toEqual(["silver-birch"]);
    expect(presets.community).toEqual([{ id: "hedge-oak-1", name: "Hedge oak", author: "ada", tier: "community", query: "birch" }]);
    expect((await go(fakeStudio({ offline: true }).host, "list_presets", { include_community: true })).community.status).toBe("offline");
    const first = await go(host, "get_parameters");
    expect(first).toMatchObject({ offset: 0, next_offset: 60 });
    expect(first.rows).toHaveLength(60);
    const woodRows = await go(host, "get_parameters", { filter: "/traits/wood/" });
    expect(woodRows.rows.every((r: { citation_required?: boolean }) => r.citation_required)).toBe(true);
    expect(woodRows.next_offset).toBeNull();
    expect(await refusal(host, "get_parameters", { offset: -1 })).toBe("bad-argument · offset");
    expect(first.groups.map((g: { name: string }) => g.name).sort())
      .toEqual(["advanced", "bark", "branching", "flowers", "form", "leaves", "size", "supernatural"]);
    expect(first.groups.reduce((sum: number, g: { count: number }) => sum + g.count, 0)).toBe(first.total);
    expect((await go(host, "get_parameters", { offset: 60 })).groups).toBeUndefined();
    expect(woodRows.groups).toBeUndefined();
    expect(await refusal(host, "get_parameters", { filter: "x".repeat(201) })).toBe("bad-argument · filter");
    expect((await go(host, "get_timeline")).steps).toEqual([{ step: 0, parent: null, note: "Starting tree", changed: {}, citations: {} }]);
  });

  it("searches parameters by words, group, edits and dormancy in one call", async () => {
    const { host } = fakeStudio();
    const found = await go(host, "search_parameters", { query: "wood density" });
    expect(Object.keys(found)).toEqual(["total_matches", "returned", "groups", "rows"]);
    expect(found.returned).toBe(Math.min(25, found.total_matches));
    expect(found.groups.reduce((sum: number, g: { count: number }) => sum + g.count, 0)).toBe(found.total_matches);
    const [listed] = (await go(host, "get_parameters", { filter: wood })).rows;
    const { score, ...row } = found.rows.find((r: { path: string }) => r.path === wood);
    expect(row).toEqual(listed);
    expect(row.citation_required).toBe(true);
    expect(score).toBeGreaterThan(0);

    // The opening tree is the beech at seed 1, not the preset's own seed.
    const paths = async (args: object) => (await go(host, "search_parameters", args)).rows.map((r: { path: string }) => r.path);
    for (const path of [
      "/traits/form/basalBudRelease", "/traits/form/basalDecumbency",
      "/canopy/axillaryFlush", "/canopy/apicalTuft", "/canopy/basalShedding",
      "/canopy/caulineStemShare", "/canopy/leafSplay", "/traits/form/shootOrthotropy",
      "/bloom/flowering", "/bloom/axillaryShare",
    ]) expect(await paths({ query: path })).toContain(path);
    expect(await paths({ changed_only: true })).toEqual(["/skeleton/seed"]);
    await go(host, "select_preset", { id: "european-beech" });
    expect(await paths({ changed_only: true })).toEqual([]);
    await go(host, "set_tree_basics", { seed: 7 });
    expect(await paths({ changed_only: true })).toEqual(["/skeleton/seed"]);
    await go(host, "set_tree_basics", { age: 31 });
    expect(await paths({ changed_only: true })).toEqual(["/age", "/skeleton/seed"]);
    await go(host, "select_preset", { id: "european-beech" });
    await go(host, "apply_patch", { set: { "/traits/form/twigDroopHi": 0.5, [wood]: 600 }, source: "Wood Handbook" });
    const edited = await go(host, "search_parameters", { changed_only: true });
    expect(edited.rows.map((r: { path: string }) => r.path).sort()).toEqual(["/traits/form/twigDroopHi", wood]);
    expect(edited.rows[0].score).toBeUndefined();
    expect((await go(host, "search_parameters", { query: "droop", changed_only: true, group: "Branching" })).rows)
      .toMatchObject([{ path: "/traits/form/twigDroopHi", value: 0.5 }]);

    const all = await go(host, "search_parameters", { group: "supernatural", limit: 60 });
    const awake = await go(host, "search_parameters", { group: "supernatural", limit: 60, active_only: true });
    expect(all.returned).toBe(60);
    expect(awake.total_matches).toBeLessThan(all.total_matches);
    expect(awake.rows.map((r: { path: string }) => r.path)).toContain("/supernatural/enabled");
    await go(host, "apply_patch", { set: { "/supernatural/enabled": true } });
    expect((await go(host, "search_parameters", { group: "supernatural", active_only: true })).total_matches).toBeGreaterThan(awake.total_matches);

    for (const [args, said] of [
      [{ query: 7 }, "bad-argument · query is text of at most 200 characters"],
      [{ query: "x".repeat(201) }, "bad-argument · query is text of at most 200 characters"],
      [{ query: Array.from({ length: 13 }, (_, i) => "word" + i).join(" ") }, "bad-argument · query has at most 12 words"],
      [{ query: Array.from({ length: 13 }, () => "bark").join(" ") }, "bad-argument · query has at most 12 words"],
      [{ query: "?!…" }, "bad-argument · query has no letters or digits"],
      [{ query: "  " }, "bad-argument · query has no letters or digits"],
      [{ query: "" }, "bad-argument · query has no letters or digits"],
      [{ changed_only: true, active_only: 1 }, "bad-argument · active_only is true or false"],
      [{ limit: 0 }, "bad-argument · limit is a whole number from 1 to 60"],
      [{ limit: 61 }, "bad-argument · limit is a whole number from 1 to 60"],
      [{ limit: 2.5 }, "bad-argument · limit is a whole number from 1 to 60"],
      [{ group: "roots" }, "bad-argument · group is one of size, advanced, supernatural, leaves, bark, form, flowers, branching"],
      [{ group: 3 }, "bad-argument · group is one of size, advanced, supernatural, leaves, bark, form, flowers, branching"],
      [{ changed_only: "yes" }, "bad-argument · changed_only is true or false"],
      [{ active_only: 1 }, "bad-argument · active_only is true or false"],
      [{ filter: "bark" }, "bad-argument · unknown field filter; use query, group, changed_only, active_only, limit"],
      [{ __proto__: null, constructor: "x" }, "bad-argument · unknown field constructor; use query, group, changed_only, active_only, limit"],
    ] as const) expect(await refusal(host, "search_parameters", args)).toBe(said);
  });

  it("selects trees, sets basics and patches with shared or per-row citations", async () => {
    const { host, log, steps } = fakeStudio();
    expect(await go(host, "select_preset", { id: "norway-spruce" })).toMatchObject({
      step: 1,
      tree: { preset: "norway-spruce", base_preset: "norway-spruce", draft_name: null },
      age: expect.any(Number),
      seed: expect.any(Number),
      carried_over_draft: { has_metadata: false, has_research: false, sources_count: 0 },
    });
    // Preset switching reports carried-over metadata/research and flowering metrics on flowering presets.
    await go(host, "set_tree_metadata", { common_name: "Yoshino cherry" });
    await go(host, "add_research", { notes: "Cherry notes", sources: ["https://example.org/cherry"] });
    const laurelin = await go(host, "select_preset", { id: "laurelin" });
    expect(laurelin).toMatchObject({
      tree: { draft_name: "Yoshino cherry", base_preset: "laurelin", base_name: "Laurelin" },
      carried_over_draft: { has_metadata: true, has_research: true, sources_count: 1 },
      metrics: {
        floret_instances: 420,
        flowering: { enabled: true, floret_instances: 420, active_paths: ["/supernatural/flowering/age14"] },
      },
    });
    expect(laurelin.metrics.flowering.hint).toBeUndefined();
    // Disabling /supernatural/enabled on a flowering preset omits dormant shares from active_paths and max_share.
    const disabledBloom = await go(host, "apply_patch", { set: { "/supernatural/enabled": false }, note: "disable bloom" });
    expect(disabledBloom.metrics.flowering).toMatchObject({ enabled: false, floret_instances: 0 });
    expect(disabledBloom.metrics.flowering.active_paths).toBeUndefined();
    expect(disabledBloom.metrics.flowering.max_share).toBeUndefined();
    // Small positive flowering shares preserve precision instead of rounding to 0.
    const smallShare = await go(host, "apply_patch", {
      set: { "/supernatural/enabled": true, "/supernatural/flowering/age14": null, "/supernatural/flowering/age12": 0.001 },
      note: "tiny bloom share",
    });
    expect(smallShare.metrics.flowering).toMatchObject({
      enabled: true,
      max_share: 0.001,
      active_paths: ["/supernatural/flowering/age12"],
    });
    const afterCherry = await go(host, "select_preset", { id: "norway-spruce" });
    expect(afterCherry.step).toBe(5);
    expect(await refusal(host, "select_preset", { id: "../x" })).toMatch(/^bad-id/);
    expect(await refusal(host, "select_preset", { id: "baobab" })).toBe("This library tree is unavailable.");
    expect(await go(host, "set_tree_basics", { age: 30, seed: 7 })).toMatchObject({ step: 6, age: 30, seed: 7 });
    expect(log.reframes).toBe(4);
    await go(host, "set_tree_basics", { seed: 8 });
    expect(log.reframes).toBe(5);
    expect((await run(host, "set_tree_basics", { age: 31 })).image).toBe(true);
    for (const [args, error] of [[{}, "empty-basics"], [{ age: 0 }, "bad-age"], [{ age: 2.5 }, "bad-age"], [{ seed: -1 }, "bad-seed"]] as const) {
      expect(await refusal(host, "set_tree_basics", args)).toMatch(new RegExp("^" + error));
    }
    const shoot = "/traits/form/shootMaxM";
    expect(await refusal(host, "apply_patch", { set: { [wood]: 600 } })).toBe("unsourced · " + wood);
    await go(host, "apply_patch", { set: { [wood]: 600, [shoot]: 1 }, source: "Wood Handbook, table 5-3a", note: "denser" });
    await go(host, "apply_patch", { set: { [shoot]: 1.2 }, citations: { [shoot]: "Field notes, plot 4" } });
    const timeline = (await go(host, "get_timeline")).steps;
    expect(timeline.at(-2)).toMatchObject({ note: "AI · denser", citations: { [wood]: "Wood Handbook, table 5-3a" } });
    expect(timeline.at(-1)).toMatchObject({ note: "AI · edit", citations: { [wood]: "Wood Handbook, table 5-3a", [shoot]: "Field notes, plot 4" } });
    expect((await run(host, "apply_patch", { set: { [shoot]: 1.1 } })).image).toBe(true);
    expect((await go(host, "get_studio_state")).tree.changed_rows).toBe(3);
    expect(await refusal(host, "apply_patch", { set: { [shoot]: 1 }, citations: { [shoot]: "" } })).toMatch(/^invalid-research · Invalid citation/);
    // A shared source is held to the same library limit, so it cannot leave the tree unpublishable.
    const head = steps.length;
    expect(await refusal(host, "apply_patch", { set: { [wood]: 600 }, source: "x".repeat(513) })).toMatch(/^invalid-research · Invalid citation/);
    expect(steps).toHaveLength(head);
    const reverted = await run(host, "revert_to_step", { step: 0 });
    expect(reverted).toMatchObject({ result: { step: 0 }, image: true });
  });

  it("moves the view, camera and scene without touching the timeline", async () => {
    const { host, steps, log, scene } = fakeStudio();
    expect(await go(host, "set_view", { view: "bare", camera: "side" })).toMatchObject({ view: "bare", camera: { yaw: 112.92 } });
    expect(log.frames).toBe(1);
    expect(await go(host, "set_view", { camera: { pitch: 60, distance: 40 } })).toMatchObject({ camera: { pitch: 60, distance: 40 } });
    expect(await refusal(host, "set_view", { view: "roots" })).toMatch(/^bad-view/);
    // A refused camera leaves the view and the orbit where they were.
    const before = host.camera();
    for (const camera of ["under", { pitch: 95 }, { distance: 20 }]) {
      expect(await refusal(host, "set_view", { view: "leaf", camera })).toMatch(/^bad-camera/);
      expect([host.view(), host.camera()]).toEqual(["bare", before]);
    }
    // A distance is judged in the view it lands in: one leaf's range, not the tree's.
    expect(await refusal(host, "set_view", { view: "leaf", camera: { distance: 20 } })).toBe("bad-camera · distance is 0.05…2 m in this view");
    expect(await go(host, "set_view", { view: "leaf", camera: { distance: 0.5 } })).toMatchObject({ view: "leaf", camera: { distance: 0.5 } });
    expect((await run(host, "set_view", { view: "whole" })).image).toBe(true);
    await go(host, "set_scene", { wind: 0.4, sun_elevation: 12, sun_color: [4, 3, 2] });
    expect(scene).toMatchObject({ windStrength: 0.4, sunElevation: 12, sunRed: 4, sunGreen: 3, sunBlue: 2 });
    expect(await refusal(host, "set_scene", { exposure: 2 })).toMatch(/^bad-scene · Unknown field exposure/);
    expect(await refusal(host, "set_scene", { sun_color: [1, 2] })).toBe("bad-scene · sun_color is [red, green, blue]");
    expect(await refusal(host, "set_scene", { wind: 3 })).toBe("bad-scene · windStrength is out of range");
    expect((await run(host, "capture_view", { camera: "top" })).image).toBe(true);
    expect(steps).toHaveLength(1);
  });

  it("names the specimen, previews the library entry and publishes without a human check", async () => {
    const { host, log } = fakeStudio();
    // A built-in as it comes is not offered, however it is named.
    expect(await refusal(host, "publish_to_library", { common_name: "Mine", author: "ada" })).toMatch(/^unchanged · This is our European beech.*Change its shape/);
    expect((await go(host, "get_publish_payload")).unchanged).toMatch(/^This is our European beech/);
    host.setDraft({ ...host.draft(), common_name: "", author: "" });
    await own(host);
    // The preview is what the form sends: where the tree came from fills what nobody wrote.
    expect((await go(host, "get_publish_payload")).payload).toMatchObject({ scientific_name: "Fagus sylvatica", tags: ["european-beech"],
      provenance: { notes: "Started from European beech." } });
    await go(host, "add_research", { notes: "Hedgerow beech", sources: ["https://example.org/beech"] });
    expect((await go(host, "set_tree_metadata", { common_name: "Hedge beech", tags: ["beech"] })).publish.missing_fields).toEqual(["author"]);
    const preview = await go(host, "get_publish_payload");
    expect(preview).toMatchObject({ ready: false, missing_fields: ["author"], payload: { common_name: "Hedge beech", age: 40,
      seed: OPENING_PARAMS.seed, tags: ["beech"], provenance: { notes: "Hedgerow beech", sources: ["https://example.org/beech"], citations: {} } } });
    // Incomplete dry-run reports incomplete_draft and does NOT pop open the Publish dialog.
    const incomplete = await go(host, "publish_to_library");
    expect(incomplete).toMatchObject({ status: "incomplete_draft", missing_fields: ["author"] });
    expect(log.published).toBe(0);
    expect(await refusal(host, "publish_to_library", { confirm: true })).toBe("not-ready · Missing author");
    // Another licence than the library's is refused in a sentence, and nothing of the call is kept.
    for (const tool of ["set_tree_metadata", "publish_to_library"])
      expect(await refusal(host, tool, { author: "ada", licence: "CC BY 4.0", confirm: tool === "publish_to_library" || undefined }))
        .toBe("invalid-metadata · Every tree added to the library is free for anyone to use (CC0 1.0), so it cannot have another licence");
    expect([host.draft().author, log.published, log.sent]).toEqual(["", 0, []]);
    expect(await go(host, "publish_to_library", { author: "ada" })).toMatchObject({ status: "ready_to_publish", missing_fields: [], payload_summary: { licence: "CC0 1.0" } });
    expect(log.published).toBe(1);
    expect(await go(host, "publish_to_library", { confirm: true, sources: ["https://example.org/more"] }))
      .toEqual({ status: "published", id: "tree-1", url: "https://telperion.test/?tree=tree-1" });
    expect(log.sent[0]).toMatchObject({ common_name: "Hedge beech", author: "ada", sources: ["https://example.org/beech", "https://example.org/more"] });
    expect((await go(host, "get_studio_state")).publish.published).toEqual({ id: "tree-1", url: "https://telperion.test/?tree=tree-1" });
    const lost = fakeStudio({ offline: true }).host;
    await own(lost);
    expect(await go(lost, "publish_to_library", { common_name: "a", author: "b", confirm: true }))
      .toEqual({ status: "offline", error: "Publishing is offline." });
  });

  it("publishes one species after another in two calls each, as a timelapse does", async () => {
    const { host, log } = fakeStudio();
    for (const [i, id] of ["norway-spruce", "silver-birch", "scots-pine"].entries()) {
      await go(host, "select_preset", { id });
      await own(host);
      const reply = await go(host, "publish_to_library", { common_name: "Species " + i, author: "ada", licence: "CC0", confirm: true });
      expect(reply.status).toBe("published");
    }
    expect(log.sent.map((fields: { common_name: string }) => fields.common_name)).toEqual(["Species 0", "Species 1", "Species 2"]);
  });

  it("refuses a second publication, from either path, before reopening the form", async () => {
    for (const human of [false, true]) {
      const { host, log } = fakeStudio({ human });
      log.busy = true;
      expect(await refusal(host, "publish_to_library", { common_name: "a", author: "b", confirm: true })).toMatch(/^pending/);
      expect([log.published, log.sent]).toEqual([0, []]);
    }
  });

  it("leaves the human check to the person where Turnstile is on, and refuses incomplete dry-runs without popping the dialog", async () => {
    const { host, log } = fakeStudio({ human: true });
    await own(host);
    expect(await go(host, "publish_to_library", { common_name: "Hedge beech" })).toMatchObject({
      status: "incomplete_draft",
      missing_fields: ["author"],
    });
    expect(log.published).toBe(0);
    const reply = await go(host, "publish_to_library", { common_name: "Hedge beech", author: "ada", confirm: true });
    expect(reply).toMatchObject({ status: "awaiting_user_confirmation", missing_fields: [],
      prefilled: { common_name: "Hedge beech", author: "ada" } });
    expect(log.published).toBe(1);
    expect(log.sent).toEqual([]);
  });

  it("publishes from a hidden tab, and says why a tree was refused", async () => {
    const named = { common_name: "Hedge beech", author: "ada", confirm: true };
    const hidden = fakeStudio().host;
    await own(hidden);
    hidden.visible = () => false;
    expect(await go(hidden, "publish_to_library", named)).toMatchObject({ status: "published" });
    const failed = fakeStudio();
    await own(failed.host);
    failed.host.send = async () => { throw Error("Cannot encode a picture under 60 KiB in this browser."); };
    expect(await refusal(failed.host, "publish_to_library", named))
      .toBe("publish-refused · Cannot encode a picture under 60 KiB in this browser.");
  });
});
