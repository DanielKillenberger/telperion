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
    - R8 below supersedes the initial server-side design proxy. Keep atomic turn counting, parameter validation and the offline rehearsal.
    - `POST /api/gifts/:token/plant`: atomically transitions the gift to `planted` (`WHERE token_hash = ? AND status != 'planted'`), validates `family_json`, `carving_json`, and the uploaded 512×512 processed face carving WebP (magic-byte verified WebP, strict size ceiling e.g. ≤ 256 KiB) and optional preview WebP (≤ 512 KiB), writes assets to `THUMBS` R2 under a `gifts/` prefix, and returns the permanent planted certificate (`id`, `clue`, `landscapeUrl`, `previewUrl`). A second call to `/draft` or `/plant` on a planted token is refused with `409 Conflict`.
    - `GET /api/landscape/gifts`: public endpoint returning only `planted` gift trees (`id`, `slotIndex`, `placement`, `familyJson`, `seed`, `age`, `carving`, `faceUrl`, `recipientName`, `dedication`), with `Cache-Control` headers and no tokens.
    - `GET /api/gifts/assets/:key` (or under `/api/thumbs/gifts/:key`): serves gift WebP assets from R2 with `Content-Type: image/webp`, `X-Content-Type-Options: nosniff`, `Content-Security-Policy: default-src 'none'; sandbox`, and immutable caching.
  - Add a local developer helper script (e.g. `scripts/gift-mint.mjs` wired via `package.json`) that mints a gift token against a local or configured server and prints the redemption URL and an ASCII QR code in the terminal for immediate local testing.

- **R2 (Dormant-by-default trunk face carving in `crates/telperion-render`):**
  - Add an optional trunk-carving overlay to both the single-tree renderer (`wood.wgsl` + `Renderer` / `WebRenderer`) and the valley forest renderer (`forest_wood.wgsl` + `ForestRenderer` / `WebForestRenderer`), completely dormant (zero visual or behavioral change to normal trees or existing tests) when no carving is set.
  - Carving map format: a `512×512` RGBA8 texture (`R` = carved relief height `[0..1]`, `G` = wood-burned / pyrography shading `[0..1]`, `B` = feathered facial mask `[0..1]`, `A` = unused/1.0), uploaded cleanly from JS/Wasm (`setTrunkCarving` / `clearTrunkCarving` on `WebRenderer`, and per-`tree_id` `setTreeTrunkCarving` on `WebForestRenderer`, supporting at least 16 concurrent carved trees in a forest via a 2D texture array or packed atlas + uniform/storage table).
  - Shader projection: uses each wood vertex's existing cylindrical trunk coordinates (`surface` height and unit circle `(cos θ, sin θ)`) and height above ground to project the carving onto a configurable window on the lower trunk (`y_min`, `y_max`, `yaw_center`, `half_angle`, `relief_strength`, `burn_strength`).
  - Shading: perturbs the bark normal using finite differences of the relief height channel, deepens cavity occlusion in recessed strokes, and blends carved inner-wood / wood-burned contrast into `bark.colour` before Telperion's existing sunlight, shadow, IBL, wind sway, and aerial haze—preserving full visual continuity across coarse Mid/Far and Hero LOD in `/landscape`.
  - Keep `crates/telperion-core` and standard procedural material math untouched (no textures added to `telperion-core` or standard species presets).

