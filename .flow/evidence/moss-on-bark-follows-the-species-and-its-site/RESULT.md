# Moss on bark follows the species and its site

`/material/barkMoss` sets how much moss the bark carries: 0 none, 0.5 the look every bark had before, 1 a thick cover. A family that does not state it has 0.5.

The place of the moss is unchanged (`bark_weathering_eval`). `bark_moss_cover` in `material_math.wgsl` sets its amount: `1 - (1 - mask)^(4 * moss^2)`.

| Sheet | Shows |
|---|---|
| `acacia-and-oak.jpg` | The umbrella thorn acacia (66 of `species/two-hundred`, seed 7) before and at 0; the Oregon white oak before and at its unstated 0.5 |
| `date-palm.jpg` | The only built-in preset that changes: moss greened its old leaf bases, so its row is 0 |

Left of each pair, the shader without the new function; right, this branch. Oak: 0 of 810,000 pixels differ in both views. Acacia at 0.5: 1 pixel in each view, by less than 8/255.

Foot of all 11 species at 0.5 and at other values was looked at. Laurelin's golden bark carries green patches in its shaded folds; it keeps them, because an imagined tree has no site to judge by.

Studio in the browser (MergeFoundry's, WebGPU, 23 Dec 2026): "bark moss" under All Traits moves the oak's foot from bare at 0 to thick green at 1. The valley landscape page draws with the changed forest shader and logs no shader error.

Local gate on this Mac at 69480cce4 (`python3 scripts/gate.py`, four threads): 1,556 of 1,574 Rust tests, the package check, the core without geometry and 796 of 798 node tests passed. One failure was this change's (`suite::sweep`, the list of rows no walked preset moves) and is fixed in 497344281. The other 19, 17 of `telperion-render` and 2 node tests, also fail at the base ff4e117c5 on this machine; the 17 fail there with the same values, except a GPU timer that reads nonsense in both. Linux CI decides those.

Repeat a picture:

```sh
cargo build --profile ci -p telperion-render --example bark_close
MOSS=0 target/ci/examples/bark_close oregon-white-oak 7 out side=0.6,60,8,2.8,900
```

`FAMILY=<file>` draws a saved family, `FOREST=1` the forest's renderer.
