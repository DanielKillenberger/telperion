# The six species the owner called good enough: findings sorted (R7)

24 December 2026. The severe findings come from the test on ten trees (`.flow/evidence/the-check-learns-from-the-owner/TEN.md`), not from new judges. 26 severe findings are 16 different faults: 2 engine gaps and 14 still open. The frangipani's leaf tufts were a third gap until its spec, `a-dead-stem-end-bears-no-leaves`, was built and merged the same afternoon (#368); whether that mends this tree has not been looked at, so the fault is open again. The trees are not changed, so nothing is mended. For an open fault the line names the parameters to try; nobody has tried them, so "open" does not say whether the engine can do it.

The two gaps were proven with `gap.py`: 32 tries on the windmill palm and 24 on the crape myrtle, each row at both ends and at two values between, on the generator of this branch. The 56 tries took under a minute, and no judge was asked.

## Time and tokens

From the log of the session that sorted them (Opus 5.6). The six went through in one piece, so most of it cannot be told apart by species; a sixth is a share and not a measurement.

| Step | Time | New tokens | Written |
|---|---|---|---|
| Reading the findings, all six | 2.5 min | 28,000 | 4,000 |
| Proving the two gaps: windmill palm 32 tries, crape myrtle 24 | 3 min for both, under 1 min of it growing | 27,000 | 8,000 |
| Endings and result, all six | 1 min | 13,000 | 5,000 |

| Species | Measured for it alone | Share of the rest |
|---|---|---|
| Lime, acacia, rubber tree, frangipani | nothing | about 35 s, 7,000 new tokens each |
| Windmill palm, crape myrtle | nothing; about 1.5 min and 14,000 new tokens each for the gap, half of the pair | about 35 s, 7,000 new tokens each |

Not measured: the two judgements behind the findings, which TEN.md gives no cost for. A judge took 9,000 to 13,000 new tokens a species in sessions of ten (`scripts/tree-check/README.md`). Nothing was drawn anew for the four other species.

"At reach" for the acacia only means that neither judge named a severe fault.

"At reach" means that no move that was tried brings the tree closer to the photographs. It does not mean that no such move exists, and it does not mean that the tree is good enough: only the owner publishes.

## at reach: 1

### 066 Umbrella thorn acacia (*Vachellia tortilis*)

- no severe fault
- note, first judge: L:unsure:Fine tufts do not resolve the paired leaflets needed to confirm bipinnate form
- note, first judge: H:minor:Lower limbs lack some of the irregular hanging twig growth seen underneath
- note, second judge: L:minor:leaves read near as needle stars; should be feathery, twice-divided
- note, second judge: H:minor:a few thin corkscrew side branches; should be stiff, angular twigs

## not finished: 5

### 111 Small-leaved lime (*Tilia cordata*)

- **open** H, major: Repeated upswept projecting lobes replace the lime’s more continuous rounded crown (parameters to try: `apicalControl` 0.52 down, `crownArrest` and `insertionPaSlope`, so limbs rise and fill the crown)
- **open** B, major: Short blocky bark bands replace irregular lengthwise furrows following the trunk (repairable, not tried: `plateScale`, `plateCellScale` and `plateElongation`; the teak has the same fault, so one try answers both)
- **open** S, major: trunk 1.5 to 1.7 m at 72 years; should be about half that (not known: which row made the trunk 1.5 to 1.7 m thick at 70 years)
- note, first judge: S:unsure:Trunks measuring 148–171 cm at 72 appear unusually thick against the much older reference
- note, first judge: L:minor:Smooth leaf margins lack the fine teeth of small-leaved lime
- note, second judge: D:minor:long straight wiry twigs stick out between leaves; should be hidden in foliage
- note, second judge: L:minor:leaf edge without fine teeth; should be finely toothed

### 196 Pará rubber tree (*Hevea brasiliensis*)

