//! Every step hides as much sky as the finest level and wears the same part
//! of the surface, and no ladder is left with a gap it could fill.
use super::*;
use crate::pipeline::executor::own_element;
use crate::pipeline::foliage::bloom_element;
use crate::pipeline::foliage::margin::Cut;
use crate::presets::{Preset, CATALOGUE};

fn drawn<'a>(e: &'a Element, l: &Level) -> &'a [u32] {
    &e.level_indices[l.indices.start as usize..l.indices.end as usize]
}

/// The shipped trees' leaf elements with a gap in their own ladder.
fn elements() -> Vec<(&'static str, Element)> {
    let each = CATALOGUE.iter().map(|(_, id, ..)| {
        let mut f = Preset::from_id(id).unwrap().parameters();
        f.age = f.age.min(8.);
        (*id, own_element(&f))
    });
    each.filter(|(_, e)| !whole(e, 1)).collect()
}

/// How far up its part the mean of what is drawn stands.
fn along(points: &[Vec3], coords: &[[f32; 2]], triangles: &[u32]) -> f64 {
    let each = triangles.as_chunks::<3>().0.iter().map(|t| {
        let [a, b, c] = t.map(|i| points[i as usize]);
        let up: f32 = t.iter().map(|i| coords[*i as usize][0]).sum();
        let area = (b - a).cross(c - a).length();
        (area, area * f64::from(up) / 3.)
    });
    let (area, up) = each.fold((0., 0.), |(a, u), (b, v)| (a + b, u + v));
    up / area
}

#[test]
fn a_step_hides_the_sky_of_the_finest_and_wears_its_surface() {
    let mut found = 0;
    for (id, e) in elements() {
        let shoot = Shoot::of(&e, 1).unwrap();
        found += 1;
        let coords = e.coords.as_chunks::<2>().0;
        let finest = along(&e.positions, coords, &e.indices);
        let counts = [32, 64, 128, 256].map(|n| n.min(shoot.parts.len()));
        let steps = counts.into_iter().filter_map(|n| shoot.step(n));
        for (k, step) in steps.chain(shoot.outlined()).enumerate() {
            let points: Vec<Vec3> = step
                .blades
                .iter()
                .flat_map(|b| &b.points)
                .copied()
                .collect();
            let coords: Vec<_> = step
                .blades
                .iter()
                .flat_map(|b| &b.coords)
                .copied()
                .collect();
            let triangles = indices(&step.blades, 0);
            let hidden = shoot.sky.hidden(&points, &triangles) / shoot.finest;
            assert!((0.97..1.03).contains(&hidden), "{id} {k}: {hidden}");
            let up = along(&points, &coords, &triangles) - finest;
            assert!(up.abs() < 0.1, "{id} {k}: {up}");
        }
    }
    assert!(found >= 2, "{found} elements of parts");
}

#[test]
fn a_ladder_of_parts_has_no_gap_below_its_finest() {
    for (id, e) in elements() {
        let e = complete(e, 1, false);
        e.validate().unwrap();
        assert!(e.levels.len() <= MOST, "{id}");
        let shoot = Shoot::of(&e, 1).unwrap();
        assert!(e.levels[1..].iter().all(|l| shoot.covers(l)), "{id}");
        let counts: Vec<_> = e.levels.iter().map(|l| l.indices.len() / 3).collect();
        // A part of six corners is the least there is: past that the finest.
        // The far card is the element's own.
        let steps = &counts[..counts.len() - 1];
        assert!(steps[0] <= START, "{id}: {counts:?}");
        assert!(
            steps.windows(2).all(|w| w[1] <= 2 * JUMP * w[0].max(8)),
            "{id}: {counts:?}"
        );
    }
}

/// A blade's error counts the corners of its part it leaves out, so a step
/// is as far off as it says.
#[test]
fn a_step_stands_as_near_as_it_says() {
    for (id, e) in elements() {
        let shoot = Shoot::of(&e, 1).unwrap();
        let step = shoot.step(shoot.parts.len()).unwrap();
        let each = shoot.parts.iter().zip(&step.blades);
        let beyond = each.filter(|(p, b)| p.off(&e, b) > step.error);
        let beyond: f64 = beyond.map(|(p, _)| p.sheet).sum();
        let sheet: f64 = shoot.parts.iter().map(|p| p.sheet).sum();
        assert!(beyond <= STRAY * sheet, "{id}: {beyond} of {sheet}");
    }
}

/// Every level of every shipped tree's leaf hides what the finest does, inside
/// its outline where one cuts it, is no
/// longer than it, and is as far off as it says.
#[test]
fn a_leaf_hides_as_much_sky_at_every_level() {
    let length = |e: &Element, triangles: &[u32]| {
        let up = triangles.iter().map(|i| e.positions[*i as usize].y);
        up.fold(0., f64::max)
    };
    for (_, id, ..) in CATALOGUE {
        let mut f = Preset::from_id(id).unwrap().parameters();
        f.age = f.age.min(8.);
        // As a shoot, and as one of the leaves placed one by one.
        for mates in [1, 5] {
            let e = complete(own_element(&f), mates, false);
            e.validate().unwrap();
            let sky = Sky::over(&e.positions, &e.indices);
            let cut = Cut::of(&e);
            let hides = |of: &[u32]| sky.hidden_by(&e.positions, of, (cut.as_ref(), &e.coords));
            let finest = hides(&e.indices);
            for l in &e.levels {
                let hidden = hides(drawn(&e, l)) / finest;
                println!("{id} {:.5}: {hidden:.3}", l.deviation);
                assert!((0.95..1.05).contains(&hidden), "{id}: {hidden} at {l:?}");
                let longer = length(&e, drawn(&e, l)) - length(&e, &e.indices);
                assert!(longer <= l.deviation, "{id}: {longer} at {l:?}");
            }
        }
    }
}

