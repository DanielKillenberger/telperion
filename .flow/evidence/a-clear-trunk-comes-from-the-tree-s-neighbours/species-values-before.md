# Each species' values before the clear trunks

One species can go back to what it had without the growth law being touched: set the rows below to "Before" in its file under `crates/telperion-core/presets/`, and delete those that were not set: such a row has its default. The crown comes nearer to the old one and not to the same tree, because the law itself has changed.

`crownClearFrac` and `crownClearStrength` no longer exist. In their place stands the closeness their pair becomes in a saved tree, bare^2 x (0.6 + 0.07 x strength).

Written from the preset files at `c61a2bcb0` (before) and on this branch (now).

## date-palm

Before: `crownClearFrac` 0.0, `crownClearStrength` 0, the default.

No row changed.

## european-beech

Before: `crownClearFrac` 0.295, `crownClearStrength` 11.0.

`limbLift` 0.05 has no successor: limbs stand by their load.

| Row | Before | Now |
|---|---|---|
| `/traits/form/apicalControl` | 0.12 | 0.05 |
| `/traits/form/apicalRelax` | 0.88 | 1.0 |
| `/traits/form/apicalRelaxHeightM` | 10.3 | 10.5 |
| `/traits/form/crownArrest` | 0.2 | 0.6 |
| `/traits/form/heightScale` | 40.0 | 120.0 |
| `/traits/form/lateralAngleTarget` | 1.0 | 0.2 |
| `/traits/form/neighbourCloseness` | 0.12 | 0.32 |
| `/traits/form/paAgingRate` | 0.0278 | 0.024 |
| `/traits/form/shootOrthotropy` | 0.04 | not set |
| `/traits/form/sympodialAbort` | 0.265 | 0.4 |
| `/traits/form/sympodialOrderDecay` | not set | 0.5 |

## japanese-maple

Before: `crownClearFrac` 0.37, `crownClearStrength` 8.

`limbLift` 0.23 has no successor: limbs stand by their load.

| Row | Before | Now |
|---|---|---|
| `/traits/form/acrotonyStart` | not set | 0.85 |
| `/traits/form/apicalRelaxHeightM` | 5.7 | 4.5 |
| `/traits/form/branchReadiness` | 2.12 | 1.2 |
| `/traits/form/crownArrest` | 0.32 | 0.5 |
| `/traits/form/fineShootLeafM2` | 0.022 | 0.011 |
| `/traits/form/heightScale` | 15.0 | 11.0 |
| `/traits/form/insertionRad` | 0.49 | 1.0 |
| `/traits/form/lateralAngleTarget` | 1.2 | 0.1 |
| `/traits/form/lateralPitchHi` | -0.36 | 0.0 |
| `/traits/form/lateralPlanarity` | 0.81 | 1.0 |
| `/traits/form/neighbourCloseness` | 0.16 | 0.3 |
| `/traits/form/shootMaxM` | 0.56 | 0.36 |
| `/traits/form/sympodialAbort` | 0.36 | 0.15 |
| `/traits/form/tropismHi` | 0.06 | 0.4 |
| `/traits/form/twigDroopHi` | 0.68 | 0.1 |
| `/traits/form/twigDroopLo` | 0.29 | 0.0 |

## laurelin

Before: `crownClearFrac` 0.59, `crownClearStrength` 12.

`limbLift` 0.22 has no successor: limbs stand by their load.

| Row | Before | Now |
|---|---|---|
| `/traits/form/lateralAngleTarget` | 1.15 | 0.65 |
| `/traits/form/neighbourCloseness` | 0.50 | 0.35 |

## norway-spruce

Before: `crownClearFrac` 0.08, `crownClearStrength` 6.0.

