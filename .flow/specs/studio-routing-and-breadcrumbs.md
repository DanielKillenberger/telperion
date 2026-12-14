---
id: studio-routing-and-breadcrumbs
title: Studio URL routing, breadcrumbs, and share links
---

## Goal

Give Telperion Studio clean, human-readable, immediately shareable URLs for every specimen and mode, interactive breadcrumbs across Studio, Two Trees, Blend, Grove, and Landscape, and working browser Back/Forward history so exploring species, tabs, and trees can be shared or stepped through without losing state.

## Acceptance Criteria

- **R1 (Canonical URL router):** `apps/studio/router.ts` encodes and decodes every Studio state with minimal query parameters (default values omitted):
  - Single-tree species routes: `/tree/<preset-id>` (default `Trees` tab) and `/tree/<preset-id>/<panel>` where `<panel>` is `sculpt`, `traits`, `fit`, or `scene`.
  - Mode routes: `/blend` (preserving corner preset IDs `a`, `b`, optional `c` in 3-tree mode, and normalized weights `w`) and `/two-trees` (preserving `left` and `right` preset IDs when non-default). Also accepts `/tree/<preset-id>/blend` on decode as Blend mode seeded with corner A = `<preset-id>`.
  - Minimal specimen query parameters (omitted when default): `seed`, `age`, `view` (`bare`/`leaf`), `wind`, `colliders=1`, `panel=hidden`, plus custom trait overrides (`/<trait/path>=<value>`) when edited away from the preset baseline.
  - Backwards compatibility: `/` boots the default opening tree (`european-beech`, seed `1`), `?preset=<id>` and `?species=<id>` resolve to that built-in preset, `?tree=<id>` and `?community=<id>` load the community library tree (keeping `/?tree=<id>` canonical so existing Public Tree Library links and tests remain intact), `?look=<name>` is preserved, and unknown preset IDs or unknown routes fall back gracefully to the default opening tree with a dismissible notice.
  - Cross-app navigation between Studio (`/`, `/tree/...`), Grove (`/grove`, `/grove.html`), and Landscape (`/landscape`, `/landscape.html`) uses root-relative paths so nested routes never break relative links or `/favicon.svg`.

- **R2 (Dev, preview, and Cloudflare Pages SPA fallback):**
  - `vite.site.config.ts` rewrites `/tree/*`, `/blend`, and `/two-trees` to Studio's `index.html`, and `/grove` and `/landscape` to their respective pages in both dev (`configureServer`) and preview (`configurePreviewServer`) servers without breaking `/grove.html`, `/landscape.html`, `/assets/*`, `/api/*`, or `.wasm` fetches.
  - `apps/site-assets/_redirects` provides explicit Cloudflare Pages 200 rewrites for `/tree/*`, `/blend`, and `/two-trees` to `/index.html` without intercepting `/grove`, `/landscape`, `/api/*`, or static assets.

- **R3 (Smart browser history):**
  - Discrete navigation (picking a preset, switching tabs, entering/exiting/changing Two Trees, clicking a breadcrumb, loading a community tree or saved look, rerolling seed, clicking an age milestone pill, committing typed age/seed, changing view, toggling colliders, switching Blend mode/corners/vertex snap) commits via `history.pushState`.
  - Continuous drags (scrubbing Age, Wind, Blend sliders/triangle pad, or trait sliders) commit via debounced `history.replaceState` so dragging never spams browser history.
  - Initial route canonicalization uses `history.replaceState`.
  - Browser Back and Forward (`popstate`) restore exact route and specimen state cleanly without triggering a feedback push loop.

- **R4 (Interactive breadcrumbs and 1-click Share):**
  - `apps/studio/Breadcrumbs.tsx` renders a calm, clickable breadcrumb trail in the Studio top bar (`Studio › <Species>`, `Studio › <Species> › <Panel>`, `Studio › Blend › <A> · <B> [· <C>]`, `Studio › Two Trees`) and matching lightweight `Studio › Grove` and `Studio › Landscape` breadcrumbs in Grove and Landscape headers.
  - Clicking `Studio` returns to the main Studio species view; clicking a species crumb in Blend jumps directly to `/tree/<preset-id>`; clicking the species crumb on a sub-tab returns to `/tree/<preset-id>`.
  - A compact **Share** button in Studio (and Two Trees) flushes pending URL updates, copies `window.location.href` (with clipboard fallback), and shows immediate `"Copied"` feedback for ~1.8 s.
  - Real-device legibility at rest on desktop (`1280×900`) and phone (`390×844`): single-line breadcrumb with graceful truncation, zero horizontal overflow, zero header crowding or button overlap, and mobile Push-branches hint clearance preserved.

- **R5 (Tests, live QA, review, and CI):**
  - `apps/studio/router.test.ts` covers encode/decode round-trips, default omission, legacy query compatibility, unknown preset/path fallbacks, `pushState` vs `replaceState` history rules, and breadcrumb trail generation.
  - Live browser QA at `1280×900` and `390×844` verifies route updates, breadcrumbs, Back/Forward navigation, hard-reload of `/tree/japanese-maple/sculpt?age=80&seed=7`, zero console errors/404s, and visual inspection of captured PNGs.
  - `npm run typecheck`, `npm test`, `npm run build`, `node scripts/artifact-budgets.mjs`, `npm run site:build`, `npm run studio:export:verify`, cross-family review (`SHIP`), and GitHub Actions CI pass.

## Boundaries

- Do not edit `crates/**` or `apps/studio/Lighting.tsx` (owned by active parallel work `s-821`).
- Do not add a `season` query parameter or UI control (Studio has no static season selector; only `Play Year` playback).
- Do not change `library/publish.ts` public tree URL format (`/?tree=<id>`) or break `fromRecipe` / `recipe` Saved Looks storage in `apps/studio/trees.ts`.
- Do not merge the PR; leave as an unmerged Draft PR.

## Decision Context

- **Studio default seed for clean `/tree/<preset-id>` URLs:** Every shipped preset in `src/browser/presets.generated.ts` carries `skeleton.seed = 42`, whereas Studio opens on `OPENING_PARAMS` (`european-beech`, `seed: 1`) and `loadPreset` preserves the active `params.seed` (`1`). Using `OPENING_PARAMS.seed` (`1`) as the canonical omitted default seed for `/tree/<preset-id>` and `/blend` keeps freshly selected species URLs clean (`/tree/japanese-maple`) while preserving explicit `?seed=` values (including `42`) whenever non-default. Legacy `?species=<id>` without `?seed=` keeps `fromRecipe`'s preset seed (`42`) for backwards compatibility.
- **Community library URL preservation:** `library/publish.ts` and `tests/browser/public-library.mjs` treat `/?tree=<id>` as the canonical public library URL. Community trees remain canonical at `/?tree=<id>` (accepting `?community=<id>` as a decode alias) so published links and existing library browser tests stay unchanged.
- **Cloudflare Pages SPA routing:** `wrangler.toml` deploys `dist-site` to Cloudflare Pages (`deploy-site.yml`). Explicit 200 rules in `apps/site-assets/_redirects` for `/tree/*`, `/blend`, and `/two-trees` guarantee SPA routing without interfering with Pages Pretty URLs (`/grove`, `/landscape`), static `.wasm`/JS assets, or `/api/*` Functions.
- **Lazy export dormancy preserved:** `useColliders` remains dormant (`enabled = false`) unless `?colliders=1` is present in the URL, keeping `studio:export:verify` R4 dormant checks green on initial `/` load.

## Open Questions

None.