/// Every level of every shipped tree's flower hides what the finest does.
#[test]
fn a_flower_hides_as_much_sky_at_every_level() {
    let mut shapes: Vec<_> = CATALOGUE
        .iter()
        .map(|(_, id, ..)| Preset::from_id(id).unwrap().parameters().bloom)
        .collect();
    let round = shapes[0];
    shapes.push(crate::pipeline::foliage::BloomParams {
        fruit_set: 1.,
        ..round
    });
    for bloom in shapes {
        let e = bloom_element(&bloom).unwrap();
        let sky = Sky::over(&e.positions, &e.indices);
        let finest = sky.hidden(&e.positions, &e.indices);
        for l in e.levels.iter().filter(|l| l.deviation < 1.) {
            let hidden = sky.hidden(&e.positions, drawn(&e, l)) / finest;
            assert!((0.9..1.1).contains(&hidden), "{hidden} at {l:?}");
        }
    }
}

/// A scale or a leaflet shows its upper face where its blade does.
#[test]
fn a_blade_faces_as_its_part_does() {
    let face = |t: [Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]);
    let mut open = 0;
    for (id, e) in elements() {
        for p in Shoot::of(&e, 1).unwrap().parts {
            let each = p
                .triangles
                .iter()
                .map(|t| t.map(|i| e.positions[i as usize]));
            let part = each.clone().map(face).fold(Vec3::ZERO, |a, b| a + b);
            // A closed shaft has no face, and one as thick as wide turns.
            if part.length() < 0.5 * each.map(|t| face(t).length()).sum::<f64>() {
                continue;
            }
            for blade in [Some(p.plain(p.sheet, p.side)), p.traced(&e, 1.)]
                .into_iter()
                .flatten()
            {
                let drawn = indices(std::slice::from_ref(&blade), 0);
                let drawn = drawn.as_chunks::<3>().0.iter();
                let drawn = drawn.map(|t| face(t.map(|i| blade.points[i as usize])));
                let drawn = drawn.fold(Vec3::ZERO, |a, b| a + b);
                assert!(drawn.dot(part) >= 0., "{id}: {drawn:?} for {part:?}");
                open += 1;
            }
        }
    }
    assert!(open > 100, "{open} blades of open parts");
}

/// A level left out of the ladder leaves nothing behind, and the finest one
/// keeps its vertices in their places.
#[test]
fn no_buffer_carries_what_is_never_drawn() {
    for (id, raw) in elements() {
        let e = complete(raw.clone(), 1, false);
        let finest = 1 + *raw.indices.iter().max().unwrap() as usize;
        assert_eq!(e.indices, raw.indices, "{id}");
        assert_eq!(e.positions[..finest], raw.positions[..finest], "{id}");
        assert_eq!(e.coords[..2 * finest], raw.coords[..2 * finest], "{id}");
        assert_eq!(drawn(&e, e.levels.last().unwrap()), e.indices, "{id}");
        let mut used = vec![false; e.positions.len()];
        used[..finest].fill(true);
        for &i in &e.level_indices {
            used[i as usize] = true;
        }
        assert!(used.iter().all(|u| *u), "{id}: vertices no level draws");
        assert_eq!(e.coords.len(), 2 * e.positions.len(), "{id}");
        let spans: usize = e.levels.iter().map(|l| l.indices.len()).sum();
        assert_eq!(spans, e.level_indices.len(), "{id}");
    }
}

/// Five leaves placed one by one cost no more far away than the shoot they
/// make, however finely a leaf is drawn close by.
#[test]
fn a_leaf_alone_starts_at_its_share_of_a_shoot() {
    let mut f = Preset::EuropeanBeech.parameters();
    f.age = 8.;
    (f.element.length, f.element.width) = (0.03, 0.008);
    // Its axil's blades too: one plain blade is below its share already.
    f.canopy.axillary_flush = 1.;
    let own = own_element(&f);
    let counts = |mates| -> Vec<_> {
        let e = complete(own.clone(), mates, false);
        e.levels.iter().map(|l| l.indices.len() / 3).collect()
    };
    let (alone, mate) = (counts(1), counts(5));
    assert!(5 * alone[0] > START, "{alone:?}");
    assert!(5 * mate[0] <= START, "{mate:?}");
    assert_eq!(alone.last(), mate.last());
}
/// A shoot of appressed scales has a core, whose rings repeat a coordinate as a
/// joined leaf's fingers do. It is none, so its levels keep their distances.
#[test]
fn a_shoot_with_a_core_is_drawn_from_where_it_was() {
    let mut f = Preset::NorwaySpruce.parameters();
    f.age = 8.;
    f.element.scale_appress = 0.9;
    let own = own_element(&f);
    let far = |e: &Element| -> Vec<_> { e.levels.iter().map(|l| l.deviation).collect() };
    let drawn = crate::mesh::drawn(&f).unwrap().foliage.element;
    assert_eq!(far(&drawn), far(&stepped(own.clone(), 1)));
    // Measured as a sheet it would be drawn from elsewhere.
    assert_ne!(far(&drawn), far(&complete(own, 1, true)));
}
