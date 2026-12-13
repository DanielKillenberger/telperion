---
id: studio-ui-reorganization
title: Studio UI tab renaming and panel reorganization
after: [studio-fit-loop, public-tree-library, studio-tree-space-explorer]
---

## Goal

Make Telperion Tree Studio immediately self-explanatory to navigate by replacing ambiguous tab labels (`Explore`, `Studio`, `Catalogue`, `Fit`, `Light & Stage`) with clear, scannable names in workflow order, fixing layout overflow and hidden-pane bleed bugs, and giving each tab cohesive internal structure on both desktop (`1280×900`) and phone (`390×844`).

## Acceptance Criteria

- **R1:** Replace the six Studio drawer tabs with `["Trees", "Blend", "Sculpt", "All Traits", "AI Fit", "Scene"]` in that workflow order. All six tabs fit on one row with zero horizontal overflow (`tabsOverflow: false`) inside both the `360px` desktop drawer and the `390px` phone viewport.
- **R2:** Give every tab a crisp 1-line orientation cue below the tab bar and clear internal section hierarchy:
  - **Trees:** **Built-in Species** preset cards with custom-trait count and `Reset to preset`, **Community Library** (active community tree provenance when `?tree=` is loaded, `Browse Library`, and `Publish to Library`), and **Saved Looks** (browser-saved looks, `Save look` / `Replace look`, `Copy share link`, and `?look=` overlay controls).
  - **Blend:** Heading `Tree-Space Blend`, `2-Tree Line` / `3-Tree Triangle` mode switch, vertex pickers and slider/simplex pad, fixed seed with `Edit in Sculpt →` (switching to `Sculpt`), and differing-traits inspector (`N differing traits · Value · Δ from A`).
  - **Sculpt:** Curated high-level controls via `<Studio />` (`Quick sculpt`).
  - **All Traits:** `All Traits` heading above the searchable full-parameter `<Dials />` inspector; update user-facing `Catalogue` references in `apps/studio/fit/session.ts` and `docs/tuning-harness.md` to `All Traits`.
  - **AI Fit:** Heading `AI Fit` with `Step N` badge, clean local-subscription / OpenRouter / API-key setup sections (fixing the stretched `Use Vite middleware` checkbox alignment), chat/photo composer, and `Timeline` with `Export ↗`.
  - **Scene:** `<Lighting />` mood presets, sun controls, and environment groups (with a clear placeholder note while the stage initializes), separated from `<Telemetry />` under a `Diagnostics` heading.
- **R3:** Fix the pre-existing CSS bleed bug where `.exploring .scroll { display: flex }` overrode `hidden` and rendered the `AI Fit` panel above `Tree-Space Blend` on desktop and phone.
- **R4:** Preserve Dock controls, header navigation (`Grove`, `Landscape`, panel toggle), keyboard shortcuts (`H`, `Escape`), preset card `aria-label` contracts, and URL query parameters (`?tree=`, `?look=`, `?species=`, `?seed=`, `?age=`, trait overrides).
- **R5:** Keep `apps/studio/dials.tsx` and `apps/studio/Lighting.tsx` untouched so the parallel `studio-color-pickers` PR merges cleanly without conflict.
- **R6:** Update affected Studio tests (`apps/studio/studio.test.ts`, `tests/browser/public-library.mjs`) and docs (`docs/tuning-harness.md`, `.claude/skills/fit-tree/SKILL.md`), visually inspect before/after screenshots of every tab at `1280×900` and `390×844` with zero console/page errors and zero overflow, pass `npm run typecheck`, `npm test`, `npm run site:build`, Rust guards, gate, and cross-family Codex review (`SHIP`).

## Boundaries

- Studio UI organization, labels, CSS layout, affected tests, and docs only.
- Do not modify `apps/studio/dials.tsx` or `apps/studio/Lighting.tsx` (owned by parallel `studio-color-pickers`).
- Do not change Rust generator/renderer behavior, preset data, package versions, or `CHANGELOG.md`.
- Do not merge the PR; open as a draft PR against `master`.

## Decision Context

### Old → New Tab Map

| # | Old Tab | New Tab | Rationale |
|---|---|---|---|
| 1 | `Trees` | `Trees` | Retained; covers Built-in Species, fantasy trees, Community Library, and Saved Looks. Internal sections reorganized into three clear blocks. |
| 2 | `Explore` | `Blend` | "Explore" sounded like browsing a gallery; this tool blends 2–3 species in continuous tree space. Inside heading reads `Tree-Space Blend`; CTA renamed `Take into Dials →` → `Edit in Sculpt →`. |
| 3 | `Studio` | `Sculpt` | "Studio" repeated the app title (`Telperion · Tree Studio`); `Sculpt` directly names the curated high-level shaping controls. |
| 4 | `Catalogue` | `All Traits` | "Catalogue" sounded like a species catalogue; `All Traits` contrasts directly with `Sculpt` and matches the UI's existing `Search traits…` / `custom traits` terminology. |
| 5 | `Fit` | `AI Fit` | Bare `Fit` was ambiguous (fit-to-screen vs species fitting); `AI Fit` immediately signals the AI-assisted research & photo fitting loop. |
| 6 | `Light & Stage` | `Scene` | `Light & Stage` measured 96 px wide and overflowed the 360 px desktop drawer by 9 px (measured before-state `tabsOverflow: true`). `Scene` is concise, fits comfortably, and covers lighting moods, atmosphere, and GPU diagnostics. |

### Baseline Audit Findings (measured 13 Dec 2026)

1. **Tab bar overflow on desktop:** Before-state Playwright capture measured the 6 old tabs summing to 357 px inside a 348 px inner width (`tabsOverflow: true`), clipping the right border of `Light & Stage`.
2. **Hidden Fit panel leaking into Explore:** `.exploring .scroll { display: flex }` in `apps/studio/explorer.css` overrode the HTML `hidden` attribute on `<div className="scroll" hidden={tab !== "Fit"}>`, rendering the entire Fit setup panel above Explorer on both `1280×900` and `390×844`.
3. **Stretched checkbox row in Fit:** `.fit .line { justify-content: space-between }` pushed the `Use Vite middleware` checkbox and its label to opposite edges of the drawer.
4. **Fragmented tab CSS:** `.gd .tabs button` was defined in `grower-dev.css` and overridden separately in `explorer.css` and `fit.css`. Consolidating tab bar rules in `grower-dev.css` removes cascade drift.
5. **Parallel-work isolation (`[inferred]`):** Framing `Sculpt`, `All Traits`, and `Scene` from `GrowerDev.tsx` and `grower-dev.css` satisfies all UX goals with zero edits to `dials.tsx` or `Lighting.tsx`.

## Open Questions

None.

## Digest

- `[inferred]` Tab bar framing, section cues, and `All Traits` / `Diagnostics` headings live in `GrowerDev.tsx` and `grower-dev.css` so `dials.tsx` and `Lighting.tsx` remain untouched for the parallel color-picker branch.
- **Thesis:** Rename Studio's six tabs to `Trees`, `Blend`, `Sculpt`, `All Traits`, `AI Fit`, and `Scene`, organize each panel into scannable sections with a 1-line cue, and fix the tab-bar overflow and hidden-Fit bleed bugs.
- **In:** Studio panel components/CSS (`GrowerDev`, `LookControls`, `Library`, `Explorer`, `Fit`, `fit/session`), affected Vitest/Playwright tests, and docs mentioning old tab names.
- **Out:** `dials.tsx`, `Lighting.tsx`, color pickers, Rust crates, presets, versions, changelog, merging.
