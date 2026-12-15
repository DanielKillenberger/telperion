---
id: palmate-compound-and-fan-fronds
title: Palmate compound leaves and fan palm fronds
---

## Goal

A compound leaf in Telperion was pinnate only: `leafletCount` leaflets strung along `rachisLength`. Fan palms (*Washingtonia*, *Bismarckia*, *Sabal*, *Trachycarpus*) and palmate-compound broadleaves (horse chestnut, buckeye, baobab, *Schefflera*) radiate their leaflets from the end of one petiole, the hastula, and no row could say so. `/element/palmate` cuts sinuses into one blade and bears no leaflets.

Two `/canopy` rows make the pinnate leaf, the costapalmate leaf and the palmate leaf one continuous family, for a rosette's frond and for a leaf on a grown shoot. Capability `palmate-frond` moves into `capability::EXPRESSED`.

## Acceptance Criteria

- **R1: `/canopy/leafletFanSpread`** (share, `[0, 1]`, default `0`, wire `466`). At `0` every leaflet is the pinnate leaf's, to the bit. Rising, each station moves toward the rachis's last station, the hastula, by `t·(1 − s) + end·s`, and each leaflet turns from its pitch toward its place in the fan by the same share. At `1` every leaflet leaves the hastula.
- **R2: `/canopy/leafletFanArc`** (degrees, `[0, 360]`, default `180`, wire `467`). Centred on the rachis's direction at the hastula: the basal pair outermost, each next pair one step in, the last leaflet of an odd count on the rachis's line. Read by nothing at `leafletFanSpread = 0`. Where the places stand in the arc is R9, which replaces this criterion's first wording (outermost leaflets on the arc's two ends).
- **R3: the wood follows the leaflets.** A frond's drawn axis (`rachis.rs`) runs through the gathered stations and ends on the last, so no wood passes the fan, and every leaflet base stands on drawn wood within 1 mm. The bare petiole below the first gathered leaflet keeps the stations the pinnate rachis had there, so it keeps the rachis's arch and its rest on the ground.
- **R4: the plan and the box hold the fan.** `plan/fronds.rs` draws its boxes from the same `leaflet::leaflets`, one box a segment, each placed segment inside a box of its own; no stored leaf is clamped by the packing box.
- **R5: a grown broadleaf bears the leaf too** `[inferred]`. A grown crown draws one shared leaf element a spray (`place_carried_sprays`), so before this spec `leafletCount` grouped nothing on a grown broadleaf, pinnate or palmate. Where the canopy groups leaflets and stands no rosette, the leaf element is compound (`foliage::compound`): the element's own connector is the petiole, and from its end the blade is drawn once a leaflet by `leaflet::leaflets`. The spray stage reads its optical area as it reads any element's, so the crown's leaf area is conserved.
- **R6: dormant at the defaults.** All 12 shipped presets keep `leafletFanSpread = 0` and draw to the bit what they drew: `suite::catalogue::pins` passes with no pin or `.values` file edited.
- **R7: a walk does not pop.** Over 512 even steps of `leafletFanSpread` from 0 to 1 at one seed, no leaflet base moves further than the rachis runs in a step and no leaflet turns further than the fan opens in one; a whole palm walked in 8 steps keeps every leaf and every axis within a step's run.
- **R8: proof stills.** A synthetic fan palm (`leafletFanSpread = 0.95`, `leafletFanArc = 300`, `leafletCount = 28`) beside its pinnate baseline at the same seed, and a synthetic palmate-compound broadleaf (`1.0`, `180`, `7`), rendered at 1024×1024 on the RTX 3080 and inspected.
- **R9: the leaflets share the arc** (review round 1). The arc is shared evenly among the leaflets and each stands at the middle of its own share, `arc · (½ − (⌊k/2⌋ + ½) / n)` to its side, so a whole turn is filled once and no two leaflets lie on one line. The fan opens about the frond's own surface where the leaflet leaves it, its lift made square to the rachis there, and each face turns toward that surface. A frond lying on the ground fans on the ground.
- **R10: a leaf off its rails or past the machine is refused by name** (review round 1). `stage::leaf_element` holds a grown crown's canopy rows to their rails before any is read, so a build that asks for leaves alone refuses `leafletCount`, `leafletFanSpread` and `leafletFanArc` by their own names, whether the table groups leaflets or not. The compound leaf and the spray built of it reserve every store at its final size, fallibly, and a refusal is `Error::Memory` with the store and its bytes.
- **R11: the plan groups what the element groups** (review round 1). `foliage::hand` is the one count both read: a crown that stands rosettes, or could (`rosetteLeafCap` above zero), shares one blade with them and groups none in either.

## Boundaries

- No shipped `.values` preset, pin file or species changes. The proof specimens are in-memory overlays.
- No renderer change: leaves stay instance transforms of one element.
- A leaf on wood draws no rachis (fn-309), so a grown broadleaf's pinnate leaf at `leafletFanSpread = 0` is the tuft fn-309 describes, now on its petiole. Drawing that rachis is not in this spec.
- A crown that stands rosettes and cauline sprays together shares one blade between them (`stage::leaf_element`), so its cauline leaves stay single blades.
- No pleat row: a fan's segments take the fold the element rows give them.
- A resting rachis has a corner where it meets the ground (fn-301 R2). A leaflet the spread carries across that corner turns by the corner's angle there, as two pinnate leaflets either side of it already differ by it. R7 bounds what the spread itself adds; rounding the corner is fn-301's curve, not this spec's.

## Decision Context

