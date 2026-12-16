---
name: report-engine-gap
description: Prove an unreachable botanical species or tree form in Telperion and draft a confirmed engine-gap GitHub issue.
---

# Report Engine Gap (Proof-of-Unreachability Protocol)

Use this skill when fitting a requested species or tree form in Tree Studio (via Remote MCP or the local `fit-tree` / `tune` workflow) and **no parameter combination in the current Telperion tree space can reach it**. Do not silently settle for a poor approximation, and never file an unsubstantiated complaint.

## 5-Step Proof-of-Unreachability Protocol

1. **Audit `get_parameters` before claiming a gap**
   - Inspect every relevant parameter path, bounds, unit, meaning, and dormancy condition (`get_parameters` over MCP, or `tune dials --session S` locally) across `size`, `form`, `branching`, `leaves`, `flowers`, `bark`, `supernatural`, and `advanced`.
   - Verify dormant prerequisites are not simply turned off (for example, `/bloom/*` and `/material/bloom*` remain dormant with `floret_instances: 0` until `/supernatural/enabled` is `true` and at least one `/supernatural/flowering/age0..age14` share is `> 0`).
   - Record each relevant path, its bounds or dormancy behaviour, and why it cannot reach the target.

2. **Run at least one concrete boundary/extreme experiment in live Studio**
   - Test an explicit boundary or extreme patch (`apply_patch` + `capture_view` + `get_studio_state` over MCP, or `tune patch` + `tune eval S --iter N --views sheet` locally).
   - Respect `/traits/wood/` rules: only change physiology rows with a real citation supplied by the user; never invent a citation.
   - Record for every attempt: starting `preset`, `age`, `seed`, exact patched values (`patch`), measured structural/foliage/organ metrics (`height_m`, `bounds`, `foliage_instances`, `floret_instances`, `flowering`), and visual observations from the capture.

3. **Prove structural or geometric unreachability**
   - State the exact structural, geometric, or botanical mechanism missing from the generator or renderer that makes the target unreachable under *any* valid parameter combination.
   - Distinguish a real engine gap (an unsupported architectural law, organ geometry, attachment rule, or tropism) from untuned parameters, wrong age/preset, or dormant prerequisites.

4. **Propose a continuous tree-space capability (`STRATEGY.md` & `docs/principles.md`)**
   - Keep every tree inside Telperion's one continuous tree space and one pipeline (`grow -> plan -> expand -> cull -> draw`).
   - Specify continuous numeric parameter(s) or pipeline mechanism(s) defined for every tree, **dormant at `0`** (waking smoothly as the value rises, with no discontinuity or pop along a parameter walk).
   - Zero species switches, template branches, or fallback paths; no renderer species special cases.
   - Include a concrete, verifiable acceptance check (measurable geometry, organ metric, dormancy-at-`0` invariance, and visual criterion).

5. **Draft the issue and require explicit user approval before filing**
   - Over Remote MCP: this protocol is the `report-engine-gap` **MCP prompt** (`prompts/list` / `prompts/get`), not a tool. The **callable MCP tool** is `draft_engine_gap_issue` (`tools/call`); call it with all collected proof (`target_species`, `missing_capability`, `dials_checked`, `boundary_attempts`, `why_unreachable`, `proposed_continuous_fix`, plus optional `references` and `session_code` when live to attach the current Studio state snapshot).
   - Locally without MCP: assemble the same standardized `[engine-gap]` issue Markdown containing all proof sections above.
   - Show the **complete draft** (`title`, recommended `labels: ["engine-gap"]`, full `markdown_body`, and the filing command or link) to the user.
   - **NEVER auto-post a GitHub issue.** File only after the user explicitly confirms that exact draft:
     - Locally: run the draft's `gh_cli_command`, or without MCP `gh issue create --repo DanielKillenberger/telperion --title '<title>' --body-file -` using a single-quoted heredoc. Pass no `--label`: the repository may have no `engine-gap` label, and `gh` then refuses the whole issue; the `[engine-gap]` title prefix keeps it findable.
     - Remotely: give the user the 1-click pre-filled `github_new_issue_url` (noting to paste `markdown_body` if `github_url_truncated` is `true`).

## Cross-references
- Local fitting workflow: `.claude/skills/fit-tree/SKILL.md`
- Remote MCP tools & prompt: `docs/remote-mcp-deploy.md`
- Continuous tree-space rules: `STRATEGY.md`, `docs/principles.md`
