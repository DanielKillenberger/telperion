//! A cut's surface is one sheet, dense where the wood tore and nowhere else.
use super::{CutShape, FaceMesh, FACE_SPACING};
use crate::math::Vec3;
use crate::mesh::GrowthSession;
use crate::presets::Preset;
use crate::surface::Curve;
use crate::tree::CutTool;
use crate::Solid;
use std::collections::HashMap;

fn sawn(preset: Preset, age: f64, height: f64, tool: &CutTool) -> Curve {
    cut(preset, age, ([0.0, height, 0.0], [0.0, -1.0, 0.0]), tool)
}

fn cut(preset: Preset, age: f64, plane: ([f64; 3], [f64; 3]), tool: &CutTool) -> Curve {
    let mut family = preset.parameters();
    (family.age, family.skeleton.seed) = (age, 3);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(age).unwrap();
    let saw = Solid::from_world([0.0; 3], 0.0, &[plane]);
    session.cut_with(&saw, tool).unwrap();
    session.drawn(age).unwrap().curve
}

/// The thickest limb's face, under each tool.
fn faces(preset: Preset, age: f64) -> Vec<(CutTool, CutShape)> {
    let curve = sawn(preset, age, 0.8, &CutTool::NONE);
    let ended = curve.saws.iter().filter(|saw| saw.years > 0);
    let stem = *ended
        .max_by(|a, b| a.radius.total_cmp(&b.radius))
        .expect("the stem was sawn");
    let tools = [
        CutTool::NONE,
        CutTool::CHAINSAW,
        CutTool::HANDSAW,
        CutTool::AXE,
        CutTool::BREAK,
    ];
    let shape = |tool| (tool, curve.cut_shape(&super::Saw { tool, ..stem }).unwrap());
    tools.map(shape).into()
}

fn made(shape: &CutShape, level: usize) -> FaceMesh {
    let mut maker = shape.maker(level).expect("a limb thick enough");
    let mut endless = usize::MAX;
    maker.advance(&mut endless).expect("no end of work")
}

/// How often each side of a triangle is walked, by the way it goes.
fn walked(mesh: &FaceMesh) -> HashMap<(u32, u32), usize> {
    let mut sides = HashMap::new();
    for t in mesh.indices.chunks_exact(3) {
        for k in 0..3 {
            *sides.entry((t[k], t[(k + 1) % 3])).or_default() += 1;
        }
    }
    sides
}

#[test]
fn a_face_is_one_sheet_inside_its_outline() {
    for (tool, shape) in faces(Preset::SilverBirch, 24.0) {
        for level in 0..2 {
            let mesh = made(&shape, level);
            let sides = walked(&mesh);
            assert!(sides.values().all(|&n| n == 1), "{tool:?}: a doubled side");
            let mut open: Vec<_> = sides
                .keys()
                .filter(|&&(a, b)| !sides.contains_key(&(b, a)))
                .copied()
                .collect();
            open.sort_unstable();
            let ring = mesh.ring as u32;
            let edge: Vec<_> = (0..ring).map(|k| (k, (k + 1) % ring)).collect();
            assert_eq!(open, edge, "{tool:?}: a gap beside the outline");
            assert!(mesh.vertices[..mesh.ring]
                .iter()
                .all(|v| (v.share - 0.96875).abs() < 1e-6));
            let sound = |v: &super::FaceVertex| {
                let up = Vec3::new(v.normal[0].into(), v.normal[1].into(), v.normal[2].into());
                (up.length() - 1.0).abs() < 1e-4
                    && (0.0..=1.0).contains(&v.sky)
                    && v.position.iter().all(|x| x.is_finite())
            };
            assert!(mesh.vertices.iter().all(sound), "{tool:?}");
        }
    }
}