- **The hastula is the rachis's last station, not its first.** The brief asked that the leaflet-bearing span shorten toward the petiole apex and that no wood pass the fan. Gathering toward the last station meets both and needs no constant: `rachisLength` stays the metres from the stem to the last leaflet, the petiole is whatever lies below the first leaflet, and the costapalmate leaf at 0.5 carries its segments on the outer half, which is what a costa is. Gathering toward the first station (`1 / leafletCount` of the rachis) would make the petiole's length depend on the leaflet count, and a fractional count draws a different count per frond. The wood therefore ends at the hastula at every spread and its total length does not change; what shortens is the leaflet-bearing part.
- **Bit-identity at zero by arithmetic.** `t·(1 − 0) + end·0` and `pitch·(1 − 0) + place·0` return `t` and `pitch` to the bit, the face reference `Y·(1 − 0) + lift·0` is `Y`, and `axis.dot(Y)` equals `axis.y` up to the sign of a zero that the subtraction from `Y` removes. No branch separates the pinnate path.
- **A fan is one blade's surface.** A leaflet's face turns toward the sky; at a whole spread it turns toward the frond's own plane (`lift`), blended by the spread, so a tilted fan frond is a surface and not a row of level slats.
- **The petiole tapers to the hastula.** The axis keeps the one taper law the ground rest's closed form reads (`leaflet::radius`). A stout hastula needs that closed form to take a second taper and is left open.
- **A young frond's fan opens as its pitch does.** `Crown::segments` scales `leafletFanArc` by the same `f` it scales `leafletPitch` by, so an entire young leaf opens into the fan.
- **R5 was found, not asked.** `a_broadleaf_bears_palmate_hands_on_its_shoots`, written against the instance path, found 2,203 lone leaves on a beech stated with seven leaflets: `place_carried_sprays` never reads the leaflet rows, and the per-station tuft (`station.rs`) is reached only by `foliage::place`, which is test-only. The hook is in the element because that is where a carried crown has a leaf to divide; it adds no placement path.
- **A shared element takes a whole leaflet count.** A frond draws a fractional `leafletCount` per placement by key; one element serves every spray, so it takes the count's whole part (`organs::leaflets`).
- **Wires and ranks.** The highest wire on `23fc7cd78` is `465`; the rows append at `466` and `467` (`Site::Rosette` ranks 27 and 28), bringing the catalogue to 468 rows. `leafletFanArc` blends linearly, not along the shorter arc: it is a span, and 300 to 20 passes through 160.
- **An undrawn rachis rests on no ground.** A placement on wood draws no rachis (fn-309), so `leaflet::leaflets` reads its headings off the free parabola and never the ground rest. The compound element's frame is its own, not the world's: before this, a petiole shorter than the finest wood read as lying on the ground and its fan closed into one line (review round 1).
- **Two turns, not one.** The pitch closes about the lift, as the pinnate leaf always turned, and the fan opens about the surface; each is the other's identity at its end of the spread, so spread 0 stays the pinnate leaf to the bit and spread 1 is a flat fan wherever the rachis lies.
- **Review round 1** (three lenses and a security pass on `gpt-6.3-astra`, all `NEEDS_WORK`): fixed the element's ground contact, the unvalidated count, the unnamed memory refusal, the plan and element disagreeing under `rosetteLeafCap`, the doubled basal pair at 360 degrees, the collapsed fan on a frond resting straight down, and the `leafletCount` note. Declined: smoothing a leaflet's turn across the ground-contact corner (Boundaries), and replacing `stage::leaf_element`'s rosette condition with whether rosettes are actually stood, which is fn-384's condition and not this change's.
- **Review round 2** (one reviewer, `NEEDS_WORK`): the rails are now held in the stage, so a table that groups no leaflets is held too; the conifer spray and its level ladder reserve every store at its final size, so none grows past a fallible reserve; a compound leaf's blades face the fan's surface, as a frond's do (`Leaflet::surface`).
- **Review rounds 3 and 4** (same reviewer, `SHIP` both): round 3 on `cce372d04`; round 4 on `ac8ee269f`, after the frozen-parameters test learned the two rows and master (#243) was merged in.
- **The gate cannot go green on this base, and not for this change.** Five `telperion-render` GPU tests fail on master `047db27e4` alone, with the numbers the merged head prints; four of them fail on `23fc7cd78` too, the fifth arrived with #243. CI does not run them. The run did not fix them: each is a renderer verdict (a draw count, a coverage ratio, a felled log's draw) outside this spec, so they go to the host by name (RESULT.md, "Gate").
- **Evidence:** [RESULT.md](../evidence/palmate-compound-and-fan-fronds/RESULT.md).

## Open Questions

- **Should a fan's petiole stay stout to the hastula?** *(owner: host)* It needs the ground rest's closed form (`leaflet::along`, `contact`) to read a second taper law.
- **Should a leaf on wood draw its rachis, so a grown ash is pinnate along it?** *(owner: host)* fn-309 decided it draws none; R5 keeps that.

## Digest

[inferred] R5: a grown broadleaf's shared leaf element is compound where the canopy groups leaflets, since `leafletCount` grouped nothing on a grown crown before. Two rows, wires `466` and `467`: `leafletFanSpread` gathers a frond's leaflets and its wood to the hastula (the rachis's last station), `leafletFanArc` spans the fan. Dormant to the bit at 0 on all 12 presets; no preset, pin or renderer change. Open for the host: a stout hastula, and a rachis for leaves on wood. [Verification](../evidence/palmate-compound-and-fan-fronds/RESULT.md)
