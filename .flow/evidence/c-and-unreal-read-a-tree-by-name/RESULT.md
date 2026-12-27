# C and Unreal by name: what was run

27 Dec 2026, on the owner's desktop, Unreal Engine 5.9.

## Unreal

The checks are `scripts/ue-visual-qa.sh --tree-checks`, each in an editor of its own, at `f595ced88`.

| Check | Passed | Failed |
|---|---|---|
| Families | 11 | 0 |
| Blossoms | 8 | 0 |
| Autumn | 7 | 0 |
| Picture | 5 | 0 |
| Levels | 25 | 0 |
| Pose | 11 | 0 |
| Years | 109 | 0 |
| Wind, with the change planned in R7 | 1 | 3 |
| Wind, the plugin before this work (`6acd77ac6`) | 4 | 0 |
| Wind, with that change taken out | 4 | 0 |

**R7 was dropped.** Three trees, the second turned by a quarter, the third turned by its parent only for the last of the three measurements. With the wind at 90 degrees the limbs' tips of the plugin before this work move by (120.8, -2.2), (115.3, -3.8) and (120.8, -2.2) m, summed over the limbs, in the world's X and Y. With the change the second tree moved by (-5.3, -122.4): the solver already turns the wind by the body motion the plugin gives it, and the change turned it again.

After it was taken out, Wind, Pose and the packaged game ran again. The other six checks did not: the edit only concerns the wind's direction and strength.

**A packaged game** (`RunUAT BuildCookRun`, Linux, Development, offscreen) cooks, starts and passes its steps: a cherry of 12 years grows, two parameters change by name, a year is added and the family says 15, the wind at 90 degrees bends the tree toward +X, a bough is cut and falls 760 cm, the tree is moved by 4 m, and three blows fell it. Before the change to the default materials the cook stopped with a crash. The game was a throwaway project and is not kept.

**Another library.** A plugin built for interface version 3 with the library of version 2 logs one error with both numbers and grows nothing.

## Rust and C

`cargo test --profile ci -p telperion-ffi`: 37 passed. `generation_limit_guard`: 2 passed. The C++ program `ffi_smoke.cpp` compiles with `-Wall -Wextra -Werror` and passes.

The header test was tried on eight deliberate errors, seven in the header and one lost export, and found each.
