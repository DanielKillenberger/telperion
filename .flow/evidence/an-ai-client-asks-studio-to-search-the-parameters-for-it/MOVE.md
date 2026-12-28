# The tree maker's move into its own crate changes no tree

28 Dec 2026. The solver before the move (`crates/telperion-tune/src/make/`) and
after it (`crates/telperion-maker`) were run on the same three species, each
with a first fit and one later step taken from a finished making's record. Both
took their time from a made clock that goes on one second with every batch of
trees, so neither run depends on how busy the computer was. The solved family,
its measures and what was kept of the start are the same to the byte (`cmp`):

| Species | Making | First fit | Later step |
|---|---|---|---|
| Quaking aspen | 2 | same | same |
| Colorado blue spruce | 8 | same | same |
| English oak | 11 | same | same |

Not compared: the drawn picture. The code that draws it moved without a change
of its numbers, and `crates/telperion-tune/tests/pictures.rs` still passes.

What the review of the series branch changed later (how a tree is taken up
again, and how a missing fruit is told) is outside the solver.
