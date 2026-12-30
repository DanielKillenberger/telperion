//! The flowers' year for a native renderer that keeps them all: how old each
//! one and its fruit are, a table of what they are at every age, and where
//! each stands on a day. All three are the core's own answers.

use crate::{ffi_guard, map_core_error, mesh::ptr_or_null, TelperionMesh, TelperionStatus};
use std::sync::Arc;
use telperion_core::{
    foliage::{BloomParams, Clusters, OrganYear, Stages, STAGE_SAMPLES},
    material::MaterialParams,
};

/// The most stretches one table has.
const STRETCHES: usize = 12;

/// One flower or rachis through the year.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionOrganYear {
    pub opening: f32,
    pub along: f32,
    pub axis: u32,
    pub sets: f32,
    pub comes: f32,
    pub gone: f32,
    pub age: f32,
    pub table: i32,
    pub before_years: f32,
    pub before_table: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionFruitView {
    pub organ_count: u32,
    pub organs: *const TelperionOrganYear,
    pub stages: *const f32,
    pub table_count: u32,
    pub stretches: u32,
    pub samples: u32,
    pub scales_kept: f32,
    pub load: f32,
    pub spread: f32,
    pub lasts: f32,
    pub skin_rgb: [f32; 3],
    pub skin_roughness: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TelperionOrganPlace {
    pub foot: [f32; 3],
    pub axis: [f32; 3],
    pub share: f32,
}

/// What a flowering tree carries through the year, and a piece cut from it.
#[derive(Clone)]
pub(crate) struct Fruit {
    bloom: BloomParams,
    /// Only where it bears fruit, for any other tree's flowers stay as built.
    clusters: Option<Arc<Clusters>>,
    organs: Vec<TelperionOrganYear>,
    /// The organs of the whole tree that a piece took; none on a whole one.
    taken: Option<Vec<u32>>,
    stages: Arc<Vec<f32>>,
    kept: f32,
    load: f32,
    skin: [f32; 4],
}

/// `stages` in rows of `STAGE_SAMPLES` pairs of texels: petals, fruit,
/// ripeness and what stands of the scales, then how far those are open, when
/// the row begins and how long it lasts. A row past the last begins never.
fn texels(stages: &Stages) -> Vec<f32> {
    let mut out = Vec::with_capacity(STRETCHES * STAGE_SAMPLES * 8);
    for row in &stages.stretches {
        for s in &row.stages {
            let own = [s.petals, s.fruit, s.ripe, s.held];
            out.extend(own.map(|v| v as f32));
            out.extend([s.open, row.at, row.long, 0.].map(|v| v as f32));
        }
    }
    let empty = [0., 0., 0., 0., 0., 1e9, 1., 0.];
    let rows = STRETCHES * STAGE_SAMPLES;
    let missing = rows - stages.stretches.len() * STAGE_SAMPLES;
    out.extend(std::iter::repeat_n(empty, missing).flatten());
    out
}

impl Fruit {
    /// None on a tree without flowers.
    pub(crate) fn of(
        clusters: Option<Clusters>,
        bloom: &BloomParams,
        material: &MaterialParams,
    ) -> Option<Self> {
        let clusters = clusters.filter(|c| !c.years.is_empty())?;
        let clusters = Some(clusters).filter(Clusters::moves);
        let years = clusters.as_ref().map_or(&[][..], |c| &c.years);
        // The first table is that of a fruit gone within its year.
        let mut falls: Vec<Option<f64>> = vec![None];
        let mut table = |at: f64| {
            let known = falls.iter().position(|f| *f == Some(at));
            known.unwrap_or_else(|| {
                falls.push(Some(at));
                falls.len() - 1
            }) as i32
        };
        let mut axis = u32::MAX;
        let of = |(i, o): (usize, &OrganYear)| {
            if o.opening.is_none() {
                axis = i as u32;
            }
            let before = o.stay.and_then(|s| s.before);
            TelperionOrganYear {
                opening: o.opening.map_or(-1., |v| v as f32),
                along: o.along as f32,
                axis,
                sets: o.sets as f32,
                comes: o.comes as f32,
                gone: o.gone as f32,
                age: o.stay.map_or(0., |s| s.age as f32),
                table: o.stay.map_or(0, |s| table(s.falls)),
                before_years: before.map_or(0., |b| b[0] as f32),
                before_table: before.map_or(-1, |b| table(b[1])),
            }
        };
        let mut organs: Vec<_> = years.iter().enumerate().rev().map(of).collect();
        organs.reverse();
        let tables = falls.iter().flat_map(|f| texels(&bloom.stages(*f)));
        Some(Self {
            organs,
            taken: None,
            stages: Arc::new(tables.collect()),
            kept: bloom.scales_kept() as f32,
            load: bloom.fruit_load(),
            skin: [
                material.fruit_red,
                material.fruit_green,
                material.fruit_blue,
                material.fruit_roughness,
            ]
            .map(|v| v as f32),
            clusters: clusters.map(Arc::new),
            bloom: *bloom,
        })
    }

    /// That of the `organs` alone, which a cut took.
    pub(crate) fn sharing(&self, organs: &[u32]) -> Self {
        if self.clusters.is_none() {
            return self.clone();
        }
        let whole = |k: u32| self.taken.as_ref().map_or(k, |t| t[k as usize]);
        let own = |k: u32| organs.binary_search(&k).map_or(u32::MAX, |at| at as u32);
        let taken = organs.iter().map(|k| TelperionOrganYear {
            axis: own(self.organs[*k as usize].axis),
            ..self.organs[*k as usize]
        });
        Self {
            organs: taken.collect(),
            taken: Some(organs.iter().map(|k| whole(*k)).collect()),
            ..self.clone()
        }
    }

    fn view(&self) -> TelperionFruitView {
        let [r, g, b, roughness] = self.skin;
        TelperionFruitView {
            organ_count: self.organs.len() as u32,
            organs: ptr_or_null(&self.organs),
            stages: ptr_or_null(&self.stages),
            table_count: (self.stages.len() / (STRETCHES * STAGE_SAMPLES * 8)) as u32,
            stretches: STRETCHES as u32,
            samples: STAGE_SAMPLES as u32,
            scales_kept: self.kept,
            load: self.load,
            spread: self.bloom.spread_of_openings() as f32,
            lasts: self.bloom.lasts as f32,
            skin_rgb: [r, g, b],
            skin_roughness: roughness,
        }
    }

    fn places(&self, season: f64) -> crate::FfiResult<Vec<TelperionOrganPlace>> {
        let Some(clusters) = &self.clusters else {
            return Ok(Vec::new());
        };
        let all = clusters.places(season).map_err(map_core_error)?;
        let place = |k: usize| TelperionOrganPlace {
            foot: all[k].foot,
            axis: all[k].axis,
            share: all[k].share,
        };
        Ok(match &self.taken {
            Some(taken) => taken.iter().map(|k| place(*k as usize)).collect(),
            None => (0..all.len()).map(place).collect(),
        })
    }
}

/// A tree's fruit on its own: it outlives the mesh it was taken from, so a
/// worker may lay it while the tree is cut or freed.
pub struct TelperionFruit(Arc<Fruit>);

/// Hands out the flowers' and the fruit's year of `mesh`, null on a tree
/// without flowers. It is freed with `telperion_fruit_free`.
///
/// # Safety
/// `mesh` must be null or valid; `out_fruit` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_fruit(
    mesh: *const TelperionMesh,
    out_fruit: *mut *mut TelperionFruit,
) -> TelperionStatus {
    ffi_guard(|| {
        let (Some(m), Some(out)) = (unsafe { mesh.as_ref() }, unsafe { out_fruit.as_mut() }) else {
            return Err(null("mesh or out_fruit is null"));
        };
        let own = |f: &Arc<Fruit>| Box::into_raw(Box::new(TelperionFruit(f.clone())));
        *out = m.fruit.as_ref().map_or(std::ptr::null_mut(), own);
        Ok(())
    })
}

