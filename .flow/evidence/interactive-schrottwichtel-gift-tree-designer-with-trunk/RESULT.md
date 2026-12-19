# A gift tree from a photograph

19 December 2026. Review the [willow and desktop planting](live-desktop-sheet.jpg),
[oak and phone planting](live-phone-sheet.jpg), [Obama](obama-sheet.jpg)
and [Harris](harris-sheet.jpg) sheets, and the [dummy A6 card](gift-card.png).
The superseded synthetic proof can be recovered from commit `33a3daabf`.
Keep local links and raw inputs out of shared logs and screenshots.

## Photograph to bark · R2, R5, R6

The native sheets read left to right. Both use a 45-year European beech and
the actual 512 × 512 map made by the browser.

| First | Second | Third |
| --- | --- | --- |
| Photograph | Relative depth, near is bright | Uncarved beech |
| Frontal relief | 47° oblique | 88° profile |
| Raking light | Wood-burned | Forest renderer |

These are public-domain US federal portraits from the White House, via
[Wikimedia Commons, Barack Obama](https://commons.wikimedia.org/wiki/File:President_Barack_Obama.jpg)
and [Wikimedia Commons, Kamala Harris](https://commons.wikimedia.org/wiki/File:Kamala_Harris_Vice_Presidential_Portrait.jpg).
Download the original JPEGs into the ignored `raw/` folder as `obama.jpg`
and `harris.jpg`. The SHA-256 digests in that order are
`744dd848fbb0584229169e01c4944664957c62495fb9e8af514a088ebca43e19`
and `69218c08f5834e8befba25bec00d83d70d68309cf0c96acaa436c034708882e0`.

Run from the repository root with the site dependencies installed.

```sh
export CARVING_STILLS="$PWD/.flow/evidence/interactive-schrottwichtel-gift-tree-designer-with-trunk/raw"
telperion-heavy 3 --threads 2 -- node tests/browser/gift-face.mjs \
  "$CARVING_STILLS" "$CARVING_STILLS/obama.jpg" "$CARVING_STILLS/harris.jpg"
telperion-heavy 4 --gpu 2 --threads 2 -- cargo test --profile ci \
  -p telperion-render --test trunk_carving -- --include-ignored --test-threads=1
```

Headless Chromium loaded the same local Face Landmarker and Wasm as the
gift page. It fitted 468 geometry landmarks, removed roll and tilt in the
depth plane, and added fine marks from local log contrast. The original
photograph never enters the API. Repeated exports produced byte-identical
RGBA and lossless WebP. Decoding preserved every byte. A shifted, enlarged
crop stayed inside the size limit too.

| Portrait | Locate and align | Relief and crop | WebP bytes |
| --- | ---: | ---: | ---: |
| Obama | 186 ms | 111 ms | 144,566 |
| Harris | 110 ms | 87 ms | 144,502 |

These are measured after the 331 ms local model startup, while the gate
was running. With a simultaneous live WebGPU run the totals rose to 339 ms
and 276 ms. The 300 ms target depends on load and device. Use a clear,
roughly frontal photograph. A single view estimates relative depth and
cannot recover occluded geometry. Raw photos stay local, but anyone can
see the processed likeness after planting.

The first pass overemphasized detail and left a ridge above the brow.
Rolling the forehead back to the hairline and reducing fine displacement
left the nose, cheeks and smile readable in relief. The profile changes
at the brow, nose and chin. Raking sun deepens the eye and nose shadows.
On furrowed willow the bark still cuts across features. Burn gives the
eyes and mouth stronger contrast. Likeness is a visual judgment.

The gallery checks both profiles against a grazing control. The regular
GPU tests clear the carving and require every original pixel back. They
compare rear views at matched subdivision, stream Mid and Hero trees,
and require the uncarved neighbour to stay byte-identical. The public
`ForestRenderer::set_tree_trunk_carving` is shared by native and web.
The change leaves the core crate and species presets untouched.

## Live planting · R1, R3, R4, R5

The MergeFoundry browser reached the fallback and returned no WebGPU
adapter. That check is inconclusive for rendering. The live proof uses
the repository's Vulkan flags in headless Chromium with local Pages,
D1, R2 and LOCAL_DEV. Follow [the runbook](../../../docs/gift-agent.md)
with two fresh local links, the photos above and `GIFT_STILLS_DIR`
under ignored `raw/`. Running `npm run test:gift` consumes **both** links.

Desktop uses 1280 × 900. The willow grows from a prompt, receives the
first portrait in two styles, is planted with a dedication, then appears
in the valley via the certificate's finder. The phone uses 390 × 844 and
375 × 812. The oak receives the second portrait, is planted without a
name, and is found in a different clearing. Reopening the first link on
a phone shows the saved certificate. The application now keeps the face
above the phone sheet, centres the certificate independently, and folds
the landscape controls when the viewer jumps to the tree.

## Print and session proof · R7, R8

After `npm run build`, `node --test scripts/test-gift-card.mjs` passed
both tests. The field grower and voxelizer produced wood and foliage.
Resvg rendered both print formats. jsQR decoded the exact dummy URL from
each. Every module centre matched the H matrix and all four quiet-zone
modules stayed white. A physical print and camera scan remain untested.

The focused suite ran 53 tests across seven files, including D1 lifecycle,
admin and one-time state checks, WebP framing, draft revision races, Mode A
success and error responses, direct and offline modes, two-peer encryption,
isolated handler, setup, portrait processing, finder and gate keys.
The partner request uses the opaque ID. The platform invite is returned
with no-store and never written to D1 or R2. A manually supplied direct
invite is a separate explicit setting. The local keyword designer needs
no model secret. Production credentials, a deployed desk and real relay
traffic were outside this rehearsal.

## Verification

- `npm run site:build` and `npm run typecheck` passed.
- `git diff --check origin/master..HEAD` passed on the reviewed code.
- On the reviewed code (`42c4f157b`) all three native tests passed, including
  the gallery. All 12 native portrait views and the uncarved control kept
  identical PNG hashes after clamping the texture samples at the mip edge.
- The final live run reported two model starts, no console or page errors,
  no failed network loads or HTTP errors, and two "Hot!" finder arrivals
  in the 256-tree scene. In the oak's clearing its face is in deep shadow
  and less distinct than in the design view. These are desktop Chromium
  viewport checks. Physical phones were not measured.
- Three Piniburger Gemini 4 Neon reviews requested changes. The second round
  cleared the findings at `42c4f157b`. The only later changes are evidence
  and spec filing. No deployment or merge.
