    // Two skins of layered bark would pass the most a shader may inline
    // (`compile_size.rs`), and mixed they would ghost: its layers end at an
    // edge. So each pixel shows the limb or its bearer, and they meet along an
    // edge that wanders as a flake's does. The less the bark is layered the
    // more the edge scatters, until the two are mixed again.
    var side = in;
    // A face says there which cut it is, where bark says how hollow it lies. // CUT
    if (in.face > 0.0) { side.relief.x = 0.0; } // CUT
    var lay = frame;
    var foot = footprint;
    if (resolved > 0.0 && w > 0.001) {
        let layered = bark_layered(bark_furrow(bark_age(radius, max(in.radius_height_sky.y, 0.0))));
        let rest = vec3f(normalize(in.surface.yz) * radius, in.surface.x);
        let edge = 0.5 + 0.5 * peel_strands(rest, vec2f(31.0, 23.0), footprint);
        if (w > mix(bayer4x4(in.clip.xy), clamp(edge, 0.05, 0.95), layered)) {
            side.surface = parent.surface;
            side.radius_height_sky.x = parent.radius;
            lay = parent.frame;
            foot = parent.footprint;
        }
    }
    var mat = WoodSkin();
    if (resolved > 0.0) { mat = hero_skin(side, lay, foot, contact); }
