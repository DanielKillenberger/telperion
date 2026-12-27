# Redwood bark: sources and measurements, 27 Dec 2026

## Sources

- **Pace, chapter on phloem.** The secondary phloem of Sequoia sempervirens has alternating tangential bands of sieve cells, parenchyma and fibres. Fibre bands occur in Cupressaceae and are absent in Pinaceae.
- **Bold, Langer, Börnert and Speck 2020, Int. J. Mol. Sci. 21:3355 (giant sequoia).** Fibre layers one cell thick with thin-walled parenchyma between them, ruptured in the outer bark. Nothing on girth or tearing.
- **Coder 2019, tree anatomy manual.** Periderm with many phloem fibres comes off stringy, with few it breaks into small scales. Its table calls Sequoia bark mostly cork, against Bold and others.
- **conifers.org.** Dawn redwood sheds long narrow strips and greys with age. Coast redwood bark reaches about 35 cm, giant sequoia about 60 cm, both furrowed.
- **Not read.** Three pages refused or timed out, one of them Jupa 2024 on bark by age. How the bark changes with age is taken from photographs.

That girth growth splits the sheets along the grain is my inference from these, not a statement in one of them.

## Measured

- **Other barks.** Twelve shipped presets drawn at seed 7 on `e23b05cf5` and on this branch: eleven identical in the first run. The silver birch differed by one grey level in one pixel; two further runs of each build gave the old picture byte for byte.
- **Processor against card.** Largest mean difference over all mip levels 0.125 of 255 with fibres, 0.043 without.
- **Cost.** One 1024 map on the processor with 4 threads takes 720 ms with fibres, 315 ms without. Once per bark. On a shared machine, three runs each within 5 ms.
- **Pictures.** Dawn redwood seed 3; radius at 1.3 m 0.08, 0.40 and 0.86 m at 10, 40 and 100 years.
