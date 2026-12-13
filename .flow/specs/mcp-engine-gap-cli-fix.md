---
id: mcp-engine-gap-cli-fix
title: Fix MCP engine-gap GitHub CLI command and prompt-vs-tool clarity
after: studio-mcp-engine-gap-skill
---

# Fix MCP engine-gap GitHub CLI command and prompt-vs-tool clarity

## Context
Filed as **GitHub Issue #215** (`MCP engine-gap reporting generates a failing GitHub CLI command`) during the first live field test of PR #213 (`studio-mcp-engine-gap-skill`).

1. `buildGhCliCommand` in `workers/mcp/src/engine-gap.ts:377-383` hardcodes `--label engine-gap` on `gh issue create --repo DanielKillenberger/telperion --label engine-gap ...`. Because `engine-gap` is not a preconfigured label on the repository, running the generated command fails immediately with `could not add label: 'engine-gap' not found`. Removing `--label engine-gap` succeeded and filed #214.
2. Prompt vs tool naming: agents/users benefited from making it explicit everywhere that `report-engine-gap` is an MCP **prompt** (`prompts/get`) and `draft_engine_gap_issue` is the callable **tool**.

## Requirements
- **R1 — Generated `gh_cli_command` works without preconfigured labels:**
  - Update `buildGhCliCommand` in `workers/mcp/src/engine-gap.ts` so the generated `gh issue create --repo DanielKillenberger/telperion ...` command succeeds cleanly without requiring any preconfigured repository label (omit `--label engine-gap` from the mandatory command flags; keep `[engine-gap]` in the issue title so issues remain easy to filter, and note optional/recommended labels clearly in metadata or only when explicitly requested).
  - Keep `github_new_issue_url` working cleanly and bounded to `<= 7500` chars.
- **R2 — Clarify prompt vs callable tool:**
  - Update `INSTRUCTIONS` in `workers/mcp/src/tools.ts`, `renderReportEngineGapPrompt` in `workers/mcp/src/engine-gap.ts`, `.claude/skills/report-engine-gap/SKILL.md`, and `docs/remote-mcp-deploy.md` so it is crystal clear that `report-engine-gap` is an **MCP prompt** (`prompts/list` / `prompts/get`) while `draft_engine_gap_issue` is the **callable MCP tool** (`tools/call`).
- **R3 — Regression tests & zero regressions:**
  - Add regression coverage in `workers/mcp/mcp.test.ts` verifying:
    - Generated `gh_cli_command` does NOT require `--label engine-gap` (or any uncreated label) and passes shell syntax checks (`bash -n` with adversarial characters).
    - `INSTRUCTIONS`, prompt output, and tool metadata clearly distinguish the `report-engine-gap` prompt from the `draft_engine_gap_issue` callable tool.
  - Zero Rust crate or npm package bundle changes; `npx vitest run workers/mcp`, `npm run typecheck`, `npm run site:build`, cross-family review to `SHIP`, and CI green.
  - Open an unmerged **Draft PR** referencing `Closes #215` (do NOT merge).

## Owned paths
- `workers/mcp/src/engine-gap.ts`
- `workers/mcp/src/tools.ts`
- `workers/mcp/mcp.test.ts`
- `.claude/skills/report-engine-gap/SKILL.md`
- `docs/remote-mcp-deploy.md`
