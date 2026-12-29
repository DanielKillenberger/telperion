---
id: a-still-has-its-wood-as-fine-as-asked
title: A still has its wood as fine as asked, whatever was drawn before it
---

## Goal

A still shows the tree as finely as its size and distance ask, also when the same renderer drew a smaller or farther picture just before.

Who asked: the host, 29 Dec 2026, from the builder's finding while looking into a test that fails by chance.

## Background, measured on 29 Dec 2026

- The wood's buffers are sized from what earlier frames needed. A frame that needs more is drawn at the finest scale that fits, up to eight times coarser, and the next has the room. In a live view that is one frame. A still drew again only where wood was left out, not where it was coarser, and a still of two trees never did.
- The bare ordinary tree at 512 pixels after one at 64 had 45,529 triangles, and 105,173 when drawn again; 14 % of its pixels were others.

## Acceptance Criteria

- **R1** The first still after a smaller one is the settled one. A test draws 64 pixels, then 512, and fails without the change; so does one for two trees.
- **R2** The redraws are bounded, and a still that does not settle fails by name.
- **R3** The existing picture tests that change are listed, and whether a measurement rested on such a still.

## Boundaries

- Live frames are drawn as before. No stop is set on what a tree may ask: a view past what the device holds is still drawn coarser, and says so in its report.

## Decision Context

**Built, 29 Dec 2026.**
- `render` and `render_pair` draw until neither the camera's wood nor the shadow's is short of room that the next frame has (`headless.rs`, `settled`). Two draws are enough; an older reading still on its way can take one more. After four the still fails as `Unsettled`, with what the wood asks for and what it has.
- R1 allows a thousandth of the pixels to differ, where the fault moved 14 %. A Mac's card can draw one view twice and 94 pixels of it otherwise, which is another matter.

**Picture tests with a still that is drawn again now**, all of which pass: `smooth_bark::the_smooth_barks_hold_the_resolution_and_redraw_contracts`, `bark_distance::resolved_scales_survive_until_the_two_pixel_boundary` (12 stills each), `bark_relief::close_bark_shows_no_dotted_lines_or_holes` (6), `submit::a_submitted_tree_is_the_tree_the_core_counted` (2), and one each in `shot::a_shot_poses_the_frame_and_the_figure_leaves_when_asked`, `curve::the_device_surfaces_the_wood_the_cpu_reference_does`, `colour_cavity::cavity_cuts_sun_and_sky_and_ground_contact_needs_no_relief` and `bark_detail::smooth_grain_survives_the_walk_back_from_a_trunk`.

**Measurements.** The tree maker takes a tree's spray and then its bark with one renderer, and fits the bark's colour to that second picture. At its own places on nine shipped trees of at most 20 years, the bark's still was too coarse on four (beech, Japanese maple, Norway spruce, weeping willow): 10 to 37 % of the pixels differed, and the mean colour by at most 0.05 of 255. So the fitted colours stand. What a maker saw of the bark's edges and relief was coarser than the tree is. In the picture of all starts the sprays were too coarse on eight of the nine, by up to 33 % of the pixels and 0.92 of 255.

**Known weak spots.**
- The browser's own still (`web/look.rs`) has the same gap: it draws again only where wood was left out.
- Every still now reads the shadow's wood back too, one small wait on the device.
- `settled` in `tests/common/resolution.rs` and in `tests/grain.rs` draw each still twice for this fault, and need not any more.

## Open Questions

- Whether the browser's still is mended the same way.
