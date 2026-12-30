# From C and from Rust

For an engine that is neither JavaScript nor Unreal. The [table in the README](../README.md#where-to-import-from) shows the other ways in. Everything here grows on the CPU and needs no browser and no graphics card.

## C

`telperion.h` with the library `telperion-ffi`. There is no download; build it from this repository:

```bash
cargo build --release -p telperion-ffi
```

You get `target/release/libtelperion_ffi.so` and `libtelperion_ffi.a` (on Linux), and the header is `crates/telperion-ffi/include/telperion.h`. The Unreal plugin stands on the same library.

```c
#include <stdio.h>
#include <stdlib.h>
#include "telperion.h"

static void check(TelperionStatus status) {
    if (status == TELPERION_OK) return;
    fprintf(stderr, "%s\n", telperion_last_error());
    exit(1);
}

int main(void) {
    if (telperion_abi_version() != TELPERION_ABI_VERSION) return 1; /* another library than this header's */

    /* A silver birch with larger, looser leaves: a parameter is named by its path. */
    char *birch = NULL, *family = NULL;
    check(telperion_preset_family("silver-birch", &birch));
    check(telperion_family_change(birch, "{\"/element/length\": 0.09, \"/canopy/scatter\": 40}", &family));

    TelperionSession* session = NULL;
    uint32_t age = 0;
    check(telperion_session_create(family, 7, 20, &session)); /* seed 7, at most 20 years */
    check(telperion_session_step_year(session, 20, &age));

    TelperionMesh* mesh = NULL;
    check(telperion_session_build_mesh(session, age, 0.0f, 1.0f, 0, &mesh)); /* every twig, every leaf */
    TelperionWoodView wood;
    check(telperion_mesh_wood(mesh, &wood));
    printf("%u years, %u corners of wood\n", age, wood.vertex_count);

    telperion_mesh_free(mesh);
    telperion_session_free(session);
    telperion_text_free(family);
    telperion_text_free(birch);
    return 0;
}
```

```bash
cc tree.c -Icrates/telperion-ffi/include -Ltarget/release -ltelperion_ffi -Wl,-rpath,"$PWD/target/release" -o tree && ./tree
```

- Metres, Y up, right-handed. Wind comes in degrees: 0 blows toward +X, 90 toward +Z, as in npm.
- Every call that can fail returns a status, and `telperion_last_error()` says in a sentence what was wrong.
- A view points into the thing you asked for it and lives as long as that thing: a `TelperionWoodView` as long as its mesh, a `TelperionBakedMapsView` as long as its maps, whether the mesh still lives or not. What a `_create` or a `build` hands out is freed with the matching `_free`.
- **A family is text**: the JSON that the Studio downloads, npm takes and the Library serves. [The parameters](parameters.md) are listed by path. What is wrong is refused by its name.

| You want to | Call |
| --- | --- |
| start from a species | `telperion_session_create_preset("silver-birch", seed, max_age, &session)` |
| start from your own family | `telperion_session_create(family, seed, max_age, &session)` |
| open a saved tree or a downloaded file, older ones too | `telperion_family_open(document, &family, &seed, &age)` |
| get a species as a family | `telperion_preset_family("silver-birch", &family)` |
| change several parameters at once | `telperion_family_change(family, "{\"/canopy/scatter\": 40}", &changed)` |
| stand between two species | `telperion_family_blend(birch, oak, 0.5, &blend)` |

A family that is handed out is freed with `telperion_text_free`.

The interface has a version, today 2. Compare `telperion_abi_version()` with `TELPERION_ABI_VERSION` before anything else: a library of another version has other functions than your header.

## Rust

The crate `telperion-core`. It is not on crates.io, and its names carry no promise, also not at 1.0. Three features matter:

- `json`: `params::parse`, which reads a family from its JSON object. An engine that builds a `Family` in Rust does not need it.
- `geometry` (default): the wood, the leaves and the field. Without it the crate returns the grown tree and its structure, for an engine that draws its own geometry.
- `cuts` (default): `GrowthSession::cut`, for a tree that is cut and grows on. A drawn tree is parted without it.

1. **The family.** `Preset::SilverBirch.parameters()`, or `params::parse(&serde_json::Value)`. A preset's id in place of the parameters is refused by name. Set `family.skeleton.seed` and `family.age`, in whole years.
2. **Build once.** `mesh::build(&family)` returns a `TreeMesh`: the wood as indexed meshes (`SurfaceMesh`) and as curves, the leaves and flowers as an element with its instances, and the bounds of all of it. `mesh::drawn` leaves out the indexed wood, for a renderer that surfaces the curves itself. `pipeline::build(&family, Request)` returns the grown skeleton and, beside it, only what the request names, the structure and the occupancy grid among them.
3. **Or grow year by year.** `mesh::GrowthSession::begin(family)` holds the tree between years; `family.age` is the greatest age it can reach. `grow_to(age)` grows it, `drawn(at)` returns its meshes, `tree(at)` the `Tree` they are built from, for a program that draws its own bark and leaves (it builds none of the tree's meshes), and `cut`, `set_occluders` and `set_external_canopies` change what grows next.

   **Which `at` they take.** The tree stands as it is from the day its buds open until they open again, and any other day is refused. After `grow_to(10.0)` an oak takes 10.5, the winter that follows its tenth summer, and refuses 9.5: that winter still shows the tree of nine.

   **What time of year a whole age is.** `/bloom/displayPhase` and `/bloom/seasonAdvance` add up to it, as a share of the year from 1 January. Their defaults, 0.5 and 0, make it high summer, in full leaf. The Yoshino cherry's 0.26 is its blossom time, and `seasonAdvance` 0.5 makes an oak's a winter day.

`colliders::fit(&curve, Fit)` fits capsules to the trunk and the main limbs, `mesh::rigged(&family)` returns the mesh with its `MotionHierarchy`, and `crates/telperion-export` writes a tree as a glTF 2.0 file.

## What the tests hold

- **Parameters, never a name.** `a_native_entry_takes_parameters_and_a_seed_and_returns_the_trees_data_at_any_age` (`crates/telperion-core/tests/native_entry.rs`) grows the oak from parameter text; `a_preset_id_is_refused_and_its_parameters_build` is in `crates/telperion-wasm/src/generate/tests.rs`.
- **A year is a state.** The same test holds the oak at 20 on the way to 40 to the oak grown to 20 alone, to the bit.
- **A session's tree is the one it draws**, cuts among them: `a_sessions_tree_is_the_one_its_meshes_are_built_from` (`crates/telperion-core/src/mesh_tree_tests.rs`) builds the meshes from it again, to the bit.
- **The same tree on native and Wasm.** `native/wasm node buffers byte-identical` (`tests/parity.test.ts`), for the built-in species' structure through `pipeline::build`.
- **A tree past the machine is refused by name**, with the amount it needed. No count stands for memory: `a_wood_the_machine_cannot_hold_is_refused_with_its_bytes` (`pipeline/surface.rs`), `a_request_the_machine_refuses_is_recorded_with_its_stage` (`telperion-wasm`'s `live.rs`) and `generation_limit_guard`.