| Row | Before | Now |
|---|---|---|
| `/traits/form/apicalControl` | 0.7 | 0.76 |
| `/traits/form/apicalRelax` | not set | 0.0845 |
| `/traits/form/apicalRelaxHeightM` | not set | 16.0 |
| `/traits/form/boughUpturn` | 1.1 | not set |
| `/traits/form/insertionRad` | 0.74 | 1.1 |
| `/traits/form/lateralAngleTarget` | -0.75 | 0.1 |
| `/traits/form/lateralPitchHi` | -1.5 | 0.1 |
| `/traits/form/neighbourCloseness` | 0.01 | 0.25 |
| `/traits/form/shootOrthotropy` | 0.2 | not set |
| `/traits/wood/creepRatio` | not set | 0.7 |
| `/traits/wood/limbMoeShare` | not set | 0.28 |

## ordinary

Before: `crownClearFrac` 0.21, the default, `crownClearStrength` 0, the default.

| Row | Before | Now |
|---|---|---|
| `/traits/form/apicalControl` | not set | 0.35 |
| `/traits/form/apicalRelax` | not set | 0.9 |
| `/traits/form/apicalRelaxHeightM` | not set | 12.0 |
| `/traits/form/branchReadiness` | not set | 1.6 |
| `/traits/form/crownArrest` | not set | 0.4 |
| `/traits/form/heightScale` | not set | 120.0 |
| `/traits/form/lateralPlanarity` | not set | 0.1 |
| `/traits/form/neighbourCloseness` | 0.03 | 0.3 |
| `/traits/form/shootMaxM` | not set | 0.8 |
| `/traits/form/sympodialAbort` | not set | 0.35 |
| `/traits/form/sympodialOrderDecay` | not set | 0.7 |

## oregon-white-oak

Before: `crownClearFrac` 0.44, `crownClearStrength` 12.0.

`limbLift` 0.06 has no successor: limbs stand by their load.

| Row | Before | Now |
|---|---|---|
| `/traits/form/apicalControl` | 0.4 | 0.3 |
| `/traits/form/apicalRelaxHeightM` | 14.0 | 10.0 |
| `/traits/form/branchReadiness` | 1.98 | 1.7 |
| `/traits/form/budStockPerM` | 85.0 | 5.0 |
| `/traits/form/crownArrest` | not set | 0.25 |
| `/traits/form/neighbourCloseness` | 0.28 | 0.4 |
| `/traits/form/shootMaxM` | 1.2 | 1.7 |
| `/traits/form/sympodialOrderDecay` | 0.95 | 0.65 |
| `/traits/form/twigReachM` | not set | 0.55 |

## scots-pine

Before: `crownClearFrac` 0.688, `crownClearStrength` 12.0.

`limbLift` 0.085 has no successor: limbs stand by their load.

| Row | Before | Now |
|---|---|---|
| `/traits/form/acrotonyStart` | 0.6 | 0.85 |
| `/traits/form/apicalRelaxHeightM` | not set | 11.0 |
| `/traits/form/boughUpturn` | 0.72 | 0.3 |
| `/traits/form/branchReadiness` | 5.35 | 5 |
| `/traits/form/heightScale` | 43.0 | 66.0 |
| `/traits/form/insertionPaSlope` | 0.36 | 0.0 |
| `/traits/form/insertionRad` | 0.7 | 1.0 |
| `/traits/form/lateralPlanarity` | 0.14 | 0.5 |
| `/traits/form/neighbourCloseness` | 0.68 | 1.0 |
| `/traits/form/shootOrthotropy` | 0.17 | 0.12 |
| `/traits/form/sympodialAbort` | 0.497 | 0.2 |
| `/traits/form/whorlStrength` | 0.58 | 0.9 |
| `/traits/wood/creepRatio` | not set | 0.7 |
| `/traits/wood/lightHalf` | not set | 0.3 |
| `/traits/wood/limbMoeShare` | not set | 0.28 |
| `/traits/wood/pMax` | not set | 0.75 |

## silver-birch

Before: `crownClearFrac` 0.55, `crownClearStrength` 0, the default.

`limbLift` 0.22 has no successor: limbs stand by their load.

