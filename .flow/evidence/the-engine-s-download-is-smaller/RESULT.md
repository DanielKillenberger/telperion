# A smaller engine

29 Dec 2026, on `9ca0cf257`: rustc 1.98.1, binaryen from npm as pinned, Node 26.13.1. Other work was using the machine.

| `dist/telperion.wasm` | Bytes | gzip -9 | Free under 2,000,000 |
|---|---|---|---|
| Before | 1,988,480 | 841,259 | 11,520 |
| After | 1,898,133 | 812,647 | 101,867 |
| Saved | **90,347** | 28,612 | |

## What was done

The standard library writes its sort out anew for each type and each order. In the module that ships, 73 pieces of it took 98,236 bytes; 13 pieces with 12,879 bytes are left.

- **Short lists** go to `math::sort_by`: faces of cuts, ends of limbs, stems that fall, a leaflet's rows, a twig's hull. It keeps equals in order, as the standard stable sort does.
- **Long lists** go to a sort that stays: a tree's flowers and the ends of a saw to `ranked`, the keys of the field's cells to the sort of plain numbers.
- **A crown's stages of growth**, one of 65,536 for each leaf, are ticked off in a table and not sorted.
- **Maps** made with `collect` sorted their pairs first. They now take them one by one (`math::mapped`).

Three sorts stay: whole numbers, whole numbers with a place, and the light of the leaves, where the order decides how a sum is rounded.

## The same results

Eleven presets at their own seed and at 7: wood, leaves, flowers, structure, steps, five moments of wind, the bark's and the leaf's maps, two fields, and three cuts one after another with saw, break and axe. All 22 are the same to the byte in the old module and in the one that ships. `node scripts/test-dist.mjs --same` passes. Exports and imports are the same 32 exports as before, and no error text was touched. Ferns and redwoods, which are no presets, were not compared.

Memory after one build of wood and leaves is the same in all 33 cases (eleven presets, three seeds). With every output asked for, it ends higher on some seeds and lower on others, by how the heap happens to lie:

| Tree, every output and two fields | Seeds | Mean before, MiB | Mean after, MiB | Higher | Lower |
|---|---|---|---|---|---|
| Date palm | 24 | 35.9 | 36.0 | 6 | 6 |
| Japanese maple | 8 | 98.9 | 99.9 | 2 | 0 |
| European beech | 8 | 111.2 | 111.2 | 0 | 0 |

## Speed

Instructions for one build in Node, in millions, counted by the kernel, with the optimising compiler from the start. The last three ask for more than wood and leaves, or for something else.

| Tree | Before | After | Change |
|---|---|---|---|
| Silver birch | 2,854.7 | 2,853.5 | 0.0 % |
| Scots pine | 12,256.3 | 12,261.0 | 0.0 % |
| Oregon white oak | 1,650.8 | 1,652.0 | +0.1 % |
| Yoshino cherry | 4,323.8 | 4,312.9 | -0.3 % |
| Date palm | 990.9 | 987.7 | -0.3 % |
| Cherry with its steps | 23,121.8 | 23,125.6 | 0.0 % |
| Birch, a field | 1,371.7 | 1,370.2 | -0.1 % |
| Cherry, a field | 3,868.1 | 3,858.8 | -0.2 % |

Clock, by turns in one process, at a load of 16 to 27 on 32 cores. The last column is the old module a second time and shows the noise.

| Tree | Builds | | Before, ms | After, ms | Before, again, ms |
|---|---|---|---|---|---|
| Silver birch | 40 | best | 302 | 292 | 298 |
| | | median | 340 | 343 | 336 |
| Scots pine | 12 | best | 1,431 | 1,389 | 1,407 |
| | | median | 1,516 | 1,556 | 1,490 |

An earlier run at a load of 50 scattered by more than 10 % between the two old columns and says nothing. Cuts were compared, not timed.

## Where the bytes were

Before binaryen, by the names in the module: 1,884,924 bytes of code and 193,376 of data.

| Crate | Bytes |
|---|---|
| `telperion-core` | 1,366,795 |
| Standard library, without sorting | 212,071 |
| Data | 193,376 |
| **Standard library, sorting** | **111,948** |
| `telperion-materials` | 56,576 |
| `serde_json`, `serde` | 38,918 |
| `telperion-wasm` | 28,544 |
| `libm` | 22,101 |
| Exports and other | 22,147 |
| The compiler's own functions | 19,436 |
| Memory allocator | 6,386 |

The largest functions, each with what was built into it:

| Function | Bytes |
|---|---|
| `clothe` | 29,235 |
| `bloom::inflorescence_opts` | 23,443 |
| `spray::build_composite_spray` | 22,933 |
| `placement::place_on_tracked` | 21,276 |
| `convert::limb_wood` | 19,146 |
| `twigs::append_carried_twigs` | 18,622 |
| `GrowthSession::commit_year` | 17,531 |
| `Arena::keep_dead` | 17,374 |
| `pinna::drawn` | 17,182 |
| `generate` | 17,174 |
| `drawn::outputs` | 16,557 |
| `steps::stepped` | 16,457 |
| `Standing::sample` | 16,130 |
| `steps::complete` | 16,069 |
| `convert::convert_parts` | 16,011 |
| `stage::field` | 13,441 |
| `bark::synthesize_height` | 13,366 |
| `pinnule::draw` | 13,318 |
| `build_proposal_with_reiter` | 12,789 |
| `WindSolver::set_tree` | 12,603 |
| `joined::sheet` | 12,570 |
| `saved::open` | 11,921 |

## What is left to take

None of it is done here. The first and the last were measured on the module from before this change.

| Step | Bytes | What it costs |
|---|---|---|
| Panics that only stop | 51,000, measured | The build would replace the standard library's panic functions by name after Cargo. A panic would still end in the same trap, and its words reach nobody in the browser today. But the step reaches into the module and must follow the compiler's names. A birch came out the same in as many instructions. |
| One set of maths functions | up to 18,000, not tried | Sine and power are there twice, from `libm` and from the compiler. The wind, the maps and a few places in the grower would have to call `libm`; native results may change in the last bit. |
| Shorter source paths | at most 10,700 of text, not tried | One flag for the compiler. Only the browser module's panic texts would change. |
| The sort of the leaves' light | about 5,000, not tried | It needs another way to the same order. |
| binaryen until nothing changes | 1,500, measured | More build time. |
