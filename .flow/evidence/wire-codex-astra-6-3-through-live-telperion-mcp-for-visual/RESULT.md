# Live gift design verification

On 19 December 2026 the MergeFoundry browser returned no WebGPU adapter.
Headless Chromium with the Vulkan flags from tests/browser/gift.mjs reported
NVIDIA and isFallbackAdapter=false. Used Vite, a fresh loopback Pages gift
backed by migrated D1, and the real wrangler dev MCP Worker. A scripted peer
intercepted only CHNL session setup and transport. It used InitiatorHandshake
and ChannelSession to exchange encrypted frames, then made tools/call
requests to the endpoint from the decrypted request. No production gift,
external broker or paid model call was used.

Two successive wishes reused one session. get_studio_state, select_preset,
set_tree_basics, apply_patch and capture_view all returned successfully.
The first immediate capture attempt had no image while the GPU was busy.
After waiting for drewFrame, the two explicit front captures returned WebP
images with 38,640 and 38,616 base64 characters. Inspected the tree capture
and screenshots at 1280×900, 390×844 and 375×812. The form stayed legible,
with the tree behind the lower sheet on phones. No failed requests, console
errors or page errors in the passing run.

The peer deliberately returned a conflicting age-58 Japanese maple.
Reading the draft back after two edits gave silver-birch, age 24, seed 109,
surface.cambialFluting 0.52 and material.barkRed 0.35. A browser POST of a
carving window returned 200. GET returned revision 3, relief 0.8 and an
identical family. Entered Face without selecting a photo. Automated tests
cover planting and readback through the unlisted and valley APIs.

Checked codex exec --help and codex features list locally. Runner tests
used an executable stub. The local TypeScript check and 65 focused tests
passed, including Studio MCP regressions.

After review, 67 focused tests passed. The browser proof was repeated with
an intentionally rejected first turn. The next session reported null metrics
for the empty meadow. Each successful turn ended with set_view bare and the
next inspection saw whole. Both captures, the draft and carving checks
passed again, with zero page or network errors.

## Repository gate

Both Rust guards, package build and artifact budgets passed. The full gate
started on 2a5968edb. The Rust inputs match the base exactly. Three GPU
assertions reproduced the [previous gift baseline](../interactive-schrottwichtel-gift-tree-designer-with-trunk/RESULT.md#full-gate-and-baseline)
before handoff to CI. Grazing bark measured oak mean 2.965222 and spruce
1.451339. The fallen log measured 0 left and 350 right. Foliage demand was
62,438 against the 64k fixture threshold. The renderer and those tests
are outside the requested scope. No assertion or limit was changed.

Gemini 4 Neon reviewed correctness, contracts, integration and security.
The second round reviewed eadc7ebe6 and returned SHIP with no open findings.
