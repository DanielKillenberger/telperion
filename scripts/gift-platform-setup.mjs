#!/usr/bin/env node
// Redirect stdout to a private file outside the checkout. It contains both
// bearer tokens. The broker receives only SHA-256 digests of the full tokens.
import { createHash, randomBytes } from "node:crypto";
import { fileURLToPath } from "node:url";

const desk = "desk_telperion_gift";
const partner = "pk_" + randomBytes(32).toString("base64url");
const runner = "rt_" + randomBytes(32).toString("base64url");
const digest = token => createHash("sha256").update(token).digest("hex");
const desks = [{
  desk,
  credentials: {
    partner_caller_hashes: [digest(partner)],
    runner_hashes: [digest(runner)],
  },
  peer_join_timeout_sec: 600,
  session_ttl_sec: 1800,
}];

const handler = fileURLToPath(new URL("./gift-turn-handler.mjs", import.meta.url));
// The runner splits --harness-cmd on whitespace without invoking a shell.
if (/\s/.test(handler)) {
  process.stderr.write("Run setup from a checkout without whitespace in its path.\n");
  process.exit(1);
}
const command = "'node " + handler.replaceAll("'", "'\\''") + "'";
const flags = `--no-console-transcripts --desk "$CHNL_PLATFORM_DESK" --broker https://platform.chnl.dev --harness-cmd ${command}`;

process.stdout.write(`# Private setup. Keep shell tracing off. Source this file without exporting it.
# Broker .dev.vars (merge this desk into any existing DESKS_CONFIG_JSON)
DESKS_CONFIG_JSON='${JSON.stringify(desks)}'

# Telperion Pages .dev.vars
CHNL_PLATFORM_DESK=${desk}
CHNL_PLATFORM_TOKEN=${partner}

# Runner host only. Add --codex-home /absolute/dedicated/home inside --harness-cmd before launch.
RUNNER_TOKEN=${runner}
# RUNNER_TOKEN="$RUNNER_TOKEN" chnl-desk-runner ${flags}
# RUNNER_TOKEN="$RUNNER_TOKEN" node "$CHNL_PLATFORM_DIR/packages/runner/dist/cli.js" ${flags}
`);
