//! What the forest costs the card, held under written ceilings: what a leaf's
//! corner hands to its pixels, and what a small wood has the card draw. Both
//! are counts, the same on a busy card and an idle one. The card's time on the
//! same poses is printed beside them, to be compared by hand.
//!
//! A change that goes over a ceiling either draws something twice, or draws
//! more on purpose; then the ceiling moves with it, and the change says why.
use std::collections::BTreeSet;

use telperion_core::{math::Vec3, mesh, presets::Preset};

use super::{
    renderer::COARSER,
    tally::{Drawn, Tally},
    ForestRenderer, TierPolicy, TreePlacement,
};
use crate::{whole_tree::whole_tree, Camera, Gpu, SceneRow, Session, STILL_FORMAT};

/// What a leaf's corner may hand over, in values and in the numbers they hold.
const HANDED_OVER: (usize, u32) = (5, 13);

const SIZE: (u32, u32) = (1280, 720);

/// A pass, and what it has the card draw in thousands of vertices and of
/// triangles.
type Cost = (&'static str, u64, u64);

/// A pose over the wood, and the most each pass of its frame may cost.
struct Pose {
    name: &'static str,
    eye: [f64; 3],
    target: [f64; 3],
    ceilings: &'static [Cost],
    /// The same at the finest detail factor, where nothing may be coarser.
    finest: &'static [Cost],
}

/// The leaves are drawn twice on purpose: once for their depth alone, then once
/// more to be shaded only where they are seen.
///
/// The fuller Norway spruce of 27 Dec 2026 raised every row. The two here, 15
/// and 20 years old, grow 65,098 needle shoots where they grew 18,970, and
/// twice the limbs. A shoot is drawn coarser than before, from the ground at
/// the finest by 125 triangles for 246, and the other six trees cost the same.
/// The card's time, alone on an RTX 3080, went from the ground from 2.78 to
/// 4.11 ms at the finest and from 1.74 to 2.33 ms as a forest begins; from
/// high it stayed at 0.7. The twigs both gather for the far trees are drawn in
/// the depth and the lit pass, twice as many as the old spruce had. A ceiling
/// lies as far over its count as before, 4 to 7 %.
///
/// Two rows of leaf depth as a forest begins were counted again on 27 Dec 2026,
/// after the trunk lost its hidden rules and every seed grew another tree. The
/// spruce of 20 years before the eye has 2 % fewer vertices at the finest and
/// 8 % more here, 126 thousand; the other seven trees even out. From high the
/// count fell by 2 %.
///
/// Three rows of leaves rose on 28 Dec 2026, when every limb came to draw the
/// leaf it grew: the wood bears more shoots, a spruce's half as many again, and
/// each is smaller. The lit pass from the ground has 7 % more at the finest and
/// no more as a forest begins; from high the leaf depth has 60 thousand
/// vertices. The card's time stayed at 4.1, 2.3 and 0.7 ms.
const POSES: [Pose; 2] = [
    Pose {
        name: "high",
        eye: [0.0, 30.0, 45.0],
        target: [0.0, 3.0, 0.0],
        ceilings: &[
            ("wide shadow", 198, 107),
            ("depth", 88, 51),
            ("leaf depth", 64, 33),
            ("lit", 148, 81),
        ],
        finest: &[
            ("wide shadow", 198, 107),
            ("depth", 88, 51),
            ("leaf depth", 151, 78),
            ("lit", 239, 129),
        ],
    },
    Pose {
        name: "ground",
        eye: [1.0, 1.7, 13.0],
        target: [-1.0, 4.0, -10.0],
        ceilings: &[
            ("wide shadow", 870, 505),
            ("depth", 521, 332),
            ("leaf depth", 2_530, 2_060),
            ("lit", 2_950, 2_302),
        ],
        finest: &[
            ("wide shadow", 870, 505),
            ("depth", 521, 332),
            ("leaf depth", 4_015, 3_590),
            ("lit", 11_300, 8_700),
        ],
    },
];

/// Frames after which every tree has reached its detail in a new pose.
const SETTLE: usize = 40;
const TIMED: usize = 15;

fn small_wood() -> Option<ForestRenderer> {
    let gpu = pollster::block_on(Gpu::request(None)).ok()?;
    let mut forest = ForestRenderer::with_samples(gpu, STILL_FORMAT, 4);
    forest.set_scene(SceneRow {
        wind_strength: 0.0,
        ..SceneRow::default()
    });
    forest.set_tier_policy(TierPolicy {
        max_heroes: 2,
        ..TierPolicy::default()
    });
    let species = [
        Preset::SilverBirch,
        Preset::EuropeanBeech,
        Preset::NorwaySpruce,
        Preset::OregonWhiteOak,
    ];
    for (row, z) in [-8.0, 0.0].into_iter().enumerate() {
        for (i, preset) in species.into_iter().enumerate() {
            let mut family = preset.parameters();
            family.age = 15.0 + 5.0 * row as f64;
            let at = Vec3::new(7.0 * i as f64 - 10.5, 0.0, z);
            let tree = mesh::drawn(&family).expect("the tree grows");
            forest
                .add_tree_with_recipe(&tree, family, TreePlacement::new(at, i as f64))
                .expect("the wood takes the tree");
        }
    }
    Some(forest)
}

/// Milliseconds of the card's time for one frame, the middle of `TIMED`.
fn card_ms(forest: &mut ForestRenderer, camera: &Camera) -> Option<f64> {
    let session = Session::new(forest.gpu()).ok()?;
    let frame = forest.frame("cost", SIZE);
    let mut took: Vec<f64> = (0..TIMED)
        .map(|_| {
            // The same work as is counted: shadows and selection too.
            forest.revision += 1;
            forest.draw_timed(camera, SIZE, frame.target(), session.timed());
            session.resolve(forest.gpu());
            let parts = session.read_ms(forest.gpu()).expect("the times arrive");
            parts.iter().sum()
        })
        .collect();
    took.sort_by(f64::total_cmp);
    Some(took[TIMED / 2])
}

#[test]
fn a_small_wood_has_the_card_draw_no_more_than_its_ceilings() {
    let _held = whole_tree();
    let Some(mut forest) = small_wood() else {
        return eprintln!("skipped: no graphics card answered");
    };
    let Some(tally) = Tally::new(forest.gpu()) else {
        return eprintln!("skipped: this card does not count what it draws");
    };
    forest.tally = Some(tally);
    println!("on {}", forest.gpu().adapter.name);
    let mut over = Vec::new();
    let detail = [1.0, COARSER];
    for (pose, coarser) in POSES.iter().flat_map(|p| detail.map(|c| (p, c))) {
        forest.coarser = coarser;
        let costs = match coarser {
            1.0 => pose.finest,
            _ => pose.ceilings,
        };
        let point = |[x, y, z]: [f64; 3]| Vec3::new(x, y, z);
        let camera = Camera {
            position: point(pose.eye),
            target: point(pose.target),
            field_of_view: 50.0,
            near: 0.1,
            far: 500.0,
        };
        let frame = forest.frame("cost", SIZE);
        let mut count = || {
            // A new revision has the shadows drawn too, which are kept else.
            forest.revision += 1;
            forest.draw(&camera, SIZE, frame.target());
            let tally = forest.tally.as_ref().expect("a tally");
            tally.read(forest.gpu())
        };
        (0..SETTLE).for_each(|_| drop(count()));
        let drawn = count();
        assert_eq!(drawn, count(), "{}: the count does not repeat", pose.name);
        assert_eq!(forest.frame_error(), None);
        let passes: BTreeSet<_> = drawn.iter().map(|d| d.pass).collect();
        assert_eq!(
            passes.len(),
            drawn.len(),
            "a pass is drawn twice: {drawn:?}"
        );
        for &Drawn {
            pass,
            vertices,
            triangles,
        } in &drawn
        {
            let cost = costs.iter().find(|c| c.0 == pass);
            let &(_, v, t) = cost.unwrap_or(&(pass, 0, 0));
            println!(
                "{} x{coarser}, {pass}: {vertices} vertices of {v} thousand, \
                 {triangles} triangles of {t} thousand",
                pose.name
            );
            if vertices > v * 1000 || triangles > t * 1000 {
                over.push((pose.name, coarser, pass));
            }
        }
        let tally = forest.tally.take();
        match card_ms(&mut forest, &camera) {
            Some(ms) => println!("{} x{coarser}: {ms:.2} ms of the card's time", pose.name),
            None => println!("{}: this card gives no times", pose.name),
        }
        forest.tally = tally;
    }
    assert!(over.is_empty(), "over the ceiling: {over:?}, see above");
}

/// The values a stage hands to the next, and the numbers they hold together.
fn handed_over(source: &str, entry: &str) -> (usize, u32) {
    let module = naga::front::wgsl::parse_str(source).expect("the shader parses");
    let entry = module.entry_points.iter().find(|e| e.name == entry);
    let result = entry.and_then(|e| e.function.result.as_ref());
    let naga::TypeInner::Struct { members, .. } =
        &module.types[result.expect("the stage hands over").ty].inner
    else {
        panic!("the stage hands over a struct")
    };
    let handed: Vec<u32> = (members.iter())
        .filter(|m| matches!(m.binding, Some(naga::Binding::Location { .. })))
        .map(|m| match module.types[m.ty].inner {
            naga::TypeInner::Vector { size, .. } => size as u32,
            _ => 1,
        })
        .collect();
    (handed.len(), handed.iter().sum())
}

#[test]
fn a_leafs_corner_hands_over_no_more_than_its_ceiling() {
    for felt in [false, true] {
        let (values, numbers) = handed_over(&crate::shaders::forest_blades(felt), "vertex");
        println!("a leaf's corner hands over {values} values, {numbers} numbers");
        assert!(
            values <= HANDED_OVER.0 && numbers <= HANDED_OVER.1,
            "{values} values and {numbers} numbers, over {HANDED_OVER:?}: \
             look up at the pixel what is the same all over a leaf (`forest_leaf.wgsl`)"
        );
    }
}
