# Verification Result · `studio-remote-mcp-bridge-fixes`

## Summary

All five fixes (`R1`–`R5`) and automated verification/budget gates (`R6`) are implemented on branch `feat/studio-remote-mcp-bridge-fixes` (rebased on `origin/master` `107c872b3`). Live hardware WebGPU MCP capture proof passed end-to-end on the host RTX 3080 via Playwright Firefox (`wgpu-core`); **Chromium-specific hardware WebGPU proof is `inconclusive` on this host** because NVIDIA driver `620.85.02` GSP firmware rejected Chromium Dawn's `vkCreateDevice` with `VK_ERROR_INITIALIZATION_FAILED` (`NV_ERR_STATE_IN_USE` in kernel log, the same host fault recorded in `.flow/evidence/studio-limb-contact-poke/RESULT.md:38`).

## Live Hardware WebGPU MCP Proof (`R1`–`R5`)

Executed against local `wrangler dev -c workers/mcp/wrangler.mcp.toml` (`http://127.0.0.1:8787`) and `vite --config vite.site.config.ts` (`http://127.0.0.1:5189`) using `.flow/evidence/studio-remote-mcp-bridge-fixes/qa-live.mjs`:

- **Chromium hardware WebGPU (`--headless=new --enable-unsafe-webgpu --enable-features=Vulkan --use-angle=gl --use-gl=angle --disable-gpu-sandbox --disable-vulkan-surface --ignore-gpu-blocklist`):** **INCONCLUSIVE.** Chromium discovered the RTX 3080 adapter (`vendor: "nvidia", arch: "ampere"`), then failed `GPUAdapter.requestDevice()` with `OperationError: vkCreateDevice failed with VK_ERROR_INITIALIZATION_FAILED` (`NVRM: GPU0 nvAssertOkFailedNoLog: Assertion failed: State in use [NV_ERR_STATE_IN_USE]`).
- **Firefox hardware WebGPU (`dom.webgpu.enabled=true`, `gfx.webgpu.ignore-blocklist=true`):** **PASS.** Ran on the real RTX 3080 hardware Vulkan adapter (`WebRenderer::create` refuses software adapters by design; European beech 67,192 foliage instances built in 393–447 ms).

Every decoded MCP `image` payload (not a Playwright page screenshot) and desktop/phone UI screenshot was saved to `/tmp/telperion-gallery/remote-mcp-fixes/` and visually inspected:

| Artifact | Result (measured) |
|---|---|
| `mcp-1-whole-front.webp` | `914x705 WEBP`, `50,650 B`, `24,210` colors, `alphaMin=65535 alphaMax=65535` — crisp whole beech (40y), sky, ground, shadows, scale figure |
| `mcp-2-idle-recapture.webp` | `914x705 WEBP`, `50,650 B`, `24,210` colors, `alphaMin=65535 alphaMax=65535` — non-blank idle recapture (0 rAF running) matching step 0 |
| `mcp-3-bare-side.webp` | `914x705 WEBP`, `51,622 B`, `12,618` colors, `RMSE vs whole/front = 6004.29 (0.0916196)` (`self-check = 0 (0)`) — bare side wood view |
| `mcp-4-after-edit.webp` | `914x705 WEBP`, `51,020 B`, `24,258` colors, `RMSE vs step 0 = 3103.9 (0.0473624)` — visible lowered crown clearance (`/traits/form/crownClearFrac` `0.26 -> 0.17`) |
| `mcp-5-flowering-closeup.webp` | `914x705 WEBP`, `180,980 B`, `116,344` colors, `florets=25549`, `flowering.enabled=true` — Laurelin golden blossoms close-up |
| `ui-desktop-waiting.png` / `ui-desktop-connected.png` | `1280×900`: `Waiting for AI…` with code + copy controls + guide → `AI connected` with code/copy/guide hidden and `Disconnect` kept |
| `ui-phone-waiting.png` / `ui-phone-connected.png` | `390×844`: `Waiting for AI…` → `AI connected`, code hidden, `overflow=false`, 0 console/page errors |

Also verified live:
- Copied setup prompt matches the exact connect-and-wait contract (`R2`).
- `set_tree_metadata({ common_name: "Yoshino cherry" })` updates Studio's header badge immediately (`R4`).
- `publish_to_library` without `confirm` returns `status: "incomplete_draft"` with `missing_fields: ["author", "licence"]` without popping open the Publish dialog (`R4`).
- `select_preset({ id: "laurelin" })` returns resulting `age`, `seed`, `carried_over_draft: { has_metadata: true, ... }`, and `floret_instances: 25549` (`R4`, `R5`).
- `Disconnect` + `Start live session` resets connected state and shows a fresh session code until verified (`R3`).

## Automated Checks (`R6`)

- `cargo fmt --check`: pass
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: pass (2 passed, 0 failed, 1 ignored)
- `cargo test --profile ci -p telperion-render --lib compile_size`: pass
- `cargo test --profile ci -p telperion-render --lib -- --test-threads=1`: pass (262 passed, 0 failed, 3 ignored)
- `npm run render:build`: pass
- `npm run typecheck`: pass (0 errors)
- `npm test`: pass (44 test files, 384+ tests passed, 0 failed)
- `npm run build && node scripts/artifact-budgets.mjs`: pass (all `dist/` ceilings unchanged and green)
- `npm run site:build`: pass
- `npx wrangler deploy --dry-run -c workers/mcp/wrangler.mcp.toml`: pass (`118.28 KiB / gzip: 18.66 KiB`)
