// The documents the UE check loads: a custom cherry in the shapes Studio, the
// Library and `tune` export, written through the repository's own schema code.
import { writeFileSync } from "node:fs";
const [repo, out] = process.argv.slice(2);
const { CATALOGUE } = await import(repo + "/src/browser/presets.generated.ts");
const { CORE_VERSION, PARAMETERS_REVISION } = await import(repo + "/src/browser/parameters.generated.ts");
const { submission } = await import(repo + "/library/schema.ts");
const base = CATALOGUE.find(e => e.id === "yoshino-cherry").family;
const family = structuredClone(base);
family.age = 16;
family.skeleton.seed = 4000000007;
Object.assign(family.traits.form, { apicalControl: 0.31, lateralAngleTarget: 0.8 });
Object.assign(family.bloom, { florets: 3, petalLength: 0.021, petalWidth: 0.017 });
Object.assign(family.material, {
  bloomFrontRed: 0.78, bloomFrontGreen: 0.3, bloomFrontBlue: 0.45,
  bloomBackRed: 0.7, bloomBackGreen: 0.24, bloomBackBlue: 0.38,
  leafFrontRed: 0.16, leafFrontGreen: 0.075, leafFrontBlue: 0.03,
});
const tree = submission({
  family, seed: family.skeleton.seed, age: family.age, core_version: CORE_VERSION, params_revision: PARAMETERS_REVISION,
  common_name: "QA cherry", scientific_name: "", tags: ["qa"], author: "qa", licence: "CC0", summary: "",
  metrics: { buildMs: 1 }, provenance: { sources: [], notes: "", citations: {} },
});
const write = (name, value) => writeFileSync(`${out}/${name}`, JSON.stringify(value, null, 2));
write("qa-cherry.family.json", family);
write("qa-cherry.submission.json", tree);
const { family: _, tags, metrics, provenance, ...named } = tree;
write("qa-cherry.library-entry.json", { ...named, id: "qa", slug: "qa", tier: "community", status: "published",
  family_json: family, tags_json: tags, metrics_json: metrics, provenance_json: provenance,
  thumb_key: null, thumb_bytes: 0, created_at: 0, updated_at: 0 });
write("yoshino.family.json", base);
const bad = structuredClone(family);
bad.traits.form.apicalControll = 0.5;
write("misspelt.family.json", bad);
