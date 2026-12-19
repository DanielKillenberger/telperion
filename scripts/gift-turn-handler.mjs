#!/usr/bin/env node
// One chnl-desk-runner harness invocation per batch. No working-directory
// dependencies, credentials, conversation files or access to the gift API.
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

// Pages uses extensionless TypeScript imports. Bundle the trusted checkout
// in memory with Vite's esbuild, independently of the runner's cwd.
async function designer() {
  const { outputFiles } = await build({
    absWorkingDir: fileURLToPath(new URL("../", import.meta.url)),
    stdin: {
      resolveDir: fileURLToPath(new URL("../library/", import.meta.url)),
      contents: `
        export { designFromWords, wordsReply } from "./gift-words";
        export { applyDesign, DEFAULT_SPECIES, speciesId } from "./gift-rows";
      `,
    },
    bundle: true, platform: "node", format: "esm", write: false, logLevel: "silent",
  });
  return import("data:text/javascript;base64," + Buffer.from(outputFiles[0].contents).toString("base64"));
}

async function update(request) {
  const { applyDesign, DEFAULT_SPECIES, speciesId, designFromWords, wordsReply } = await designer();
  const species = speciesId(request.species) ?? DEFAULT_SPECIES;
  // Reconstruct current values through Pages' own allowlist and windows.
  // Never trust the bounds or path descriptions supplied by a peer.
  const rows = Array.isArray(request.rows) ? request.rows.filter(row => typeof row?.path === "string") : [];
  const seed = Number.isInteger(request.seed) && request.seed >= 0 && request.seed <= 0xffffffff ? request.seed : 1;
  const current = { species, family: null, seed };
  if (request.species || rows.length || request.age != null) {
    current.family = applyDesign({ age: request.age, rows }, current).family;
  }
  const design = designFromWords(request.words, current);
  return {
    type: "gift_design_update", requestId: request.requestId,
    ...design, ...wordsReply(design.species, design.rows.length),
  };
}

async function decide(messages) {
  // Only one reply fits a harness decision. Answer the most recent request
  // in this batch, never an old prompt from the runner's cumulative history.
  for (const message of messages.reverse()) {
    let request;
    try { request = JSON.parse(message?.text); } catch { continue; }
    if (request?.type === "gift_session_done") {
      return { finish: {
        outcome: "resolved", symptom: "gift_planted", summary: "The recipient planted their gift tree.",
      } };
    }
    if (request?.type === "gift_design_request" && typeof request.requestId === "string"
        && typeof request.words === "string" && request.words.trim()) {
      return { reply: JSON.stringify(await update(request)) };
    }
  }
  return {};
}

try {
  const chunks = [];
  for await (const chunk of process.stdin) chunks.push(chunk);
  const context = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  process.stdout.write(JSON.stringify(await decide(Array.isArray(context.incoming_messages) ? context.incoming_messages : [])));
} catch {
  // Neither the turn nor a parser exception containing it belongs in logs.
  process.stderr.write("Could not process gift turn.\n");
  process.exitCode = 1;
}
