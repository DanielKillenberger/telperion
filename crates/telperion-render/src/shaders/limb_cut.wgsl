    // One call for the limb and its bearer: with the face, two would pass the
    // most a shader may inline (`compile_size.rs`).
    var skins = array(footprint, parent.footprint);
    var frames = array(frame, parent.frame);
    var side = in;
    // A face says there which cut it is, where bark says how hollow it lies.
    if (in.face > 0.0) { side.relief.x = 0.0; }
    var mat = WoodSkin();
    for (var k = 0; k < 2 && resolved > 0.0 && (k == 0 || w > 0.001); k++) {
        let skin = hero_skin(side, frames[k], skins[k], contact);
        if (k == 0) { mat = skin; } else { mat = mix_skin(mat, skin, w); }
        side.surface = parent.surface;
        side.radius_height_sky.x = parent.radius;
    }
