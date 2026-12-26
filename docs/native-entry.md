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
    uint32_t count = telperion_param_count();
    float* family = malloc(count * sizeof *family);
    check(telperion_preset_params_by_id("silver-birch", family, count));

    TelperionSession* session = NULL;
    uint32_t age = 0;
    check(telperion_session_create(family, count, 7, 20, &session)); /* seed 7, at most 20 years */
    check(telperion_session_step_year(session, 20, &age));

    TelperionMesh* mesh = NULL;
    check(telperion_session_build_mesh(session, age, 0.0f, 1.0f, 0, &mesh)); /* every twig, every leaf */
    TelperionWoodView wood;
    check(telperion_mesh_wood(mesh, &wood));
    printf("%u years, %u corners of wood\n", age, wood.vertex_count);

    telperion_mesh_free(mesh);
    telperion_session_free(session);
    free(family);
    return 0;
}
```

```bash
cc tree.c -Icrates/telperion-ffi/include -Ltarget/release -ltelperion_ffi -Wl,-rpath,"$PWD/target/release" -o tree && ./tree
```

- Metres, Y up, right-handed. One exception: the centre from `telperion_session_crown_summary` is Z up. Its `(x, y, z)` is `(x, z, -y)` everywhere else.
- Every call that can fail returns a status, and `telperion_last_error()` says in a sentence what was wrong.
- A view points into the thing you asked for it and lives as long as that thing: a `TelperionWoodView` as long as its mesh, a `TelperionBakedMapsView` as long as its maps, whether the mesh still lives or not. What a `_create` or a `build` hands out is freed with the matching `_free`.
- `telperion_params_from_json` reads a family from JSON, such as the Studio's download.

**This interface will change before 1.0.** Today a family is an array of floats in the library's own order, and that order changes when a parameter comes or goes. Do not store such an array: keep the JSON. The array goes away and parameters are passed by name ([the plan](../.flow/specs/open/the-structure-of-1-0.md)).

## Rust

The crate `telperion-core`. It is not on crates.io, and its names carry no promise, also not at 1.0. Two features matter:

- `json`: `params::parse`, which reads a family from its JSON object. An engine that builds a `Family` in Rust does not need it.
- `geometry` (default): the wood, the leaves and the field. Without it the crate returns the grown tree and its structure, for an engine that draws its own geometry.

1. **The family.** `Preset::SilverBirch.parameters()`, or `params::parse(&serde_json::Value)`. A preset's id in place of the parameters is refused by name. Set `family.skeleton.seed` and `family.age`, in whole years.
2. **Build once.** `mesh::build(&family)` returns a `TreeMesh`: the wood as indexed meshes (`SurfaceMesh`) and as curves, the leaves and flowers as an element with its instances, and the bounds of all of it. `mesh::drawn` leaves out the indexed wood, for a renderer that surfaces the curves itself. `pipeline::build(&family, Request)` returns the grown skeleton and, beside it, only what the request names, the structure and the occupancy grid among them.
3. **Or grow year by year.** `mesh::GrowthSession::begin(family)` holds the tree between years; `family.age` is the greatest age it can reach. `grow_to(age)` grows it, `drawn(at)` returns it at any `at` within the last year grown, and `cut`, `set_occluders` and `set_external_canopies` change what grows next.

`colliders::fit(&curve, Fit)` fits capsules to the trunk and the main limbs, `mesh::rigged(&family)` returns the mesh with its `MotionHierarchy`, and `crates/telperion-export` writes a tree as a glTF 2.0 file.

## What the tests hold

- **Parameters, never a name.** `a_native_entry_takes_parameters_and_a_seed_and_returns_the_trees_data_at_any_age` (`crates/telperion-core/tests/native_entry.rs`) grows the oak from parameter text; `a_preset_id_is_refused_and_its_parameters_build` is in `crates/telperion-wasm/src/generate/tests.rs`.
- **A year is a state.** The same test holds the oak at 20 on the way to 40 to the oak grown to 20 alone, to the bit.
- **The same tree on native and Wasm.** `native/wasm node buffers byte-identical` (`tests/parity.test.ts`), for the built-in species' structure through `pipeline::build`.
- **A tree past the machine is refused by name**, with the amount it needed. No count stands for memory: `a_wood_the_machine_cannot_hold_is_refused_with_its_bytes` (`pipeline/surface.rs`), `a_request_the_machine_refuses_is_recorded_with_its_stage` (`telperion-wasm`'s `live.rs`) and `generation_limit_guard`.