/// Points go where the wood tore: a clean cut has next to none, a saw's are
/// nearly all in its tufts, and what a tool leaves stays within what it says.
#[test]
fn points_stand_where_the_tool_tore() {
    let mut counts = Vec::new();
    for (tool, shape) in faces(Preset::OregonWhiteOak, 40.0) {
        let mesh = made(&shape, 0);
        let coarse = made(&shape, 2);
        let up = |v: &super::FaceVertex| {
            let at = v.position.map(f64::from);
            shape.normal.dot(Vec3::new(at[0], at[1], at[2])) - shape.offset
        };
        let most = mesh
            .vertices
            .iter()
            .map(up)
            .fold(0.0, |m, v| f64::max(m, v.abs()));
        assert!(most <= tool.relief(shape.radius) + 1e-6, "{tool:?}: {most}");
        let even = std::f64::consts::PI * (shape.radius / FACE_SPACING).powi(2);
        // A break tears all of the wood.
        let most = if tool.splinter > 0.0 { 0.5 } else { 0.25 } * even;
        assert!((mesh.vertices.len() as f64) < most, "{tool:?}");
        assert!(3 * coarse.vertices.len() < mesh.vertices.len(), "{tool:?}");
        counts.push(mesh.vertices.len() as f64 / even);
    }
    // Over 16 oaks and heights a clean cut had 4.2 to 5 % of the points of a
    // face torn all over, most of them where its edge meets the bark. How many
    // tufts a saw leaves is chance: 2.4 to 4.6 times as many points.
    let [clean, saw] = [counts[0], counts[1]];
    assert!(clean < 0.06, "a clean cut has {clean} of all points");
    assert!(2.0 * clean < saw, "{clean} clean, {saw} sawn");
}

/// Years laid after a break close over it. They do not choose where it splits,
/// nor move a split off the ring it follows.
#[test]
fn a_break_keeps_its_splits_as_the_limb_grows_on() {
    let mut curve = sawn(Preset::OregonWhiteOak, 24.0, 0.8, &CutTool::BREAK);
    let saw = *curve.saws.iter().find(|saw| saw.years > 0).unwrap();
    let splits = |curve: &Curve| -> Vec<f64> {
        let last = f64::from(*curve.faces[saw.lead as usize].rings.last().unwrap());
        let shares = curve.cut_shape(&saw).unwrap().marks.weak;
        shares.iter().map(|share| share * last).collect()
    };
    let fresh = splits(&curve);
    assert!(fresh.len() > 2, "{fresh:?}");
    let rings = &mut curve.faces[saw.lead as usize].rings;
    let last = *rings.last().unwrap();
    rings.extend([1.3, 1.31, 1.6].map(|more| more * last));
    let grown = splits(&curve);
    assert_eq!(grown.len(), fresh.len());
    for (now, then) in grown.iter().zip(&fresh) {
        assert!(
            (now / then - 1.0).abs() < 1e-5,
            "{now} m, broken at {then} m"
        );
    }
}

/// A limb cut at a slant has a long outline, and its mesh still comes to an
/// end, no finer along it than anywhere else. So has a twig's under any tool.
#[test]
fn slanting_cuts_and_twigs_have_a_mesh_too() {
    let oak = ([0.0, 0.8, 0.0], [0.97, -0.24, 0.0]);
    let side = ([0.4, 0.0, 0.0], [-1.0, 0.0, 0.0]);
    let (mut most, mut count): (f64, _) = (0.0, 0);
    for (preset, age, plane) in [
        (Preset::OregonWhiteOak, 24.0, oak),
        (Preset::NorwaySpruce, 24.0, side),
    ] {
        let curve = cut(preset, age, plane, &CutTool::CHAINSAW);
        for saw in curve.saws.iter().filter(|saw| saw.years > 0) {
            for tool in [CutTool::CHAINSAW, CutTool::AXE, CutTool::BREAK] {
                let shape = curve.cut_shape(&super::Saw { tool, ..*saw }).unwrap();
                most = most.max(shape.around / (std::f64::consts::TAU * shape.radius));
                let levels = shape.coarsest().map_or(0, |level| level + 1);
                for level in 0..levels.min(3) {
                    let (points, most) =
                        (made(&shape, level).vertices.len(), shape.most_points(level));
                    assert!(points <= most.unwrap(), "{tool:?}: {points} of {most:?}");
                }
            }
            count += 1;
        }
    }
    assert!(most > 3.0, "no slant: {most}");
    assert!(count > 40, "{count} faces");
}

