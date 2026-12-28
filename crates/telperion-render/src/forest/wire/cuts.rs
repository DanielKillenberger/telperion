//! What a saw left of a tree, as a packet carries it: the wood of each face
//! and where its plane stands on the limb. Both are nothing on a tree never
//! cut.
use telperion_core::{
    surface::{CurvePoint, CurveRun, Saw},
    tree::{CutFace, CutTool, Drawn, Grain, SawPlane},
};

use super::{Reader, Writer};
use crate::device::{RenderError, Result};

const TOOL: usize = 8 * CutTool::NUMBERS;
const PLANE: usize = 32;
const DRAWN: usize = 32;
const FACE: usize = 48 + PLANE + TOOL + DRAWN;
const SAW: usize = 100 + PLANE + TOOL;

fn write_plane(w: &mut Writer, plane: &SawPlane) {
    w.vec3(plane.normal);
    w.f64(plane.offset);
}

fn write_tool(w: &mut Writer, tool: &CutTool) {
    for number in tool.numbers() {
        w.f64(number);
    }
}

pub(super) fn write(w: &mut Writer, faces: &[CutFace], saws: &[Saw]) -> Result<()> {
    w.len(faces.len())?;
    for face in faces {
        w.u32(face.at);
        w.len(face.sawn)?;
        w.f32(face.heartwood);
        w.u32(face.seed);
        w.u32(face.wood);
        write_plane(w, &face.plane);
        write_tool(w, &face.tool);
        for share in [face.grain.rays, face.grain.bark, face.grain.spiral] {
            w.f64(share);
        }
        w.f64(face.drawn.girth);
        for way in face.drawn.aside {
            w.f64(way);
        }
        w.len(face.rings.len())?;
        w.put(bytemuck::cast_slice(&face.rings));
    }
    w.len(saws.len())?;
    for saw in saws {
        for number in [saw.run, saw.years, saw.seed, saw.lead] {
            w.u32(number);
        }
        write_plane(w, &saw.plane);
        write_tool(w, &saw.tool);
        for place in [saw.axis, saw.centre, saw.origin] {
            w.vec3(place);
        }
        for size in [saw.radius, saw.breadth, saw.twist] {
            w.f64(size);
        }
    }
    Ok(())
}

fn finite(values: &[f64]) -> Result<()> {
    let sound = values.iter().all(|v| v.is_finite());
    sound.then_some(()).ok_or_else(invalid)
}

fn invalid() -> RenderError {
    RenderError::InvalidInput("invalid cut face".into())
}

fn read_plane(r: &mut Reader<'_>) -> Result<SawPlane> {
    let (normal, offset) = (r.vec3()?, r.f64()?);
    finite(&[normal.x, normal.y, normal.z, offset])?;
    Ok(SawPlane { normal, offset })
}

fn read_tool(r: &mut Reader<'_>) -> Result<CutTool> {
    let mut numbers = [0.0; CutTool::NUMBERS];
    for number in &mut numbers {
        *number = r.f64()?;
    }
    finite(&numbers)?;
    Ok(CutTool::from_numbers(numbers))
}

/// The faces and saws of a curve of `runs` along `points`: each in run order,
/// and to every face the saw that ended it. No sawn end is broader than the wood.
pub(super) fn read(
    r: &mut Reader<'_>,
    runs: &[CurveRun],
    points: &[CurvePoint],
) -> Result<(Vec<CutFace>, Vec<Saw>)> {
    let n = r.count(FACE)?;
    let mut faces: Vec<CutFace> = Vec::with_capacity(n);
    for _ in 0..n {
        let (at, sawn, heartwood) = (r.u32()?, r.u32()? as usize, r.f32()?);
        let (seed, wood) = (r.u32()?, r.u32()?);
        let (plane, tool) = (read_plane(r)?, read_tool(r)?);
        let [rays, bark, spiral] = [r.f64()?, r.f64()?, r.f64()?];
        finite(&[rays, bark, spiral, f64::from(heartwood)])?;
        let (girth, aside) = (r.f64()?, [r.f64()?, r.f64()?, r.f64()?]);
        finite(&[girth, aside[0], aside[1], aside[2]])?;
        let years = r.count(4)?;
        let rings: Vec<f32> = r.items(years)?;
        let ordered = faces.last().is_none_or(|last| last.at < at);
        let rings_sound = rings.iter().all(|edge| edge.is_finite());
        if !ordered || !rings_sound || sawn > years || sawable(runs, at).is_none() {
            return Err(invalid());
        }
        faces.push(CutFace {
            at,
            rings,
            sawn,
            heartwood,
            plane,
            tool,
            seed,
            wood,
            grain: Grain { rays, bark, spiral },
            drawn: Drawn { girth, aside },
        });
    }
    let widest = points.iter().map(|p| p.radius).fold(0.0, f64::max);
    let n = r.count(SAW)?;
    let mut saws: Vec<Saw> = Vec::with_capacity(n);
    for _ in 0..n {
        let [run, years, seed, lead] = [r.u32()?, r.u32()?, r.u32()?, r.u32()?];
        let (plane, tool) = (read_plane(r)?, read_tool(r)?);
        let [axis, centre, origin] = [r.vec3()?, r.vec3()?, r.vec3()?];
        let [radius, breadth, twist] = [r.f64()?, r.f64()?, r.f64()?];
        for v in [axis, centre, origin] {
            finite(&[v.x, v.y, v.z])?;
        }
        finite(&[radius, breadth, twist])?;
        let ordered = saws.last().is_none_or(|last| last.run < run);
        // A limb held under a face carries how far that reaches over it, and a
        // flute or a root's buttress stands out past the wood's radius.
        let broadest = if years > 0 { widest } else { f64::MAX };
        let sized = (0.0..=broadest).contains(&radius) && (0.0..=widest).contains(&breadth);
        if !ordered || !sized || lead as usize >= faces.len() || sawable(runs, run).is_none() {
            return Err(invalid());
        }
        saws.push(Saw {
            run,
            plane,
            axis,
            centre,
            radius,
            years,
            tool,
            seed,
            origin,
            breadth,
            lead,
            twist,
        });
    }
    let seated = |face: &CutFace| saws.binary_search_by_key(&face.at, |saw| saw.run).is_ok();
    let seated = faces.iter().all(seated);
    seated.then_some((faces, saws)).ok_or_else(invalid)
}