- **R3 (Interactive `/gift/<token>` hidden web app):**
  - Add a new Vite site entry `apps/gift/gift.html` (wired in `vite.site.config.ts` and `apps/site-assets/_redirects` so `/gift/<token>` serves `gift.html` with `<meta name="robots" content="noindex, nofollow">` and zero links from Studio, Grove, or Landscape navigation).
  - Mobile-friendly & desktop-ready interactive flow on `/gift/<token>`:
    1. **Design with words (live 3D):** Full-viewport live WebGPU `WebRenderer` stage (with a clean fallback message if WebGPU is unavailable) paired with a simple conversational prompt bar (*"Describe your tree…"* plus 3–4 starter chips). Submitting a prompt requests a design through R8 and **grows the updated tree live** in front of the user (using Telperion's botanical growth animation / `WebRenderer`), showing remaining design turns and letting them iterate with words until happy.
    2. **Put your face on the tree (live 3D):** Photo upload / camera input with a simple circular face-framing cropper and fast (<300 ms) **client-side** relief + wood-burned pyrography canvas processor that outputs the 512×512 RGBA carving map (raw photo never leaves the browser). Uploads immediately to `WebRenderer.setTrunkCarving(...)` so the user sees their face carved onto the live 3D trunk, with simple sliders for trunk height, angle around trunk, size, and Carved ↔ Wood-burned style, plus a button to focus the camera directly on the trunk face.
    3. **Plant in the forest (one-time lock-in):** Optional short name/dedication + **"Plant my tree in the forest"** button (with clear confirmation that planting is permanent). Captures a clean 3D snapshot WebP, submits `POST /api/gifts/:token/plant`, and transitions permanently to the **Planted Certificate** view displaying the snapshot, poetic valley clue, and a direct button to `/landscape` (plus an optional warm/cold finder link `/landscape?gift=<id>`).

- **R4 (Permanent Easter-egg placement in `/landscape`):**
  - Define a deterministic set of reserved scenic valley clearings (e.g. 16 well-spaced clearings just off the main fly-through spline, seated on `landscapeTerrainHeight(x, z)` with collision clearance against native valley trees, present consistently across all density modes `64`, `256`, `512`, and `1024`).
  - Update `apps/landscape/landscape-tour.ts`, `apps/landscape/landscape-pool.ts`, and `apps/landscape/landscape.tsx` to fetch `GET /api/landscape/gifts` (non-fatal if empty or offline), grow each planted gift tree using its stored `family_json` for both initial coarse grow and Hero LOD upgrade, and bind its fetched carving WebP via `WebForestRenderer.setTreeTrunkCarving(...)`.
  - Keep `/landscape` visually clean and unaltered for normal visitors (no markers or spoilers by default); if opened with `?gift=<id>`, optionally show a subtle dismissible warm/cold distance clue HUD to help the recipient locate their tree if they get stuck.

- **R5 (Verification, security, and visual proof):**
  - Unit & integration tests covering: D1 gift lifecycle (mint, invalid token, turn limit, atomic one-time plant lock-in, duplicate plant 409, admin auth & deletion, WebP magic-byte & size rejection), CHNL update parsing/validation & local dev fallback, client-side face-to-carving-map processor, and landscape gift clearing placement without colliding with native trees.
  - Native headless render visual proof (`telperion-render` test/example) rendering a synthetic face relief carving on both a single-tree close-up trunk and a valley forest close-up trunk (comparing carved vs uncarved control), inspecting every rendered PNG to confirm the face reads unmistakably under real lighting without artifacts and uncarved trees remain unchanged.
  - Live browser proof via Vite/Wrangler dev server (or Playwright/headless check) verifying `/gift/<token>` end-to-end (design prompt → live tree → face carving → plant → `/landscape` renders the planted tree) and passing repo tests, `npm run site:build`, `npm run typecheck`, and `scripts/gate.py` (or the relevant Rust/TS/Wasm checks per `AGENTS.md`).

- **R6 (Sculpted portraits, extending R2, R3 and R5).** Align real photos locally with anatomical 3D landmarks and illumination-normalized detail. Use a smooth perimeter, subdivide the active trunk band and displace actual vertices along the normal. Resolve fine relief with steep parallax and directional self-shadowing. Preserve bark detail, sapwood, cavity shading and a continuous burn control. Expose the native forest setter. Inspect two public-domain photo sheets with original, depth, front, oblique, profile, raking sun, both styles, uncarved and forest views. Prove planting in the live valley.
- **R7 (Print).** Mint A6 SVG and HTML with a real grown and voxelized Norway spruce carrying the QR. Use three by three sub-voxels per module, retain the spruce through the code, and preserve high-contrast bit centres, finders, separators and alignment marks. Add the gold star. Verify wood and foliage, and decode the exact link from both formats at multiple resolutions and with blur. Keep [gift-card.png](../../evidence/interactive-schrottwichtel-gift-tree-designer-with-trunk/gift-card.png) as the dummy preview.
- **R8 (Design channel, replacing the R1 proxy).** Open an uncached Mode A two-peer session on demand with the strict partner body and opaque gift ID. Never persist or log the returned invite. Support an admin-set direct channel, fragment override and explicit local-only offline fallback. Refuse planted sessions and drafts. Validate encrypted JSON updates against live rows, save by revision and allow reconnect. Test the session errors, draft lifecycle, encrypted round trip, isolated handler and token setup. Document the operator workflow in `docs/gift-agent.md`.

- **R9 (Unlisted Tree Studio).** Keep every planted gift in the valley and open it alone at `/tree/gift/<id>`. Serve the planted family, age, seed, public metadata, carving and face URL from `GET /api/gifts/planted/:id`, and return 404 for unused, draft and missing IDs. Load the relief with the Studio tree, keep the usual camera, growth and scene controls, and clear it immediately on exit. Mark the route noindex and nofollow. Keep gifts out of preset, Library, Blend and Two Trees lists. Offer both destinations and a copyable Studio link on the certificate. Test the route, API and state changes and capture a live Studio opening.

## Boundaries

- Does not modify `telperion-core` botanical growth algorithms, species presets, or standard Path B procedural bark math for uncarved trees.
- Does not store raw user selfies in D1 or R2 (raw photo processing happens client-side; only the 512×512 processed carving map and optional rendered tree snapshot are uploaded).
- Does not expose `/gift` in public navigation, sitemaps, or the public Tree Library browse feed.
- Stops at a reviewed Pull Request against `master` (do NOT merge or deploy to production).

## Decision Context

- Requested by Daniel (2026-12-18) for a Christmas Schrottwichtel gift experience to test locally on 2026-12-19 morning.
- Interactive live word-to-tree design + client-side instant trunk carving preview + one-time permanent planting in `/landscape` chosen over an async background-only flow so the recipient watches their tree grow and sees their face on the trunk live before planting.
- Daniel superseded the proxy on 19 Dec 2026 with platform.chnl.dev Mode A. The browser joins the channel. Pages only requests a session and admits the draft. A manual fallback URL is separate from a platform-issued invite.
- Daniel rejected the synthetic portrait proof. The browser estimates relative depth from MediaPipe geometry, using local contrast for tool marks. The mesh carries broad shapes and the fragment shader resolves the remaining relief. The 300 ms processing target applies to a loaded model. Report startup separately.
- The owner requested Astra 6.3 high on Main Codex for the renderer and independent depth, card, channel and runner work. Piniburger Neon reviews the combined diff. No new botanical parameters, growth shortcuts or core changes.
- Daniel approved the photographic carving direction on 19 Dec 2026 and requested an unlisted Studio link for the same permanent planted tree. The URL contains the public gift ID. It confers no design or planting rights.
- Daniel rejected the first print proof because its white square interrupted the spruce. His revised three by three request supersedes the earlier four-white-module boundary where the spruce crosses the QR, with H preferred and Q permitted. Use real decoder results at print and blurred camera scales as the check.
- [Evidence and reproducible checks](../../evidence/interactive-schrottwichtel-gift-tree-designer-with-trunk/RESULT.md).

## Open Questions

None blocking.

## Friction

Fifteen reports from 18–19 December 2026, reviewed before filing.

- The session browser lacked a WebGPU adapter (5 minutes). Keep the required first check and use the existing headless Vulkan proof when unavailable. Local environment.
- Pages redirected the .html rewrite and dropped the token (5 minutes). Fixed the rewrite and documented the short path in `_redirects`. The live test enters through the minted URL.
- Cold checkout admission (over a minute), the gift card package build (26 seconds) and preview (over 30 seconds) queued behind parallel jobs. Overlap cold builds with implementation, reuse the identical built field package where possible and stagger the preview. Never share Cargo targets.
- Dependency installation and the narrow gift checks each waited about 30 seconds behind 8 GB requests. Use smaller measured reservations for small jobs.
- The portrait export and site build queued for about 90 and 30 seconds. Run the small export between large builds. These queue delays are local scheduling issues.
- A gate shell received SIGTERM after roughly 3 minutes and 224 passes. The replacement used a dedicated user service with the same heavy scope and an independent log.
- The first review changed a shared CI key. Stopped the superseded run after about 3 minutes (983 passes) and ran the full gate on the reviewed code. Finish shared-key changes before the gate.
- The gallery waited over 30 seconds for Cargo's lock. Schedule it once nextest has finished linking.
- The Studio worker stopped a cold native setup after 20 seconds for a browser-only unit check. It used the existing aliases without the native setup. The integrated run used the normal setup. Consider limiting that global setup to suites that use the native example.
- Existing GPU fixture failures took over a minute to diagnose. The matching master filters ran with their own target. Leave threshold decisions for the renderer baseline owner.
- A 90-second phone wait targeted a hidden counter. The live check now waits for the visible View carving button.
- Serial graphics tests took 13–27 seconds per process. The shared graphics cache occupied 4.1 GB. A separate warm local NVIDIA cache brought the same headless smoke check to 0.73 seconds on each branch. Prefer a private cache in the local run environment. The active gate and shared cache were left alone.

No infrastructure policy change or deployment was made.
