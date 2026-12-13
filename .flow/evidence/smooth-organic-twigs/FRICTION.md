# Friction — smooth-organic-twigs

- **13 Dec 2026, design.** Choosing the R1 approach. The spec names Hermite runs or finer stepping; both break rigid sprays, which nothing in the spec says. Finding that took a probe of spray length against internode length and two trial builds. About 60 minutes. A line in the spec's problem statement giving the spray's length and rigidity would have removed it.
- **13 Dec 2026, R3.** The spec's cause for the dotted ribbons (0.92 px under the diagonal pixel spacing) was not run before it was written. A coverage simulation showed a different cause. About 20 minutes, and the fix differs from what the stated cause implies.
- **13 Dec 2026, limit guard.** `generation_limit_guard` prints both whole inventories (95 KB) when one stale entry remains; the difference had to be parsed out of the assertion text. About 10 minutes. Printing only the entries that differ would remove it.
- **13 Dec 2026, no local GPU.** The Vulkan driver is down until the desktop restarts, so the ribbon change could not be looked at. R3 rests on CPU proofs and CI. Local setup, reported only.
