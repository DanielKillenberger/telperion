# Result: the renderer ships no shader comments

27 Dec 2026, on 087aa58b9, both modules built by `scripts/build-render.mjs` the same night.

| | Before | After | Change |
|---|---|---|---|
| Renderer module | 4,931,506 B | 4,751,384 B | −180,122 B (−3.7 %) |
| with brotli 11 | 1,198,324 B | 1,145,129 B | −53,195 B (−4.4 %) |
| Whole lines of comment in it | 2,527 (179,419 B) | 0 | |
| Comments behind code in it | 302 (5,943 B) | 302 (5,943 B) | |

**Same shaders.** The text handed to the device for each of the 48 sources in `shaders::all`, inspection and every variant among them, was written out before and after with blank space squeezed to one: the two files, 2,718,335 bytes each, are equal.

**The audit had said 271 KB and 61 KB.** It measured the module before #422 with every comment and all indentation taken out.

**In the repository.** `only_remarks_go` (`shipped.rs`) holds the rule. `every_shader_file_is_checked` compares each file without its remarks. `a_module_carries_what_its_stages_call_and_no_more` asked for a text shorter than its source, which no longer follows when the source has no comments; it now asks that no comment is left. The checked-in GLSL, WGSL and HLSL written from these sources did not change.

**Not run:** a page in a browser. The device is handed the same shaders.