/// A mesh made a piece at a time is the one made at once, and no piece is much
/// more work than was asked for.
#[test]
fn a_mesh_made_in_pieces_is_the_same() {
    for (tool, shape) in faces(Preset::SilverBirch, 24.0) {
        let whole = made(&shape, 1);
        let mut maker = shape.maker(1).unwrap();
        let mut pieces = 1;
        let mesh = loop {
            if let Some(mesh) = maker.advance(&mut 500) {
                break mesh;
            }
            pieces += 1;
        };
        assert_eq!(mesh, whole, "{tool:?}");
        assert!(
            500 * pieces > 9 * whole.vertices.len(),
            "{tool:?}: {pieces}"
        );
        assert!(shape.maker(usize::MAX).is_none());
    }
}

/// What a blade leaves stands as high on a limb that leans as on the stem it
/// grew into. Higher, the limb's bark would show in the stem's wood.
#[test]
fn one_surface_goes_through_limbs_that_lean() {
    for tool in [CutTool::CHAINSAW, CutTool::HANDSAW, CutTool::AXE] {
        let curve = sawn(Preset::SilverBirch, 40.0, 1.1, &tool);
        let [stem, limb] = [0, 1].map(|k| curve.cut_shape(&curve.saws[k]).unwrap());
        assert!(limb.axis.dot(limb.normal) < 0.75, "it leans");
        assert_eq!((stem.rise(), curve.saws[1].lead), (1.0, 0));
        let pixel = 0.001;
        let up = |shape: &CutShape, at: Vec3| {
            shape.mark(shape.place(at), 0.5, pixel).up * shape.axis.dot(shape.normal)
        };
        for k in 0..200 {
            let share = f64::from(k % 10) / 10.0;
            let edge = limb.edge(f64::from(k) / 200.0);
            let at = limb.centre + (edge - limb.centre) * share;
            let (own, stems) = (up(&limb, at), up(&stem, at));
            assert!((own - stems).abs() < 1e-9, "{tool:?}: {own} m, {stems} m");
        }
    }
}

/// A bent twig is cut to a crescent, and its middle lies in the crook. The way
/// from there to the open side meets neither its edge nor its bark.
#[test]
fn a_crescent_whose_middle_lies_outside_it_is_drawn_in_where_it_has_bark() {
    let (_, shape) = faces(Preset::SilverBirch, 5.0).swap_remove(0);
    let axes = super::axes(shape.normal);
    let at =
        |x: f64, y: f64, share: f64| shape.centre + (axes[0] * x + axes[1] * y) * (0.001 * share);
    // There along the outer bend and back along the inner one.
    let crescent = |share: f64| -> Vec<Vec3> {
        let out = (0..6).map(|k| f64::from(k) * 0.6 - 1.5);
        let bend = |x: f64, low: f64| at(x, 0.3 * x * x - low, share);
        let outer = out.clone().map(|x| bend(x, 0.35));
        outer.chain(out.rev().map(|x| bend(x, 0.2))).collect()
    };
    let vertex = |at: &Vec3, share: f32| super::FaceVertex {
        position: [at.x, at.y, at.z].map(|c| c as f32),
        share,
        ..Default::default()
    };
    let edge = crescent(1.0).iter().map(|at| vertex(at, 1.0)).collect();
    let mut mesh = FaceMesh {
        ring: 12,
        vertices: edge,
        indices: Vec::new(),
    };
    let half = crescent(0.8);
    mesh.vertices.extend(half.iter().map(|at| vertex(at, 0.8)));
    let before = mesh.vertices.clone();
    shape.tuck(&mut mesh, &crescent(0.7));
    let out = |v: &super::FaceVertex| super::strip::place(v).distance(shape.centre);
    for (k, (old, new)) in before.iter().zip(&mesh.vertices).enumerate() {
        assert!(
            new.position.iter().all(|c| c.is_finite()),
            "point {k}: {new:?}"
        );
        if k < mesh.ring {
            assert!(out(new) < 0.7 * out(old), "point {k} stands over its bark");
            continue;
        }
        // The crook opens upward: wood that lies above its middle has no edge
        // on one side of it, and stays.
        let open = (super::strip::place(old) - shape.centre).dot(axes[1]) > 0.0;
        assert_eq!(old == new, open, "point {k}: {old:?}, {new:?}");
        assert!(out(new) <= out(old), "point {k} moved out");
    }
}
