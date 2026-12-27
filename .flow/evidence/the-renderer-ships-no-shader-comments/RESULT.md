# Result: the renderer ships no shader comments

27 Dec 2026, on 256db10a1 (master with #417, #426 and #428), both modules built by `scripts/build-render.mjs` the same night.

| | Before | After | Change |
|---|---|---|---|
| Renderer module | 4,867,199 B | 4,681,519 B | −185,680 B (−3.8 %) |
| with brotli 11 | 1,190,802 B | 1,136,756 B | −54,046 B (−4.5 %) |
| Whole lines of comment in it | 2,618 (185,233 B) | 24 (1,930 B), the `// INSPECT` lines code reads | |
| Comments behind code in it | 305 (6,045 B) | 305 (6,045 B) | |

**Same shaders.** The text handed to the device for each of the 49 sources in `shaders::all`, inspection and every variant among them, was written out before and after with blank space squeezed to one: the two files, 2,770,842 bytes each, are equal.

**The audit had said 271 KB and 61 KB.** It measured the module before #422 with every comment and all indentation taken out.

**In the repository.** `only_remarks_go` (`shipped.rs`) holds the rule. `no_shader_ships_its_comments` fails when a shader comes in with them again, as #417's new file did after a merge without a conflict. `every_shader_file_is_checked` compares each file without its remarks. `a_module_carries_what_its_stages_call_and_no_more` asked for a text shorter than its source, which no longer follows when the source has no comments; it now asks that no comment is left. The checked-in GLSL, WGSL and HLSL written from these sources did not change.

**Same pictures.** A silver birch of seed 7 (`headless`, 1024×1024) and the four stills of the 8-tree grove (`forest_grove`, 1280×720: near trees and far ones, in wind, and all with full detail) were drawn on the RTX 3080 by the binary of 256db10a1 and by this one. All five PNG files are equal, byte for byte. A second run of the old grove gave the same bytes again. The five were looked at: whole trees, shadows and ground.

**Not run:** a page in a browser. The device is handed the same shaders.
