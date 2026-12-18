# Axillary leaf fascicles

At zero expansion, the WebAssembly build produced identical surface, foliage,
structure and flower outputs, including limb IDs, for all 12 shipped families
at age eight with their own seeds. The comparison against e33c4a721 hashed the
typed array bytes with SHA-256, then hashed their enclosing JSON with each
array replaced by that digest. The new default value appears in generated
catalogue metadata. Shipped preset source tables are unchanged.

```text
ordinary 1095 cd9bd97bbb17a19ac622bdf8e0ff7ad1f0e3abd692f4cc6c4ef614f52f306166
oregon-white-oak 1103 7defb9bce20220e5830c82fbab3b6f10889234ae6a6e65823c6fbee3c9828fbd
norway-spruce 271 7e370c2ddf143bb7863e8e41d629140fc91ca03bae1b95e216cca8e9446b924d
scots-pine 395 57d9b93ac5c047a628e0460fc98ffae9573a3799c15e00bf6bd06064e5ce4c05
japanese-maple 1618 5a783bcaeed7bf24c1c4621914a860b730bfd6c30eeceff368003d8665a07e44
european-beech 1866 17df6042474aab7891030d06540459f8b9be3920646af00ece562ad0e61454a1
silver-birch 1052 9ff04208c64db7a2eaa4d308ebcac7916ce62ed1466ffbb665eac0286fcd8197
weeping-willow 831 911e58d50b18a304bc04f5a7709c2acddc5cf7f0dc5a74b9a9af31efbd99a5fc
date-palm 3250 d619283037794bdc2244a1a0fee2e4a932671570767e95093578d9251b1256b7
yoshino-cherry 1288 67aac4b0aa6141c9525d79cb1155bc374cc7ad2c6ee3f1ce0224807978cc4045
telperion 2914 d748f71c5015ea2619a502c1c4478099fc19d84812ef009713fa6e5bf70df5f4
laurelin 1969 ad5743d3f37a03d48b66f06a5a4b5b97254b230db064cd50076fd0f882c2816d
```

## Size and checks

The initial Wasm grew 4,143 bytes. The final package measured 1,320,134 bytes
(2,437 smaller than the base) after replacing the dedicated fan slot sort with
ordered insertion. A spray has at most 144 slots. The base stays first and
equal heights retain segment and location order. Three.js stayed at 15,973 bytes.

Both guards, 140 focused tests of foliage, opposite attachment, spray detail
and catalogue entries, ten identity and reference checks, package build,
artifact budgets, type checking and 674 Node tests passed. The host deferred
the full workspace gate to integration while five builders shared the machine.

## Gallery

Run the ignored `axillary_gallery` test in telperion-render with
`FASCICLE_GALLERY` set to an absolute output directory. Acquire the GPU lock
before entering the two-thread 8 GB queue. These synthetic leaf studies share
the same shrub form to isolate the effect on the shoot. The Larch and Cedar
studies use spiral placement, Rosemary and Lavender opposite pairs. The
rosette leaf capacity of 0.001 resolves individual primaries as in the
leaf felt study. No rosette fronds are present.

[Rosemary](rosemary.jpg) shows 0, 0.5 and 1 at two distances.
[Other studies](studies.jpg) show Lavender, Larch and Cedar in rows,
each with 0 and 1 at close range then 0 and 1 for the whole specimen.

The 18 matched 1024 × 1024 PNGs are in the local evidence directory under
`raw/{rosemary,lavender,larch,cedar}-{whole,detail}-{0,1,2}.png`, with step 1
only for Rosemary. NVIDIA GeForce RTX 3080, native Studio renderer. I rejected
the first coarse elements because faceting masked the needle outlines. The
finer captures show tuft growth between the primary planes, especially in the
inner sprig. The regular primary tips remain conspicuous in side view. The
no-default-features library suite passed 183 tests with four ignored.

## Review regression checks

With an appressed, flat Norway spruce at age eight, the first build refused
`axillaryFlush = 1e-15` with a foliage anatomy geometry error. European beech
also failed at `1e-80`. The same Wasm cases now succeed with the original
element below float resolution. Studio on headless NVIDIA WebGPU loaded a
seed-7 eight-year European beech at 0 and 1 with 2,218 foliage instances in
both views. Both recipes round-tripped. Legacy hydration supplied zero. The
session browser lacked a WebGPU adapter.
