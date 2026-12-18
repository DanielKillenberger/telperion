---
id: interactive-schrottwichtel-gift-tree-designer-with-trunk
title: Interactive Schrottwichtel gift tree designer with trunk face carving and landscape Easter egg
---

## Goal

Build an interactive, one-time-redeem Christmas Schrottwichtel gift experience on Telperion: a hidden, unlinked `/gift/<token>` web page (reached via QR code) where a recipient designs their favorite tree live in front of their eyes using natural-language words, puts their face onto the tree's trunk as a bark-carved / wood-burned portrait and inspects it live in 3D, and then locks it in to permanently plant the tree as an Easter egg in the `/landscape` valley forest.

## Acceptance Criteria

- **R1 (One-time gift tokens, D1 schema, and Cloudflare Pages API):**
  - Add D1 migration `migrations/0002_gifts.sql` creating a `gifts` table storing `id`, `token_hash` (SHA-256 hex of the secret token; raw token is never persisted), `status` (`unused | draft | planted`), `slot_index` (unique reserved valley clearing index), `recipient_name`, `favorite_tree`, `dedication`, `clue`, `design_turns`, `family_json`, `seed`, `age`, `carving_json` (height, yaw angle, angular width, height span, relief/pyrography blend), `face_key` (R2 WebP key), `preview_key` (optional R2 WebP key for the planted postcard), `created_at`, `updated_at`, and `planted_at`.
  - Add `library/gifts.ts` and wire routes in `functions/api/[[path]].ts`:
    - `POST /api/admin/gifts` (gated by existing `ADMIN_TOKEN` via `admin()` or loopback `LOCAL_DEV` admin flow): mints a cryptographically random URL-safe token (at least 24 bytes entropy), stores only its SHA-256 hash and an available reserved `slot_index`, and returns `{ id, token, url, slotIndex }`.
    - `DELETE /api/admin/gifts/:id` (gated by `ADMIN_TOKEN`): deletes a gift row and its R2 objects (`face_key`, `preview_key`) so test gifts can be cleanly reset.
    - `GET /api/gifts/:token`: resolves by `token_hash`, returns current status, remaining design turns, saved draft or planted tree state (`family_json`, `seed`, `age`, `carving`, `clue`, `previewUrl`), and never leaks other tokens or admin fields.
    - `POST /api/gifts/:token/design`: validates token is not yet `planted`, enforces a hard per-token cap (`design_turns < 15`, incremented atomically in D1) and request size limit, and translates the user's natural-language description (plus current tree state / recent turns) into a validated Telperion `family_json` + short friendly botanist reply + updated poetic clue.
      - Provider-agnostic LLM backend reading whichever Cloudflare secret is set (`GEMINI_API_KEY`, `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, or `OPENROUTER_API_KEY`), validating every returned parameter against Telperion's live parameter bounds (reusing/sharing the parameter validation rules from `packages/render/rows.ts` / `apps/studio/fit/tools.ts`, refusing out-of-bounds or invalid values and falling back gracefully to nearest preset + valid subset rather than crashing).
      - When no external API key is configured in local dev (`LOCAL_DEV === "true"`), provides a deterministic keyword-to-preset-and-parameter fallback so the full interactive flow is locally testable offline without API keys (in production with no key configured, fails clearly with 503).
    - `POST /api/gifts/:token/plant`: atomically transitions the gift to `planted` (`WHERE token_hash = ? AND status != 'planted'`), validates `family_json`, `carving_json`, and the uploaded 512×512 processed face carving WebP (magic-byte verified WebP, strict size ceiling e.g. ≤ 256 KiB) and optional preview WebP (≤ 512 KiB), writes assets to `THUMBS` R2 under a `gifts/` prefix, and returns the permanent planted certificate (`id`, `clue`, `landscapeUrl`, `previewUrl`). A second call to `/design` or `/plant` on a planted token is refused with `409 Conflict`.
    - `GET /api/landscape/gifts`: public endpoint returning only `planted` gift trees (`id`, `slotIndex`, `placement`, `familyJson`, `seed`, `age`, `carving`, `faceUrl`, `recipientName`, `dedication`), with `Cache-Control` headers and no tokens.
    - `GET /api/gifts/assets/:key` (or under `/api/thumbs/gifts/:key`): serves gift WebP assets from R2 with `Content-Type: image/webp`, `X-Content-Type-Options: nosniff`, `Content-Security-Policy: default-src 'none'; sandbox`, and immutable caching.
  - Add a local developer helper script (e.g. `scripts/gift-mint.mjs` wired via `package.json`) that mints a gift token against a local or configured server and prints the redemption URL and an ASCII QR code in the terminal for immediate local testing.

- **R2 (Dormant-by-default trunk face carving in `crates/telperion-render`):**
  - Add an optional trunk-carving overlay to both the single-tree renderer (`wood.wgsl` + `Renderer` / `WebRenderer`) and the valley forest renderer (`forest_wood.wgsl` + `ForestRenderer` / `WebForestRenderer`), completely dormant (zero visual or behavioral change to normal trees or existing tests) when no carving is set.
  - Carving map format: a `512×512` RGBA8 texture (`R` = carved relief height `[0..1]`, `G` = wood-burned / pyrography shading `[0..1]`, `B` = soft oval alpha mask `[0..1]`, `A` = unused/1.0), uploaded cleanly from JS/Wasm (`setTrunkCarving` / `clearTrunkCarving` on `WebRenderer`, and per-`tree_id` `setTreeTrunkCarving` on `WebForestRenderer`, supporting at least 16 concurrent carved trees in a forest via a 2D texture array or packed atlas + uniform/storage table).
  - Shader projection: uses each wood vertex's existing cylindrical trunk coordinates (`surface` height and unit circle `(cos θ, sin θ)`) and height above ground to project the carving onto a configurable window on the lower trunk (`y_min`, `y_max`, `yaw_center`, `half_angle`, `relief_strength`, `burn_strength`).
  - Shading: perturbs the bark normal using finite differences of the relief height channel, deepens cavity occlusion in recessed strokes, and blends carved inner-wood / wood-burned contrast into `bark.colour` before Telperion's existing sunlight, shadow, IBL, wind sway, and aerial haze—preserving full visual continuity across coarse Mid/Far and Hero LOD in `/landscape`.
  - Keep `crates/telperion-core` and standard procedural material math untouched (no textures added to `telperion-core` or standard species presets).

- **R3 (Interactive `/gift/<token>` hidden web app):**
  - Add a new Vite site entry `apps/gift/gift.html` (wired in `vite.site.config.ts` and `apps/site-assets/_redirects` so `/gift/<token>` serves `gift.html` with `<meta name="robots" content="noindex, nofollow">` and zero links from Studio, Grove, or Landscape navigation).
  - Mobile-friendly & desktop-ready interactive flow on `/gift/<token>`:
    1. **Design with words (live 3D):** Full-viewport live WebGPU `WebRenderer` stage (with a clean fallback message if WebGPU is unavailable) paired with a simple conversational prompt bar (*"Describe your tree…"* plus 3–4 starter chips). Submitting a prompt calls `POST /api/gifts/:token/design` and **grows the updated tree live** in front of the user (using Telperion's botanical growth animation / `WebRenderer`), showing remaining design turns and letting them iterate with words until happy.
    2. **Put your face on the tree (live 3D):** Photo upload / camera input with a simple circular face-framing cropper and fast (<300 ms) **client-side** relief + wood-burned pyrography canvas processor that outputs the 512×512 RGBA carving map (raw photo never leaves the browser). Uploads immediately to `WebRenderer.setTrunkCarving(...)` so the user sees their face carved onto the live 3D trunk, with simple sliders for trunk height, angle around trunk, size, and Carved ↔ Wood-burned style, plus a button to focus the camera directly on the trunk face.
    3. **Plant in the forest (one-time lock-in):** Optional short name/dedication + **"Plant my tree in the forest"** button (with clear confirmation that planting is permanent). Captures a clean 3D snapshot WebP, submits `POST /api/gifts/:token/plant`, and transitions permanently to the **Planted Certificate** view displaying the snapshot, poetic valley clue, and a direct button to `/landscape` (plus an optional warm/cold finder link `/landscape?gift=<id>`).

- **R4 (Permanent Easter-egg placement in `/landscape`):**
  - Define a deterministic set of reserved scenic valley clearings (e.g. 16 well-spaced clearings just off the main fly-through spline, seated on `landscapeTerrainHeight(x, z)` with collision clearance against native valley trees, present consistently across all density modes `64`, `256`, `512`, and `1024`).
  - Update `apps/landscape/landscape-tour.ts`, `apps/landscape/landscape-pool.ts`, and `apps/landscape/landscape.tsx` to fetch `GET /api/landscape/gifts` (non-fatal if empty or offline), grow each planted gift tree using its stored `family_json` for both initial coarse grow and Hero LOD upgrade, and bind its fetched carving WebP via `WebForestRenderer.setTreeTrunkCarving(...)`.
  - Keep `/landscape` visually clean and unaltered for normal visitors (no markers or spoilers by default); if opened with `?gift=<id>`, optionally show a subtle dismissible warm/cold distance clue HUD to help the recipient locate their tree if they get stuck.

- **R5 (Verification, security, and visual proof):**
  - Unit & integration tests covering: D1 gift lifecycle (mint, invalid token, turn limit, atomic one-time plant lock-in, duplicate plant 409, admin auth & deletion, WebP magic-byte & size rejection), LLM response parsing/validation & local dev fallback, client-side face-to-carving-map processor, and landscape gift clearing placement without colliding with native trees.
  - Native headless render visual proof (`telperion-render` test/example) rendering a synthetic face relief carving on both a single-tree close-up trunk and a valley forest close-up trunk (comparing carved vs uncarved control), inspecting every rendered PNG to confirm the face reads unmistakably under real lighting without artifacts and uncarved trees remain unchanged.
  - Live browser proof via Vite/Wrangler dev server (or Playwright/headless check) verifying `/gift/<token>` end-to-end (design prompt → live tree → face carving → plant → `/landscape` renders the planted tree) and passing repo tests, `npm run site:build`, `npm run typecheck`, and `scripts/gate.py` (or the relevant Rust/TS/Wasm checks per `AGENTS.md`).

## Boundaries

- Does not modify `telperion-core` botanical growth algorithms, species presets, or standard Path B procedural bark math for uncarved trees.
- Does not store raw user selfies in D1 or R2 (raw photo processing happens client-side; only the 512×512 processed carving map and optional rendered tree snapshot are uploaded).
- Does not expose `/gift` in public navigation, sitemaps, or the public Tree Library browse feed.
- Stops at a reviewed Pull Request against `master` (do NOT merge or deploy to production).

## Decision Context

- Requested by Daniel (2026-12-18) for a Christmas Schrottwichtel gift experience to test locally on 2026-12-19 morning.
- Interactive live word-to-tree design + client-side instant trunk carving preview + one-time permanent planting in `/landscape` chosen over an async background-only flow so the recipient watches their tree grow and sees their face on the trunk live before planting.
- Provider-agnostic Cloudflare API key support (`GEMINI_API_KEY` / `ANTHROPIC_API_KEY` / `OPENAI_API_KEY` / `OPENROUTER_API_KEY`) with a local dev fallback ensures immediate offline local testing tomorrow morning and easy production key configuration later.

## Open Questions

None blocking.
