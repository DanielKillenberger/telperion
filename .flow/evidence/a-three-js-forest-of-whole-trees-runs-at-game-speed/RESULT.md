# Whole-tree steps: what was measured

23 Dec 2026, RTX 3080, headless Chromium, WebGL, three.js 0.187, trees 40 years old, with the crown light of #338. Each step is seen from the nearest distance it is drawn at, a group 12 pixels wide. Run again with `trial/steps.mjs`.

## The steps in pictures

| Tree | Step, from | Triangles, crown + wood | Cover | Top off, pixels | Outline off | Light, with / against the sun |
|---|---|---|---|---|---|---|
| Norway spruce | 1.6 m, 200 m | 4,176 + 6,024 | 97.7 % | 0 | 1.6 % | 107 / 94 % |
| | 0.8 m, 100 m | 18,114 + 23,092 | 99.6 % | 1 | 1.0 % | 110 / 102 % |
| Scots pine | 0.8 m, 100 m | 1,614 + 2,528 | 100.6 % | 1 | 0.9 % | 108 / 106 % |
| | 0.4 m, 50 m | 5,052 + 7,036 | 99.4 % | 1 | 0.5 % | 110 / 109 % |
| Silver birch | 1.6 m, 200 m | 19,000 + 3,430 | 97.5 % | 2 | 1.6 % | 96 / 103 % |
| | 0.8 m, 100 m | 75,600 + 13,042 | 97.6 % | 2 | 1.1 % | 96 / 99 % |
| Yoshino cherry | 0.8 m, 100 m | 32,882 + 7,266 | 101.4 % | 1 | 1.8 % | 106 / 101 % |
| | 0.4 m, 50 m | 121,416 + 26,974 | 100.3 % | 2 | 1.0 % | 100 / 99 % |
| Oregon white oak | 0.8 m, 100 m | 6,664 + 6,254 | 103.7 % | 2 | 1.3 % | 107 / **117 %** |
| | 0.4 m, 50 m | 20,952 + 20,656 | 103.3 % | 1 | 0.9 % | 106 / **113 %** |

The bar: top within 2 pixels or 1.5 %, outline within 2 pixels or 2.5 %, cover 95 to 105 %, light within 10 %. Only the oak against the sun misses it.

## The reference for light

Light and cover are held to the tree drawn sharply, 32 to 64 times as fine each way, and not to the full tree at one pixel each. Drawn from afar in ordinary pixels the full tree is itself wrong: a needle is a tenth of a pixel wide, and the card reads its normal past its edge. Against the sun the pine comes out 187 to 208 % as bright as the sharp tree and the spruce 147 to 161 %; under Three.js's plain light both were near 300 %. The host settled this reference on 23 Dec 2026.

## Why birch, oak and pine were too bright against the sun

1. **Mostly the plain material.** Without light passing through leaves, a crown against the sun is nearly black, and small errors are a large share of it. With #338's light the birch fell from 27 to 3 % too bright and the pine from 25 to 6 %.
2. **What is left is shade inside a group.** With shadows switched off, the young oak is within 2 % both ways and the young pine's excess with the sun falls from 18 to 7 %. Leaves of one group shade each other. The one piece in their place cannot shade itself, so it stands in the sun a little more.
3. **It is not the hidden sky.** Each piece carries the mean of its leaves' shares, and with that share taken out altogether the oak still reads 112 %.

## Bare trees

A bare twig drawn from afar has the same fault as a needle: against the sun a bare young oak in full detail reads 210 to 215 % of the sharp one, and its steps 224 to 252 %. So the test holds a bare tree's height, outline and cover, and not its light.
