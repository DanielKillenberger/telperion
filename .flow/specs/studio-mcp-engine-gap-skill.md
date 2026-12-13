---
id: studio-mcp-engine-gap-skill
title: Proof-of-unreachability engine-gap skill & MCP issue-drafting workflow
after: studio-remote-mcp-bridge-fixes
---

# Proof-of-unreachability engine-gap skill & MCP issue-drafting workflow

## Context
When an AI assistant (or human via Tree Studio's Remote MCP server or local `fit-tree` skill) attempts to fit a requested botanical species or tree form and discovers that **no parameter combination in the current Telperion tree space can reach it**, the session should not silently settle for a bad approximation or file an unsubstantiated complaint. Instead, the MCP server and repo skills should guide the assistant through a rigorous **Proof-of-Unreachability Protocol** and produce a structured, evidence-backed GitHub issue draft for `DanielKillenberger/telperion` explaining *why* the species cannot be reached and *what continuous tree-space capability* is needed to unlock it.

## Requirements
- **R1 — Repo skill (`report-engine-gap`):**
  - Add `.claude/skills/report-engine-gap/SKILL.md` (and link it from `.claude/skills/fit-tree/SKILL.md` and `docs/remote-mcp-deploy.md`) encoding the 5-step Proof-of-Unreachability Protocol:
    1. **Audit `get_dials`:** Inspect every relevant parameter path, bounds, units, and dormancy before claiming a gap.
    2. **Run boundary experiments:** Apply at least one concrete boundary/extreme patch in live Studio (`apply_patch` + `capture_view` + `get_studio_state`), capturing starting preset, age, seed, tested values, and measured metrics/visual observations.
    3. **Prove unreachability:** State the exact structural/geometric/botanical reason no dial combination can reach the target (distinguishing an engine gap from untuned dials).
    4. **Propose a continuous tree-space fix:** Follow `STRATEGY.md` / `docs/principles.md` — specify continuous botanical parameter(s) or pipeline mechanism (dormant at `0`, zero species switches or fallbacks) plus a verifiable acceptance test.
    5. **Draft & require human confirmation:** Never auto-post a GitHub issue; show the full draft to the user and file only after explicit confirmation (via `gh issue create` locally or the 1-click pre-filled GitHub URL remotely).
- **R2 — MCP `INSTRUCTIONS` & MCP Prompts (`prompts/list`, `prompts/get`):**
  - Advertise `prompts: { listChanged: false }` in `workers/mcp/src/mcp.ts` `initialize` capabilities.
  - Handle `prompts/list` and `prompts/get` for `report-engine-gap` (optional arguments: `target_species`, `observed_limitation`), serving the concise Proof-of-Unreachability workflow directly over MCP so remote clients with no local checkout receive the full skill automatically.
  - Update `INSTRUCTIONS` in `workers/mcp/src/tools.ts` with a crisp pointer to the `report-engine-gap` prompt and `draft_engine_gap_issue` tool whenever a target tree cannot be reached by any parameter combination.
- **R3 — Proof-enforcing MCP tool `draft_engine_gap_issue`:**
  - Add zero-side-effect tool `draft_engine_gap_issue` in `workers/mcp/src/tools.ts` / `mcp.ts` (so MCP clients that only surface tools — not MCP prompts — still get the full workflow).
  - Required structured proof fields:
    - `target_species` (non-empty string, e.g. `"Weeping willow (Salix babylonica)"`)
    - `missing_capability` (short summary of the missing engine capability)
    - `dials_checked` (non-empty array of `{ path, bounds_or_behavior, why_insufficient }`)
    - `boundary_attempts` (non-empty array of `{ preset, age, seed, patch, observed_result }`)
    - `why_unreachable` (concrete structural/geometric proof)
    - `proposed_continuous_fix` (continuous tree-space mechanism, dormant-at-0 behavior, and proposed acceptance check)
    - Optional: `references` (array of `{ title, url?, excerpt? }`), `session_code` (when provided and online, enriches the draft with live Studio state snapshot: preset, age, seed, foliage/organ counts, active overrides — without failing if omitted).
  - Validation: reject incomplete/unproven drafts (empty `dials_checked`, empty `boundary_attempts`, or missing proof fields) with a clear actionable error telling the agent what proof steps to run first.
  - Output:
    - `title` (concise `[engine-gap] ...` title),
    - `labels`: `["engine-gap"]`,
    - `markdown_body` (standardized GitHub issue Markdown with all proof sections),
    - `github_new_issue_url` (1-click `https://github.com/DanielKillenberger/telperion/issues/new?labels=engine-gap&title=...&body=...`, safely truncated with an explicit truncation note if URL exceeds safe browser length ~7,500 chars),
    - `gh_cli_command` (shell-safe `gh issue create --repo DanielKillenberger/telperion ...` snippet using stdin/heredoc),
    - `approval_required: true` + plain note reminding the agent to show the draft to the user and get explicit confirmation before submitting.
- **R4 — Zero regressions & clean boundary:**
  - No Rust crate changes; no npm package bundle changes; `workers/mcp/mcp.test.ts` covers `prompts/list`, `prompts/get`, unknown prompt error (`-32602`), `draft_engine_gap_issue` validation rejections, happy-path Markdown + URL + `gh` CLI output, long-body URL truncation safety, and optional `session_code` enrichment.
  - Deployed live to `https://telperion-mcp.daniel-killenberger.workers.dev/mcp` after merge, with live smoke verification of `prompts/list`, `prompts/get`, and `draft_engine_gap_issue`.

## Decision Context
- 2026-12-13: Daniel requested MCP instructions + skill so agents hitting a missing core engine capability prove it cannot be reached and specify what continuous capability is needed to reach it, then draft/file a GitHub issue. Approved queuing immediately after `studio-remote-mcp-bridge-fixes` (`s-638`) lands and deploys, with Neon building and redeploying the MCP Worker.
