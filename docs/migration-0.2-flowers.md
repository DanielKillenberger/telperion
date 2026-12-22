# The flowers in the package output

0.2.0 grows flowers on a tree whose ages flower (Telperion, Laurelin and Yoshino cherry among the shipped presets), and the CPU entry (`TreeEngine.build` with `{ foliage: true }`) returns them beside the leaves (fn-294). Nothing a 0.1.4 reader used changed: `tree.foliage` is still the leaves alone, and its counts (`instances`, `leavesPlaced`, `biologicalUnits`) still count leaves.

## The new field

```ts
tree.organ?: { positions: Float32Array; indices: Uint32Array; leaves: Uint32Array; reference: LeafReference }
tree.diagnostics.organReference: LeafReference | null
```

- `positions`, `indices`: the flower mesh, three f32 a vertex and `u32` triangles, drawn once a floret as the leaf mesh is drawn once a leaf.
- `leaves`: three `u32` words a floret, the leaves' layout.
- `reference`: the box the florets' positions are quantised against. It is their own, not `foliage.reference`; the same object as `diagnostics.organReference`.

`tree.organ` is absent, never empty, where nothing flowers or no foliage was asked for, and `diagnostics.organReference` is then `null`. Asking for foliage on a flowering tree already paid for its flowers; there is no separate request flag.

## Decoding

A floret decodes as a leaf does, against the flowers' reference:

```ts
import { leafWords, leafTransform } from "telperion";
for (let i = 0; i < organ.leaves.length / 3; i++) {
  const m = leafTransform(leafWords(organ.leaves, i), organ.reference); // sixteen column-major floats
}
```

The family’s `/material/bloom*` rows give petal colour. Developing
organs additionally return `coords` (two floats per vertex, x = 2 for
skin) and `development` (one u32 per placement). Divide each byte by 255.
The low byte scales petals and stamens before transformation, the next
scales skin, then comes ripeness, then stalk emergence. Interpolate from
green to `/material/fruit*` pigment with ripeness. A rachis uses the high
bit of the third placement word and has no petal or skin geometry.

## In the field

Both fields, the CPU entry's (`{ field: { n } }`) and `telperion/field`'s, count a flowering tree's florets per cell (fn-316): `answer.flowers: Float32Array`, the florets whose seat lies in the cell at the sampled season, including set fruit, and `flags` bit 4 where there are any. Nothing a 0.1.4 reader used changed: the other answers are as they were, on the same grid. `telperion/field/voxelize`'s `Cubes` gains `flowers: Uint32Array`, cells drawn as flowers in place of foliage ([docs/field-package.md](field-package.md)).

## Petal shading

Studio and promoted Forest trees use the same petal shader. It varies the authored bloom colours across each flower and uses the same veins to change the surface normal and the amount of light passing through the petal. The colours and relief fade toward the original material as the petal shrinks on screen. The generated Unreal material header includes the evaluator. Engines that consume the mesh supply their own shading.

## Flowering and seating

Typed families also carry `bloom.flowering` and `bloom.axillaryShare`. Studio fills both with zero on older trees. Each accepts 0 to 1. Set the first to recruit natural flowering shoots and the second to favour distal leaf axils over their tips. Explicit age shares on an enabled supernatural tree override initiation. Old wood buds remain independent, and so do the side buds along young shoots (`bloom.lateralFlowering`). A flower's stalk has a width of its own, `bloom.pedicelWidth`, where it used to take `bloom.stamenWidth`. Studio gives an older tree its stamens' width there, so its stalks stay as thick as they were.

## Corolla shape

The three new `/bloom` parameters are required in typed families. Older saved trees load with zero for each missing value. Existing flowers keep their free petals. `corollaFusion` runs from 0 to 1 and sets the share of petal length that grows into a common tube. At 1 the tube reaches the rim. `bilateralSymmetry` runs from 0 to 1 and turns the first petal toward the underside of a tilted flower as the upper petals rise. With five petals this gives two upper lobes and three lower ones. `lowerLipScale` ranges from −0.5 to 1.5 and scales lower lobe growth in proportion to bilateral symmetry. It has no effect at radial symmetry.
