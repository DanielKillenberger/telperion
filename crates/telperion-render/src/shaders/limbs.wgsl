// The Studio tree's limbs and what each draws. Wood and leaves name their
// branch, and `rides` holds the limb that draws it now and the one that does
// at rest: they differ while a contact bends the branch at its own base
// (`WindSolver::waking`). A table of one entry names every limb by itself.
// `LIMBS` is the including stage's group.

@group(LIMBS) @binding(0) var<storage, read> limbs: array<LimbPose>;
@group(LIMBS) @binding(1) var<storage, read> rides: array<vec2<u32>>;

fn ride_of(branch: u32) -> vec2<u32> {
    let entries = arrayLength(&rides);
    if (entries < 2u) { return vec2<u32>(branch); }
    return rides[min(branch, entries - 1u)];
}

fn limb_of(branch: u32) -> u32 {
    return min(ride_of(branch).x, arrayLength(&limbs) - 1u);
}
