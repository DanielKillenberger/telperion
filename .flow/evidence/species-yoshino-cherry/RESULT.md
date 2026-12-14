# Yoshino cherry as a shipped species

> On `master` this summary stands alone. The stills, scripts and data it names are at `aef270243` on `goal/living-forest-cinema` (PR #226), under `.flow/evidence/species-yoshino-cherry/`: `git show aef270243:.flow/evidence/species-yoshino-cherry/<file>`.

Yoshino cherry ships as a value table at ABI id 8 and builds through
every catalogue consumer with no code naming it. It reads as a
low-forking, wide-spreading cherry with lenticel-banded bark and
five-petalled pale blossoms. It does not read as a Yoshino cherry in
full spring bloom: the engine cannot draw that yet, for the two reasons
under "Gaps". 13 and 14 Dec 2026.

## The tree

`tune` session `yoshino`, iteration 8, seeds 42, 1, 2 and 3 at age 40,
against `brief.json`:

| | mean | range over seeds | target |
|---|---|---|---|
| height | 7.15 m | 6.66 to 7.86 | 5.0 to 12.0 |
| crown width | 8.78 m | 8.24 to 9.65 | 6.1 to 15.2 |
| crown base | 1.10 m | 0.62 to 1.49 | 0.8 to 2.6 |
| width / height | 1.23 | 1.18 to 1.32 | wider than tall |
| dbh | 0.34 m | 0.31 to 0.36 | |
| leaf area | 63 m² | 54 to 70 | |
| nodes | 9,661 | 8,439 to 11,168 | |

The harness reports status `ok`, every target met. Seed 42 at the
still's level draws 15,630 curve points, 18,210 leaf instances and 4,620
florets in 924 umbels.

The shipped table measured on the same four seeds at the brief's other
ages: 3.09 m tall and 1.98 m wide at 7 (seed 42 draws 174 florets), and
6.91 m tall and 5.78 m wide at 20. The tree reaches its height by about
20 and then only spreads, 5.8 m to 8.8 m wide by 40.

## Stills

All drawn from `--preset yoshino-cherry` by [`stills.sh`](stills.sh) on
the GPU at 1024 × 1024, after the last change to the table, and each one
looked at. The figure is 1.8 m.

| still | what it shows |
|---|---|
| [01-sapling-age7](stills/01-sapling-age7.jpg) | the sapling at 7 years, seed 42: a 3 m whip with a few ascending laterals and its first flowers |
| [02-mature-summer-blossom](stills/02-mature-summer-blossom.jpg) | mature at 40, eye level: low fork, long ascending limbs, level spray ends, crown wider than tall |
| [02b-mature-summer-seed2](stills/02b-mature-summer-seed2.jpg) | the same view, seed 2 |
| [02c-mature-hero](stills/02c-mature-hero.jpg) | the default hero pose |
| [03-spring-blossom-leafless](stills/03-spring-blossom-leafless.jpg) | blossom with no leaf drawn: the stand-in for spring, and the evidence for gap 2 |
| [04-closeup-blossom](stills/04-closeup-blossom.jpg) | umbels of five-petalled white flowers with a pink eye on bare twigs |
| [05-closeup-blossom-leaves](stills/05-closeup-blossom-leaves.jpg) | the same among the leaves, as the engine draws it today |
| [06-closeup-bark-lenticels](stills/06-closeup-bark-lenticels.jpg) | grey-brown satin bark with horizontal pale lenticel dashes and red-brown patches |
| [07-closeup-root-flare](stills/07-closeup-root-flare.jpg) | the flare and the surface roots |
| [08-winter-bare](stills/08-winter-bare.jpg) | the bare skeleton, seed 42 |
| [08b-winter-bare-seed2](stills/08b-winter-bare-seed2.jpg) | the bare skeleton, seed 2 |
| [09-leaf](stills/09-leaf.jpg) | one leaf, face and edge: broad elliptic with a short point and a scalloped margin |

What the stills say against the brief, plainly:

- **Crown.** Spreading and wider than tall, limbs leaving low and
  arching out. It is open and layered in sprays, not the dense rounded
  umbrella of an old park tree, and the limbs carry long bare runs.
- **Bark.** The strongest part: horizontal lenticel banding on smooth
  grey-brown bark with a soft highlight. The red-brown patches are the
  peel rows and are stronger than on most real trees.
- **Roots.** A modest flare; the surface roots are thin and spidery
  rather than a buttress.
- **Blossom.** The flowers are right in kind: five petals, pale pink to
  white, darker eye, stamens, in umbels of five. At the close-up's
  distance the 14% petal notch is too small to pick out. The twigs they
  sit on are straight and thin.
- **Winter.** A credible broadleaf skeleton: one short bole, layered
  limbs, a rounded top. The finest twigs are straight and bristly.

## Gaps

None of these is faked by a row. The host decides which become specs.

1. **No season on the drawn path.** A drawn tree takes no season
   (`Request.season` is `None`), so blossom and summer leaf are drawn
   together and no still can show Spring, Summer and Winter as states of
   one tree. The spring still uses `overlay-leafless.json`
   (`canopy.size` 0, which draws no leaf instance), and the winter still
   uses the harness's `bare` view. Stills 02 and 05 show what ships.
2. **Blossom seats only at realized twig tips.** The grower gives one
   bloom seat to the end of each realized twig chain
   (`pipeline/grow/twigs.rs`, `tip_bloom`), so seed 42 carries 924
   umbels. A Yoshino cherry flowers from spurs along every branchlet and
   hides its wood. Still 03 is the evidence: white points at the spray
   ends on an otherwise bare tree. No `/bloom` or `/supernatural` row
   raises the seat count.
3. **Leaf mass per area is not cited, so the tree is small.** `lmaC`
   stays at the default 0.04615 kgC/m². It is the row that sets size:
   an earlier form at 0.0315 grew to 8.9 m by 10.1 m with 240 m² of
   leaf. No value for the species or a close congener could be read
   (ASHS PDF 403, OUP behind a challenge, Springer paywalled, one 2024
   paper with values only in a figure), and wood rows move only with a
   citation. The tree stops at 7.2 m, inside Wikipedia's 5 to 12 m and
   under NCSU's 9 to 12 m.
4. **Serration.** `/element/lobeCount` at its bound of 8 with a shallow
   depth draws symmetric scallops, not fine forward teeth (still 09).
5. **Congener wood.** `rhoDry` 470 and `moeGpa` 9.0 are black cherry
   (*P. serotina*) from the USDA Wood Handbook, Table 5-3a, read from a
   search excerpt because the PDF returned 403; `sapwoodRingsLo/Hi` 10
   are wild cherry (*P. avium*), Nocetti et al. 2012, read from the
   paper. A reader with the handbook should confirm the two numbers.
6. **Flowering sits under `/supernatural`.** It is the engine's only
   flowering switch; the host approved its use here on 13 Dec 2026.

## Checks

Rust under the `ci` profile, GPU tests through the lock and the Vulkan
wrapper with one test thread.

- `cargo fmt --all --check`: clean.
- `generation_limit_guard`: 2 passed, 1 ignored. `compile_size`: 2
  passed, 1 ignored.
- `catalogue_identity` 5 passed, `preset_values` 5 passed,
  `parameter_reference` 2 passed, `material_detail` 5 passed,
  `envelope_profile` 1 passed, `ground_reach` 1 passed and 1 ignored.
- `telperion-core --lib`: 579 passed, 0 failed, 37 ignored. Without
  default features, as CI runs it: 165 passed, 6 ignored.
- `telperion-export --test roundtrip`: 12 passed, with `yoshino_cherry`.
- `telperion-wasm`: 15 passed.
- `telperion-render --test conformance`: 5 passed, 1 ignored.
  `telperion-render --lib`: 283 passed, 3 ignored.
- `telperion-tune`, all eight test binaries: 27 passed.
- `telperion-render --test forest_catalogue` (new): 1 passed; every
  catalogue family places and draws in a `ForestRenderer`.
- `npm run build`, `npm run typecheck`: clean. `npm run test:dist`: 27
  cases built, the cherry at seeds 1, 7 and 42. `npm run test:three`:
  passed. `npx vitest run`: 52 files, 507 tests passed.
  `npm run test:bindings` (headless Chromium, no WebGPU): every check
  true.

Every Rust file that reads `CATALOGUE` or `IN_WORK` sits in a suite
above. Not run: the gate in either form (the host owns it), the rest of
the core and render integration tests, which name their presets,
`npm run site:build` and `npm run studio:export:verify`.

## Live Studio

**Inconclusive for the draw.** No file under `apps/` or `packages/render/`
changed, so the live harness rule does not bind, but the brief asks that
Studio builds the cherry. Served with Vite and opened at
`?species=yoshino-cherry&seed=42&age=40` in MergeFoundry's browser, Tree
Studio lists "9 presets" with "Yoshino cherry ✓" selected and the header
reads "Yoshino cherry 40y"; that browser has no WebGPU adapter and the
page then shows its "WebGPU couldn't access your graphics processor"
card. The fallback, [`studio-live.mjs`](studio-live.mjs) in headless
Chromium with the landscape rig's Vulkan flags, also got no adapter and
printed `INCONCLUSIVE`. What stands for Studio is the recipe and the
catalogue in the page, the Wasm entry test and the GLB round trip, which
are the calls Studio makes; a drawn frame in a browser is not shown.

## Artifact sizes

`node scripts/artifact-budgets.mjs` after `npm run build`, ceilings
only, since a local run has no base to read growth from:

| artifact | bytes | ceiling |
|---|---|---|
| `dist/telperion.wasm` | 1,059,125 | 1,338,000 |
| `dist/presets.js` | 102,036 | 200,000 |
| `dist/three.js` | 12,586 | 16,000 |
| `dist/telperion.js` | 2,544 | |
| `dist/voxelize.js` | 4,573 | |
| `dist/field.js` | 1,269 | |
| growth path, Brotli | 313,806 | |

## Reproduce

```
cargo build --profile ci -p telperion-render --example headless
.flow/evidence/species-yoshino-cherry/stills.sh
```