| Row | Before | Now |
|---|---|---|
| `/traits/form/apicalControl` | 0.64 | 0.6 |
| `/traits/form/apicalRelax` | 0.69 | 0.68 |
| `/traits/form/apicalRelaxHeightM` | not set | 18 |
| `/traits/form/branchReadiness` | 6.8 | 5.4 |
| `/traits/form/budStockPerM` | 10 | 3 |
| `/traits/form/fineShootLeafM2` | 0.019 | not set |
| `/traits/form/heightScale` | 47.0 | 70 |
| `/traits/form/lateralAngleTarget` | 1.18 | 0.9 |
| `/traits/form/lateralPitchHi` | -0.06 | 0.2 |
| `/traits/form/neighbourCloseness` | 0.18 | 0.38 |
| `/traits/form/paAgingRate` | 0.0145 | 0.012 |
| `/traits/form/shootMaxM` | 1.28 | 1.56 |
| `/traits/form/shootOrthotropy` | 0.06 | not set |
| `/traits/form/tropismHi` | 0.22 | 0.3 |
| `/traits/form/twigRadialScale` | 0.2 | 0.6 |
| `/traits/form/twigReachM` | 0.93 | 1.3 |
| `/traits/form/twigSlenderness` | not set | 480 |

## telperion

Before: `crownClearFrac` 0.8, `crownClearStrength` 0, the default.

`limbLift` 0.16 has no successor: limbs stand by their load.

| Row | Before | Now |
|---|---|---|
| `/traits/form/apicalControl` | 0.39 | 0.3 |
| `/traits/form/heightScale` | 27 | 33 |
| `/traits/form/insertionRad` | 0.5 | 0.9 |
| `/traits/form/lateralAngleTarget` | 0.94 | 0.8 |
| `/traits/form/neighbourCloseness` | 0.38 | 0.35 |

## weeping-willow

Before: `crownClearFrac` 0.48, `crownClearStrength` 8.0.

`limbLift` 0.2 has no successor: limbs stand by their load.

| Row | Before | Now |
|---|---|---|
| `/material/shootBlue` | 0.028 | 0.03 |
| `/material/shootGreen` | 0.074 | 0.12 |
| `/material/shootRed` | 0.092 | 0.105 |
| `/traits/form/apicalControl` | 0.47 | 0.3 |
| `/traits/form/apicalRelaxHeightM` | not set | 7.0 |
| `/traits/form/boughUpturn` | 0.28 | not set |
| `/traits/form/branchReadiness` | 4.65 | 4.0 |
| `/traits/form/budStockPerM` | 6.0 | 3.0 |
| `/traits/form/crownArrest` | not set | 0.4 |
| `/traits/form/fineShootLeafM2` | 0.034 | 0.06 |
| `/traits/form/fineShootLenM` | 0.085 | 0.1 |
| `/traits/form/heightScale` | 29.0 | 60.0 |
| `/traits/form/lateralAngleTarget` | 0.95 | 1.2 |
| `/traits/form/lateralPitchHi` | 0.24 | -1.5 |
| `/traits/form/neighbourCloseness` | 0.27 | 0.85 |
| `/traits/form/sympodialAbort` | 0.19 | 0.12 |
| `/traits/form/tropism` | 1.45 | 0.3 |
| `/traits/form/tropismHi` | 0.08 | 0.3 |
| `/traits/form/twigDroopLo` | 2.6 | 5.0 |
| `/traits/form/twigForkProb` | 0.08 | 0.0 |
| `/traits/form/twigLightSeek` | not set | 0.0 |
| `/traits/form/twigReachM` | 1.79 | 2.6 |
| `/traits/form/wanderHi` | 0.12 | 0.0 |
| `/traits/form/wanderRadPerM` | 0.16 | 0.12 |

## yoshino-cherry

Before: `crownClearFrac` 0.675, `crownClearStrength` 12.0.

`limbLift` 0.24 has no successor: limbs stand by their load.

| Row | Before | Now |
|---|---|---|
| `/traits/form/apicalControl` | 0.13 | 0.35 |
| `/traits/form/neighbourCloseness` | 0.66 | 0.7 |
