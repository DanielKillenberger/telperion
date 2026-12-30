// A whole Library in memory: the migration on node:sqlite, a map for R2, and
// the Pages function called directly. Shared by the suites that publish.
import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";
import { onRequest } from "../../functions/api/[[path]]";
import { CATALOGUE } from "../../src/browser/presets.generated";
import { CORE_VERSION, PARAMETERS_REVISION } from "../../src/browser/parameters.generated";
import type { Env } from "../../library/publish";

export const image = Buffer.from("UklGRjgAAABXRUJQVlA4ICwAAADQAQCdASoCAAIAAgA0JaACdLoB+AADsAD+8Oj3/yC5YXXI1/5sCua5+agAAA==", "base64");
export const family = CATALOGUE[0].family;
export const data = {
  common_name: "Copper oak", scientific_name: "Quercus", author: "@alba", licence: "CC0",
  tags: ["oak"], summary: "", family, seed: family.skeleton.seed, age: family.age,
  core_version: CORE_VERSION, params_revision: PARAMETERS_REVISION, metrics: { height: 8 },
  provenance: { notes: "field", sources: ["https://example.org"], citations: { "/age": "2026" } },
};

export function local(options: Partial<Env> = {}) {
  const sql = new DatabaseSync(":memory:");
  for (const migration of ["0001_init", "0002_gifts", "0003_gift_visibility", "0004_reports"]) sql.exec(readFileSync(`migrations/${migration}.sql`, "utf8"));
  const objects = new Map<string, Uint8Array>();
  function prepare(query: string) {
    const stmt = sql.prepare(query);
    let values: (string | number)[] = [];
    return {
      bind(...args: typeof values) { values = args; return this; },
      execute() {
        const results = stmt.all(...values);
        return { results, meta: sql.prepare("SELECT changes() AS changes").get() };
      },
      async run() { return this.execute(); },
      async all() { return this.execute(); },
      async first() { return stmt.get(...values); },
    };
  }
  const env = {
    DB: { prepare, async batch(statements: ReturnType<typeof prepare>[]) {
      sql.exec("BEGIN");
      const results = statements.map(s => s.execute());
      sql.exec("COMMIT");
      return results;
    } },
    THUMBS: {
      async get(key: string) { return objects.has(key) ? { body: objects.get(key) } : null; },
      async put(key: string, bytes: Uint8Array) { objects.set(key, bytes); },
      async delete(key: string) { objects.delete(key); },
    },
    LOCAL_DEV: "true", ADMIN_TOKEN: "test-admin", ...options,
  } as unknown as Env;
  const call = (path: string, init?: RequestInit) => onRequest({ request: new Request("http://localhost/api/" + path, init), env });
  function post(input: unknown = data, photo = image, headers = {}) {
    const json = Buffer.from(JSON.stringify(input));
    return call("trees", { method: "POST", headers: { "X-Tree-Bytes": String(json.length), ...headers },
      body: Buffer.concat([json, photo]) });
  }
  return { post, call, objects, sql, env };
}
