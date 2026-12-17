// Height derivatives are taken before any cut-face or LOD return in
// either renderer. Hashes use only rest-space coordinates.
fn cambial_skin(surface: vec3f, radius: f32, parent: ParentFrame, w: f32,
    tissue: f32, ridge: f32, normal: vec3f, world: vec3f, bend: f32, frame: BarkFrame) -> vec3f {
    let pixel = max(length(frame.dx),length(frame.dy));
    var height = 0.0;
    var phase = vec3f(0.0);
    let collar = tissue > 0.0 && radius > 0.06 && w > 0.0 && w < 1.0;
    if (tissue > 0.0 && radius > 0.045) {
        let p = vec3f(normalize(surface.yz)*radius, surface.x);
        // The two charts stretch in opposite directions over the skirt.
        // Let the folds carry that region, restoring bosses at both ends.
        var bosses = 0.0;
        if (w < 0.32) {
            bosses = bark_bosses(p,pixel)*(1.0-smoothstep(0.0,0.32,w));
        } else if (w > 0.68) {
            let q = vec3f(parent.surface.yz*parent.radius,parent.surface.x);
            bosses = bark_bosses(q,pixel)*smoothstep(0.68,1.0,w);
        }
        height = tissue*smoothstep(0.045,0.15,radius)*bosses;
        if (collar) { phase = compression_phase(p,w); }
    }
    let px = dpdx(phase.xy);
    let py = dpdy(phase.xy);
    let dw = fwidth(w);
    var slope = vec2f(dpdx(height),dpdy(height));
    var valley = 0.0;
    if (collar) {
        let eye = normalize(u.eye.xyz-world);
        let facing = smoothstep(0.35,0.85,abs(dot(eye,normal)));
        let rate = abs(px)+abs(py);
        let cycles = max(5.0*dw,max(rate.x,rate.y));
        let folds = tissue*smoothstep(0.06,0.18,radius)
            * bark_compression(phase,w,cycles,ridge,normal.y);
        let light = smoothstep(0.04,0.45,abs(dot(normal,u.sun_direction.xyz)));
        let gain = facing*light*(1.0-smoothstep(0.01,0.045,bend));
        let d = vec2f(dot(folds.xy,px),dot(folds.xy,py));
        let limit = 0.34*vec2f(length(frame.dx),length(frame.dy));
        slope += gain*clamp(0.044*radius*d,-limit,limit);
        valley = folds.z*mix(0.06,1.0,facing);
    }
    let limit = 0.75*vec2f(length(frame.dx),length(frame.dy));
    return vec3f(clamp(slope,-limit,limit),0.74*valley);
}

fn apply_cambium(skin: WoodSkin, relief: vec3f, world: vec3f, frame: BarkFrame) -> WoodSkin {
    var result = skin;
    if (any(relief != vec3f(0.0))) {
        result.sample.normal = relief_normal(skin.sample.normal,world,frame.dx,frame.dy,relief.x,relief.y);
        result.visibility *= 1.0-relief.z;
    }
    return result;
}