- **open** B, major: Deep blocky fissures replace comparatively smooth mottled bark and a gradually flaring foot (parameters to try: `ridgeScale`, `furrowStrength` and `fissureStrength` down)
- **open** R, major: Repeated bright chevrons across leaflets replace naturally varied glossy surfaces (repairable, not tried: `veinContrast` and `cuticleGloss` down)
- note, first judge: D:minor:Loose hanging leaflets should overlap more in rounded terminal groups
- note, second judge: B:minor:thin claw-like roots lie on the ground; foot should widen gradually
- note, second judge: A:minor:limb base sits on the trunk like a stuck-on blob; should merge
- note, second judge: D:minor:leaves scattered evenly; should lie in layered umbrella-like sprays

### 086 Crape myrtle (*Lagerstroemia indica*)

- **open** W, major: Flowers concentrate inside and near the base instead of crowning exposed shoots (not known: fewer flower buds in the shade needs R2 of `flowers-sit-on-the-lit-side-of-a-branch-and-leave-the-shade`; one try with a low `flowering` first. The page's photograph shows some low clusters too, at shoot ends)
- engine gap F, major: Smooth rounded flower clusters lack the characteristic crinkled branching panicles (`a-petal-s-edge-can-be-crinkled`).
- **open** R, major: Winter twigs repeat upward hooks instead of branching with varied directions (parameters to try: `shootOrthotropy` 0.4 down and `boughUpturn` 0.4 down)
- **open** K, major: stems fused into one thick trunk; should part at the ground (repairable, not tried: `basalStoolSpread` 0.6 up, more stems from the ground)
- note, first judge: B:minor:Pointed radial roots replace the more subdued natural foot
- note, second judge: D:minor:leaves stacked in tight tufts on erect wands; should spread along twigs
- note, second judge: H:minor:winter limbs crowded with short upcurved shoots; should be open, long and forking

### 090 Red frangipani (*Plumeria rubra*)

- **open** H, major: Thin winding branches taper to wires instead of retaining stout fleshy forked ends (parameters to try: `primaryRadiusM` up, `wanderHi` and `wanderRadPerM` down)
- **open** W, major: Flower clusters occupy bare lower shoots instead of concentrating at leafy crown tips (not known: whether the low flowers stand on the same dead stem ends as the leaf tufts (R1 of `a-dead-stem-end-bears-no-leaves` lists them))
- **open** W, major: Leaf tufts surround the lower trunk where terminal rosettes should dominate (spec: a-dead-stem-end-bears-no-leaves is finished; the fault is a defect, or needs another try)
- **open** F, major: Flat repeated stars lack the curved overlapping petals and tubular buds of frangipani (repairable, not tried: `corollaFusion`, `petalCup` and `petalCurl` up)
- note, first judge: B:minor:Pointed exposed roots should merge more gradually into the foot
- note, second judge: W:minor:leaf tufts on the foot of the trunk; should be bare there
- note, second judge: K:minor:single trunk to knee height; should part almost at the ground
- note, second judge: B:minor:claw-like roots spread on the ground; foot should enter the soil plainly

### 174 Chinese windmill palm (*Trachycarpus fortunei*)

- engine gap B, major: Exposed woody trunk lacks the thick shaggy covering of interwoven brown fibres (`the-base-of-a-dead-leaf-frays-into-fibre-around-the-trunk`).
- **open** D, major: Rigid needlelike fan segments should bend and separate unevenly towards their tips (parameters to try: a bend and a droop of the fan's tips (`rachisArch`, `/element/curl`))
- **open** N, major: Wide gaps expose the crown centre where overlapping fans should crowd together (repairable, not tried: `rosetteFronds` 28 up and `rosetteDepth` 0.2 down)
- note, second judge: R:minor:pegs and fans clean and even; should be broken, split and irregular
- note, second judge: D:minor:lowest old fans stay flat and spread; should hang shrivelled and brown

## not judged: 0
