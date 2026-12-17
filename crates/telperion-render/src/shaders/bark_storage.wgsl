// Height derivatives are taken before any cut-face or LOD return in
// either renderer. Hashes use only rest-space coordinates.
fn cambial_skin(surface: vec3f, radius: f32, parent: ParentFrame, w: f32,
    tissue: f32, ridge: f32, up: f32, frame: BarkFrame) -> vec3f {
    let cycles = 5.5*fwidth(w);
    let pixel = max(length(frame.dx),length(frame.dy));
    var height = 0.0;
    var valley = 0.0;
    if (tissue > 0.0 && radius > 0.045) {
        let p = vec3f(normalize(surface.yz)*radius, surface.x);
        var bosses = bark_bosses(p, pixel);
        if (w > 0.001) {
            let q = vec3f(parent.surface.yz*parent.radius,parent.surface.x);
            bosses = mix(bosses,bark_bosses(q,pixel),w);
        }
        valley = tissue*smoothstep(0.06,0.18,radius)*bark_compression(p,w,cycles,ridge,up);
        height = tissue*smoothstep(0.045,0.15,radius)*bosses - 0.067*radius*valley;
    }
    let limit = 0.75*vec2f(length(frame.dx),length(frame.dy));
    return vec3f(clamp(vec2f(dpdx(height),dpdy(height)),-limit,limit),0.42*valley);
}

fn apply_cambium(skin: WoodSkin, relief: vec3f, world: vec3f, frame: BarkFrame) -> WoodSkin {
    var result = skin;
    if (any(relief != vec3f(0.0))) {
        result.sample.normal = relief_normal(skin.sample.normal,world,frame.dx,frame.dy,relief.x,relief.y);
        result.visibility *= 1.0-relief.z;
    }
    return result;
}
