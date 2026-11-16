# Verifying the top-down tree in stages, 16 Nov 2026

Owner, 16 Nov 2026: "I don't want to just throw shit at the wall. I think you can come up with a high confidence approach and verify it cheaply before getting it into 'production'" and, on stages 1 and 2, "yes start with that." Host's plan (Fable). The pass bars below were written at 14:30 on 16 Nov 2026, before any stage ran. All code is throwaway, outside the crates the candidate ships.

## The three open claims

- **A.** The totals of a tree and its limbs follow from traits (DESIGN.md, laws T1 to T4, L1 to L5).
- **B.** Going one level deeper does not visibly change the tree.
- **C.** Parts drawn to add up look grown, not constructed.

## Stage 1: check the paper

A codex review attacks DESIGN.md's laws and arithmetic. A second reader re-reads every coefficient DESIGN.md uses against its source page. Result: a list of errors, each fixed in DESIGN.md with the date, or none.

## Stage 2: claim A as a script, no drawing

A script takes a trait table and prints, for years 1 to 300, the tree's and the limbs' numbers.

- **P1, closure.** A limb's diameter and length come out of the laws alone at every year. No constant enters that DESIGN.md section 6 does not list.
- **P2, range.** Oak and spruce at 40, 80, 120, 200 and 300: height, trunk diameter and crown radius are compared with every measured range DESIGN.md section 4 holds. Pass: each inside its range. A miss is recorded with its size. Fail: any of the three off by more than 30% of the nearest edge of its range, after one round of corrections. A correction is a change of law or a sourced value, never a constant fitted to the miss.
- **P3, a species not looked at.** Scots pine (*Pinus sylvestris*): no preset, not used when the laws were written. One reader collects its traits from sources into `pine-traits.md`. Another collects measured height, trunk and crown by age into `pine-measured.md`. The script's prediction is committed before the host or the script's builder opens `pine-measured.md`. Same bar as P2, with no correction round.
- **P4, by degree.** Each trait times 0.7 and times 1.3, one at a time, on the oak: every output stays finite and moves in the direction written here beforehand. Taller potential height gives a taller tree. More sapwood per leaf gives a thicker trunk. A higher light limit c gives less leaf and a thinner trunk. Stiffer wood gives longer limbs. Denser wood gives shorter limbs. A faster leader gives a taller tree at 40 and the same height limit. The made-up tree of DESIGN.md section 8 gives finite numbers at every year.
- **P5, the two exact checks.** The tree at year y equals the tree at year 300 cut back to y, for every y. A limb computed alone equals the limb in the tree.

## Stage 3: claims B and C on one limb taken down to leaves

Not started. Its pass bars are written before it is built: the owner sees no change when the limb flips between distances, and its film over the years reads as growing to him. The host says first.

## Stop rule

Stage 2 failing after its one correction round, or stage 3 failing, ends the route; the group draw pinned on 16 Nov 2026 is next. Nothing enters the candidate before stage 3 has passed and a whole tree has been shown.

## Results

None yet.
