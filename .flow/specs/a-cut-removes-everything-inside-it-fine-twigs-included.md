---
id: a-cut-removes-everything-inside-it-fine-twigs-included
title: A cut removes everything inside it, fine twigs included
---

## Goal

`GrowthSession::cut` promises to "remove every part of the tree inside `region`, as the committed year draws it in summer" (`crates/telperion-core/src/mesh.rs`). It severs the limbs, but the fine twigs drawn from a limb outside the region keep their full length and stand inside it. Somebody who cuts a tree in the Studio sees up to 1.9 m of twigs above the plane. The launch film's cut shot needs it right.

Reported by the film build on master 21a167083, Sargent cherry, age 26, everything above a plane removed: at 2.4 m the tallest drawn wood is 3.73 m, at 3.0 m it is 4.54 m, at 3.6 m 5.55 m, at 4.3 m 6.01 m. The overshoot follows `/traits/form/twigReachM` (reach 1.26 leaves 4.54 m at the 3.0 m plane, 0.8 leaves 3.99 m, 0.3 leaves 3.46 m).

## Acceptance Criteria

- **R1:** The report is reproduced by an ordinary test on the drawn tree, red on the base, before anything changes.
- **R2:** After a cut, no drawn wood, leaf, flower or fruit has its foot inside the region, and no drawn wood reaches farther into it than its own radius, at the committed age in the summer pose. Tested for a plane at four heights, a sphere and a box, on the cherry, the oak and a conifer.
- **R3:** A twig that crosses the boundary ends there with a cut face, like a severed limb. A twig that starts inside is gone. Twigs outside the region are unchanged to the byte. (Replaced by R7.)
- **R4:** The years after the cut grow on from it: wood that was removed does not come back at full length the next year, and new shoots are ordinary growth.
- **R5:** Every consumer sees the same cut tree: the Studio, `ForestRenderer`, the Unreal plugin through the C interface, export, picking and wind. This follows from the one pipeline; the pull request shows it for the Studio and one other.
- **R6:** An uncut tree is byte-identical and no slower.
- **R7:** (replaces R3; host, 23 Dec 2026) A twig that crosses the boundary ends there with a cut face, like a severed limb. A twig that starts inside is gone. Every twig outside stands exactly where the same standing limb would put it without the record; its thickness may differ in the last digit.

## Boundaries

- No new parameter and no species branch.
- No filter in a renderer that hides twigs: the tree itself is cut.
- Leaves may hang into the region by their own length when their twig stands outside it.
- Healing, callus and disease of the wound are out of scope.

## Decision Context

- Checked by the host: the promise in `mesh.rs` and the severing loop in `pipeline/grow/engine.rs`, which tests the grown wood only. Not checked by the host: the figures above, and where drawn twigs are resolved from their limb.
- The builder proposes how the cut is remembered (the limb's twigs carry where they end, or the region is kept with the session) and brings it to the host before building it, with the memory it costs. A design that needs more than a small record per affected limb goes back to the host.
- **Why R7 replaces R3.** A cut takes weight off the limbs that stay, so they spring back and carry every twig on them along. No twig of a cut tree can match the uncut tree to the byte. R7 compares against the same cut limbs drawn without the twig record. Measured: on limbs no twig cut met, every node agrees to the byte (cherry 1,011 of 1,073 nodes, oak 4,239, spruce 50,689). On limbs that lost some twigs, the ones that stay agree within 1e-6 m in place and 4.2e-9 in relative thickness, because their shoot count is recovered from a rounded share.
- **How the cut is remembered** (host, 23 Dec 2026: "Go"). Fine twigs are not stored; each drawing lays them from the limb's key. The cut leaves one 16-byte record per twig it met (where it ends) and one 8-byte record per limb (the share of its shoots it keeps). The region is not kept, because limbs move with the seasons and with growth. The largest record measured is 925 twigs on 391 limbs, 18 KB, before the chords below. An uncut tree holds two empty lists.
- **A twig drawn as a straight chord is cut on its own path.** Below the detail floor a distant view draws a twig as one straight chord, which leaves the curved path the cut was measured on; a chord reached 7 cm past the plane. The cut's last pass tests the chords too and records where each ends, one 16-byte record per chord it meets.
- **A cut end carries a mark to the surface.** Fine wood ends in a closed bud, so a cut twig was drawn with one. `Node::cut` and `CurveRun::cut` tell the surface that the end is a flat face, on the processor and in both shaders. Severed limbs under 5 cm thick had the same fault and take the same mark.
- **A twig's wood goes by the metre.** Shoots are whole, so shortening one twig may cost no shoot. Its fine wood shrinks by the exact share, so a cut that meets a twig always reports carbon.
- **The limb is tested where it is drawn.** The severing loop tested the grown wood, not the drawn pose, and never the twigs; on the base that left wood up to 1.02 m inside. It now tests the drawn limbs in the summer pose, then their twigs, and repeats until neither meets the region, since each pass lets the rest spring back.
- **A cut twig stays a stub** (host). No growth rule was added; new shoots come from the limb.
- **The limb's wound follows the share of foliage it lost** (host: "by degree, not never"), through the response a severed limb already has. No parameter was added.
- **A limb that keeps a leafy stub keeps at least one shoot.** On the cherry cut at 0.6 of its height the leaves drawn fall 6% short of the leaf carbon in the year of the cut, because stubs of 1 to 6 cm cannot hold a whole shoot's leaves. Ten years on the gap is 0.2%.
- **A flower's foot is the foot of its stalk.** The instance is placed at the stalk's end, so a flower may stand inside by its stalk, as a leaf may by its length.
- **Left alone: a cut reshapes the oak's standing twigs.** On the base already, 3,556 of 4,175 twig internodes move by up to 3.7 cm at the 0.6 plane. The probable cause is the crown's tallest-limb figure feeding the twig law; that was read, not tested.
- **Left alone: a twig seats at its limb's nearest station.** When a sprout adds a station, a few twigs slide up to half a limb (3 to 10 cm). Uncut twigs do the same.

## Open Questions

None.
