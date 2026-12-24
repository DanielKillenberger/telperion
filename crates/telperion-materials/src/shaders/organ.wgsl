// Match the cubic volume and moment response of bloom/fruit.rs. // FRUIT
// Project up into the plane normal to the pedicel, fading to a straight // FRUIT
// stalk where gravity and its axis coincide. // FRUIT
fn fruit_stalk(axis: vec3f, radial: vec3f, t: f32, stalk: vec2f, load: f32, size: f32) -> vec3f { // FRUIT
    let moment = load * size * size * size * stalk.y; // FRUIT
    let flex = moment / (moment + 0.025); // FRUIT
    let up = vec3f(0,1,0) - axis * axis.y; // FRUIT
    let arch = up * inverseSqrt(max(dot(up,up), 0.0001)); // FRUIT
    let bend = arch * (0.58 * t * (1.0 - t) * stalk.y); // FRUIT
    let button = radial * (1.6 * smoothstep(0.72, 1.0, t) * stalk.x); // FRUIT
    return (bend + button) * flex; // FRUIT
} // FRUIT

// A stalk's vertex as its surface coordinate names it, under the floret, or
// on the rachis, whose instance stands at `seat` in `frame` at `scale`:
// `share` of it has emerged, and it hangs a fruit of `fruit` the floret's
// size, `load` heavy at size one.
fn stalk_vertex(coord: vec2f, seat: vec3f, frame: mat3x3f, scale: f32, share: f32, fruit: f32, load: f32) -> Stalk {
    let code = u32(max(coord.y, 0.0) + 0.5);
    let ring = code / STALK_SIDES;
    let side = code % STALK_SIDES;
    if (coord.x < -1.5) {
        let s = rachis_vertex(seat, frame[1], scale, ring, side, coord.x < -2.5);
        return Stalk(mix(seat, s.at, share), s.normal);
    }
    var s = pedicel_vertex(seat, frame, ring, side, share);
    s.at += share * fruit_stalk(frame[1], s.normal, pedicel_ring(ring, share).x, u.stalk.zw, load, fruit * scale); // FRUIT
    return s;
}
