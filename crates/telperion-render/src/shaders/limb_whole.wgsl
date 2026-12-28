    // Written out here: behind a function of its own it cost a plane 0.6 ms of
    // a full screen (28 Dec 2026).
    var mat: WoodSkin;
    if (resolved > 0.0) { mat = hero_skin(in, frame, footprint, contact); }
    if (resolved > 0.0 && w > 0.001) {
        var bearer = in;
        bearer.surface = parent.surface;
        bearer.radius_height_sky.x = parent.radius;
        mat = mix_skin(mat, hero_skin(bearer, parent.frame, parent.footprint, contact), w);
    }
