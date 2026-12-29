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

**The shadow map is kept only when its wood's demand is read back** (review of #569, round 1, S1). A live frame's reading of the shadow's wood could still be on its way when a still asked for more: the still's own demand then went unread, its coarse map was kept as current, and all four draws found the same shortage. The camera's wood already had this rule. `a_still_after_a_live_frame_has_its_shadow_as_fine` failed as `Unsettled` in 12 of 12 runs before and passes in 12 of 12 since. A live frame whose reading is held up this way draws its map once more in the next frame.

**Picture tests with a still that is drawn again now**, all of which pass: `smooth_bark::the_smooth_barks_hold_the_resolution_and_redraw_contracts`, `bark_distance::resolved_scales_survive_until_the_two_pixel_boundary` (12 stills each), `bark_relief::close_bark_shows_no_dotted_lines_or_holes` (6), `submit::a_submitted_tree_is_the_tree_the_core_counted` (2), and one each in `shot::a_shot_poses_the_frame_and_the_figure_leaves_when_asked`, `curve::the_device_surfaces_the_wood_the_cpu_reference_does`, `colour_cavity::cavity_cuts_sun_and_sky_and_ground_contact_needs_no_relief` and `bark_detail::smooth_grain_survives_the_walk_back_from_a_trunk`.

**Measurements.** The tree maker takes a tree's spray and then its bark with one renderer, and fits the bark's colour to that second picture. At its own places on nine shipped trees of at most 20 years, the bark's still was too coarse on four (beech, Japanese maple, Norway spruce, weeping willow): 10 to 37 % of the pixels differed, and the mean colour by at most 0.05 of 255. So the fitted colours stand. What a maker saw of the bark's edges and relief was coarser than the tree is. In the picture of all starts the sprays were too coarse on eight of the nine, by up to 33 % of the pixels and 0.92 of 255.

**Known weak spots.**
- Every still now reads the shadow's wood back too: 0.24 ms more on a MacBook, 3.39 against 3.15 ms (medians of 20 stills each at 512 pixels, the same in three runs).
- The browser's own still (`web/look.rs`) is left as it is. It submits its tree for every picture, which starts the wood with all the room there is, so no picture before it can make it coarser. Read in a headless browser on the hawthorn's start: every picture at 512 pixels, first or later, after one of 64 or not, had its wood and the shadow's at the scale asked.

**The tests' own second drawing is gone.** `settled` in `tests/common/resolution.rs` and in `tests/grain.rs` drew each still twice for this fault. The tests of the four files that used them pass with one still.

**The card that draws one view otherwise.** The cavity test failed by chance on the MacBook only; on an RTX 3080 it passed 20 of 20 times (host), so it stays as it is.
