# Result: the package traces a curve without drawing tables

27 Dec 2026, against 6acd77ac6. Native build, `ci` profile, one thread, on a busy desk (load about 50). Instructions repeat to 0.1 % and are what to read; cycles come from one run each and swing by several percent.

"Forest" is what `ThreeForest` asks for (wood, leaves, bark ages, steps down to 0.07 m), "motion" a moving tree (wood, leaves, motion), "mesh" what the engines and the Studio ask for, which keeps its tables.

| Tree | Request | Million instructions | Change | Cycles |
|---|---|---|---|---|
| Norway spruce, 30 | forest | 10,448 → 10,092 | −3.4 % | −7.4 % |
| Oregon white oak, 30 | forest | 3,223 → 3,129 | −2.9 % | −3.4 % |
| European beech, 30 | forest | 15,750 → 15,527 | −1.4 % | −1.8 % |
| Date palm, 30 | forest | 4,687 → 4,257 | −9.2 % | −9.4 % |
| Norway spruce, 30 | motion | 3,116 → 2,859 | −8.2 % | −11.7 % |
| Oregon white oak, 60 | motion | 3,379 → 3,133 | −7.3 % | −7.3 % |
| Yoshino cherry, 30 | motion | 1,832 → 1,754 | −4.3 % | −8.9 % |
| Norway spruce, 30 | mesh | 2,948 → 2,950 | +0.1 % | −2.6 % |
| Oregon white oak, 60 | mesh | 3,105 → 3,107 | +0.1 % | −2.6 % |

**Same to the byte.** In all nine, one digest each of the whole wood, leaves, flowers, steps, twigs, motion, motion rig, the curve's points and runs, and its box agree before and after; in the two "mesh" builds the clusters and fillets agree too. The digest is of the printed form of every number, which tells any two values apart.

**In the repository** `a_curve_without_its_tables_makes_the_same_tree` (`pipeline/steps/tests.rs`) holds the same for a fluted spruce and an oak with buttresses, with and without the wood.

**Not measured:** the seconds in a browser. The module runs the same code as Wasm.