/// # Safety
/// `fruit` must be null or from `telperion_mesh_fruit`, and not used again.
#[no_mangle]
pub unsafe extern "C" fn telperion_fruit_free(fruit: *mut TelperionFruit) {
    if !fruit.is_null() {
        drop(unsafe { Box::from_raw(fruit) });
    }
}

/// Borrows, for the lifetime of `fruit`, each organ's year in
/// `telperion_mesh_foliage` order and the tables its age is looked up in.
///
/// # Safety
/// `fruit` must be null or valid; `out_view` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_fruit_view(
    fruit: *const TelperionFruit,
    out_view: *mut TelperionFruitView,
) -> TelperionStatus {
    ffi_guard(|| {
        let (Some(fruit), false) = (unsafe { fruit.as_ref() }, out_view.is_null()) else {
            return Err(null("fruit or out_view is null"));
        };
        unsafe { out_view.write(fruit.0.view()) };
        Ok(())
    })
}

/// How old the flowers are at `season_now` (0 to 1 of the calendar year):
/// `out_aged[0]` the years since any such tree began to flower last,
/// `out_aged[1]` the same for the tree that stands, which is under nothing
/// between its buds' opening and its flowers'.
///
/// # Safety
/// `fruit` must be null or valid; `out_aged` must be null or hold two floats.
#[no_mangle]
pub unsafe extern "C" fn telperion_fruit_age(
    fruit: *const TelperionFruit,
    season_now: f64,
    out_aged: *mut f32,
) -> TelperionStatus {
    ffi_guard(|| {
        let (Some(fruit), false) = (unsafe { fruit.as_ref() }, out_aged.is_null()) else {
            return Err(null("fruit or out_aged is null"));
        };
        if !season_now.is_finite() {
            let told = format!("no season is {season_now}");
            return Err((TelperionStatus::ErrInvalidArg, told));
        }
        let aged = fruit.0.bloom.aged(season_now);
        let both = [aged.rem_euclid(1.) as f32, aged as f32];
        unsafe { out_aged.cast::<[f32; 2]>().write_unaligned(both) };
        Ok(())
    })
}

/// Lays every flower and fruit as it stands at `season_now`, into `out_places`
/// of `capacity`, which holds one for every organ. Any thread may ask.
///
/// # Safety
/// `fruit` must be null or valid; `out_places` must be null or hold `capacity`.
#[no_mangle]
pub unsafe extern "C" fn telperion_fruit_places(
    fruit: *const TelperionFruit,
    season_now: f64,
    out_places: *mut TelperionOrganPlace,
    capacity: u32,
) -> TelperionStatus {
    ffi_guard(|| {
        let (Some(fruit), false) = (unsafe { fruit.as_ref() }, out_places.is_null()) else {
            return Err(null("fruit or out_places is null"));
        };
        let organs = fruit.0.organs.len();
        if organs != capacity as usize || !season_now.is_finite() {
            let told = format!("{organs} organs at {season_now}, not {capacity}");
            return Err((TelperionStatus::ErrInvalidArg, told));
        }
        let places = fruit.0.places(season_now)?;
        unsafe { std::ptr::copy_nonoverlapping(places.as_ptr(), out_places, places.len()) };
        Ok(())
    })
}

fn null(told: &str) -> (TelperionStatus, String) {
    (TelperionStatus::ErrNullPtr, told.into())
}
