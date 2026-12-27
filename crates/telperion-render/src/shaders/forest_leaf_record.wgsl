// Works out, once a picture, what is the same all over each leaf the selection
// kept: `leaf_record` of it. Up to millions of corners and pixels a picture
// read these; those of a leaf past the end of the buffer work it out themselves.

@group(3) @binding(6) var<storage, read_write> records: array<LeafRecord>;

@compute @workgroup_size(64)
fn record(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) local: u32) {
    let at = (group.x + group.y * RECORD_ROW) * 64u + local;
    if (at >= draw_slot.count) { return; }
    let index = draw_slot.base + at;
    records[index] = leaf_record(packed[index]);
}
