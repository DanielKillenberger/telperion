# Drawing one term of a leaf's light at a time

Used on 24 Dec 2026 to find why coarse steps of needles are too bright with the sun behind the eye. Run from the root of a checkout, on a card:

```sh
git apply .flow/evidence/a-shoot-keeps-its-steps-of-32-and-128-triangles/light-terms/element_steps.patch
telperion-heavy 7 --card --threads 4 -- python3 .flow/evidence/a-shoot-keeps-its-steps-of-32-and-128-triangles/light-terms/light.py spruce3,pine2 normal eye shadow
```

- First argument: the steps to measure, as the test names them, tree and level (`spruce3`). The patch lets the test take only those, and `AWAY=4` draws them four times farther away (`away.sh`).
- Then what to draw. `normal`, `lit`, `eye`, `shadow`, `screen`, `contact`, `depth` and `colour` draw that one term in place of the picture. `noshadow`, `neither` and `nothrough` leave a part of the light out. `inside` reads the normal inside the needle, `insideeye` shows what it then is.
- Each row is how far the step stands from the finest level, as a share of the finest's brightest channel, then the finest's own value.
- `light.py` changes `foliage.wgsl` while it runs and puts it back at the end. Undo the patch with `git apply -R`.

What it showed: shadow, shade and colour of a step are those of the finest shoot, and only the normal differs. On needles thinner than a pixel the shader reads it at the pixel's centre, outside the needle.