/// A run with an end to saw: one of two points at the least.
fn sawable(runs: &[CurveRun], run: u32) -> Option<&CurveRun> {
    runs.get(run as usize).filter(|run| run.count >= 2)
}

#[cfg(test)]
mod tests {
    use super::super::{decode_tree_mesh, encode_tree_mesh};
    use telperion_core::{
        mesh::GrowthSession,
        presets::{Preset, CATALOGUE},
        Solid,
    };

    /// Studio grows and cuts a tree in its worker: the page draws the faces
    /// only where the packet brings them.
    #[test]
    fn a_cut_tree_arrives_with_its_faces() {
        for (preset, age, height) in [
            (Preset::SilverBirch, 20.0, 1.0),
            (Preset::DatePalm, 12.0, 0.3),
        ] {
            let mut family = preset.parameters();
            family.age = age;
            let mut session = GrowthSession::begin(family).unwrap();
            session.grow_to(age).unwrap();
            let above = [([0.0, height, 0.0], [0.0, -1.0, 0.0])];
            session
                .cut(&Solid::from_world([0.0; 3], 0.0, &above))
                .unwrap();
            let sent = session.drawn(age).unwrap();
            let bytes = encode_tree_mesh(&sent).unwrap();
            let (read, _) = decode_tree_mesh(&bytes).unwrap();
            assert!(sent.curve.faces.iter().any(|face| face.drawn.girth > 0.0));
            assert_eq!(read.curve.faces, sent.curve.faces, "{preset:?}");
            assert_eq!(read.curve.saws, sent.curve.saws, "{preset:?}");
            assert!(sent.curve.stood_crown > 1.0);
            assert_eq!(read.curve.stood_crown, sent.curve.stood_crown);

            let mut unseated = sent.clone();
            unseated.curve.saws.clear();
            assert!(decode_tree_mesh(&encode_tree_mesh(&unseated).unwrap()).is_err());
            let mut broad = sent.clone();
            broad.curve.saws[0].radius = f64::MAX;
            assert!(decode_tree_mesh(&encode_tree_mesh(&broad).unwrap()).is_err());
            let mut older = bytes;
            older[4..8].copy_from_slice(&16u32.to_le_bytes());
            let refused = decode_tree_mesh(&older).unwrap_err().to_string();
            assert!(refused.contains("wire version 16"), "{refused}");
            let mut astray = sent;
            astray.curve.faces[0].at = astray.curve.runs.len() as u32;
            assert!(decode_tree_mesh(&encode_tree_mesh(&astray).unwrap()).is_err());
        }
    }

    /// Every tree we ship, sawn as Studio saws it: down from the top, so that
    /// one growth serves three cuts.
    #[test]
    fn every_species_arrives_cut() {
        for (_, id, ..) in CATALOGUE {
            let family = Preset::from_id(id).unwrap().parameters();
            let age = family.age;
            let mut session = GrowthSession::begin(family).unwrap();
            session.grow_to(age).unwrap();
            for height in [1.5, 1.0, 0.3] {
                let above = [([0.0, height, 0.0], [0.0, -1.0, 0.0])];
                let above = Solid::from_world([0.0; 3], 0.0, &above);
                session.cut(&above).unwrap();
                let sent = session.drawn(age).unwrap();
                let read = decode_tree_mesh(&encode_tree_mesh(&sent).unwrap());
                let (read, _) = read.unwrap_or_else(|e| panic!("{id} at {height} m: {e}"));
                assert!(!read.curve.faces.is_empty(), "{id} at {height} m");
                assert_eq!(read.curve.saws, sent.curve.saws, "{id} at {height} m");
            }
        }
    }
}
