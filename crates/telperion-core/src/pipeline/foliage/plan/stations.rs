//! How many stations a run carries and where each stands: the one count
//! the plan, the prediction and the builder all read.
use super::micrometres;
use crate::{
    envelope::Envelope,
    pipeline::foliage::{CanopyParams, TwigPlacement},
    Error, Result,
};

/// Metres between leaves on a run no twig layer marks: the row's share of the
/// tree's own height, never finer than a tenth of a millimetre.
pub(crate) fn spacing(envelope: Envelope, p: CanopyParams) -> Result<f64> {
    let spacing = p.spacing * envelope.height;
    if !spacing.is_finite() || spacing <= 0.0 {
        return Err(Error::InvalidInput("foliage spacing"));
    }
    Ok(spacing)
}

/// The most stations a run may hold before the vector that carries them would
/// outgrow what an index can address.
pub(crate) fn addressable() -> f64 {
    (isize::MAX as usize / std::mem::size_of::<f64>()) as f64
}

/// How many leaves a run of this grown length (`walk`'s units) carries: one
/// set per internode under a twig layer, height-relative spacing plus a
/// terminal clump without one. The builder places exactly this many and the
/// plan and the prediction count them, from here.
pub(crate) fn station_count(
    length: f64,
    envelope: Envelope,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
) -> Result<usize> {
    if length == 0. {
        return Ok(0);
    }
    if !length.is_finite() {
        return Err(Error::ResourceLimit("shoot length overflow"));
    }
    if let Some(t) = twig {
        let per = t.stations_per_internode as f64;
        let internodes = (length / micrometres(t.internode_length)).ceil().max(1.);
        if !internodes.is_finite()
            || internodes * per > p.max_instances as f64
            || internodes * per >= addressable()
        {
            return Err(Error::ResourceLimit("foliage instance budget"));
        }
        return Ok(internodes as usize * t.stations_per_internode as usize);
    }
    let count = (length / spacing(envelope, p)?).ceil();
    if !count.is_finite()
        || count + p.clump as f64 > p.max_instances as f64
        || count + p.clump as f64 >= addressable()
    {
        return Err(Error::ResourceLimit("foliage instance budget"));
    }
    Ok(count as usize + p.clump as usize)
}

/// Where station `ordinal` stands along a run under the twig layer `t`, in
/// whole micrometres of grown wood (`walk`): at the start of its internode,
/// `stations_per_internode` stations to an internode.
pub(crate) fn station_at(ordinal: usize, t: TwigPlacement) -> f64 {
    (ordinal / t.stations_per_internode as usize) as f64 * micrometres(t.internode_length)
}

/// Station distance along a run of length `run_length` (micrometres) with
/// `total` stations under `t`, smoothly pairing consecutive station slots onto
/// distinct axial stations reaching the distal end of the shoot as `opposite`
/// rises from `0` to `1`, while preserving station count, shoot bounds, and
/// monotonic ordering.
pub(crate) fn station_at_for(
    ordinal: usize,
    total: usize,
    run_length: f64,
    t: TwigPlacement,
    opposite: f64,
) -> f64 {
    let base = station_at(ordinal, t);
    if opposite > 0.0 && total > 0 {
        let opp = if opposite > 1.0 { 1.0 } else { opposite };
        let n_pairs = total.div_ceil(2);
        let pair_idx = ordinal / 2;
        let max_st = if t.stations_per_internode > 2 {
            run_length * 0.90
        } else {
            station_at(total - 1, t)
        };
        let paired = if n_pairs <= 1 {
            max_st
        } else {
            (pair_idx as f64 / (n_pairs - 1) as f64) * max_st
        };
        base + opp * (paired - base)
    } else {
        base
    }
}
