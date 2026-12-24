"""The steps' light with one part of the leaf's light switched off at a time:
light.py <steps> <what...>. Puts the shader back at the end."""
import os
import subprocess
import sys

S = "crates/telperion-render/src/shaders/foliage.wgsl"
SHADOW = "u.sun.rgb * min(sunlight_at(world, receiver, in.clip.xy), ss.y)"
SCREEN = "let ss = screen_occlusion(in.clip.xy, world);"
THROUGH = "    let through = leaf_scatter(n,eye,sun,incident,behind,transmittance,u.canopy.z);"
NONE = "let ss = max(screen_occlusion(in.clip.xy, world), vec2f(1.0));"
END = "    return vec4<f32>(tone(radiance + veil(world)), alpha);"
show = lambda x: [(END, "    radiance = vec3f(" + x + ");\n    return vec4f(0.5 * radiance, alpha + 0.0 * tone(radiance).x);")]
R = {
    "asitis": [],
    "inside": [("    @location(0) normal: vec3<f32>,\n    // Undis", "    @location(0) @interpolate(perspective, centroid) normal: vec3<f32>,\n    // Undis"),
               ("    @location(2) coord: vec2<f32>,\n    @location(3)", "    @location(2) @interpolate(perspective, centroid) coord: vec2<f32>,\n    @location(3)")],
    "insideeye": [("    @location(0) normal: vec3<f32>,\n    // Undis", "    @location(0) @interpolate(perspective, centroid) normal: vec3<f32>,\n    // Undis"),
               ("    @location(2) coord: vec2<f32>,\n    @location(3)", "    @location(2) @interpolate(perspective, centroid) coord: vec2<f32>,\n    @location(3)")] + show("max(dot(geometric, eye), 0.0)"),
    "noshadow": [(SHADOW, "u.sun.rgb * ss.y")],
    "noscreen": [(SCREEN, NONE)],
    "neither": [(SHADOW, "u.sun.rgb"), (SCREEN, NONE)],
    "normal": show("max(dot(geometric, sun), 0.0)"),
    "lit": show("max(dot(lit, sun), 0.0)"),
    "eye": show("max(dot(geometric, eye), 0.0)"),
    "shadow": show("sunlight_at(world, receiver, in.clip.xy)"),
    "screen": show("ss.x"),
    "contact": show("ss.y"),
    "depth": show("1.0 - unit.crown_depth"),
    "colour": show("colour * 5.0"),
    "nothrough": [(THROUGH, "    let through = vec3f(0.0);")],
}
kept = open(S).read()
try:
    for v in sys.argv[2:]:
        t = kept
        for a, b in R[v]:
            assert t.count(a) == 1, a
            t = t.replace(a, b)
        open(S, "w").write(t)
        print("==", v, flush=True)
        subprocess.run(["bash", os.path.join(os.path.dirname(__file__), "away.sh"), sys.argv[1], "1"])
finally:
    open(S, "w").write(kept)
