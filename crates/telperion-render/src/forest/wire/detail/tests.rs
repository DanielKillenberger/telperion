//! A near tree's detail over the wire: what arrives is what was made ready.
use telperion_core::{mesh, presets::Preset, wind::Drive};

use super::*;

fn cherry() -> TreeMesh {
    let mut family = Preset::YoshinoCherry.parameters();
    family.age = 9.0;
    family.bloom.old_wood_flowering = 1.0;
    mesh::drawn(&family).expect("grown")
}

fn read(bytes: Vec<u8>) -> Result<DetailPacket> {
    DetailPacket::read(PacketBytes::Here(bytes.into()))
}

#[test]
fn a_packet_hands_over_the_arrays_and_the_sway_it_was_made_of() {
    let mesh = cherry();
    let base = mesh.foliage.instances.len() / 3;
    let detail = HeroDetail::of(&mesh, base);
    let mut packet = read(encode_detail(&mesh, base).expect("packed")).expect("whole");
    let sent = mesh.organ.as_ref().expect("in flower");
    let organ = detail.organ.as_ref().expect("in flower");
    let arrays: [&[u8]; ARRAY_COUNT] = [
        bytemuck::cast_slice(&detail.points),
        bytemuck::cast_slice(&detail.segments),
        bytemuck::cast_slice(&detail.placements),
        bytemuck::cast_slice(&detail.leaf_limbs),
        &detail.sky_vis,
        bytemuck::cast_slice(&detail.clusters),
        bytemuck::cast_slice(&sent.instances.leaves),
        &organ.states,
        bytemuck::cast_slice(&organ.limbs),
        bytemuck::cast_slice(&organ.masses),
    ];
    let mut scratch = Vec::new();
    for (range, sent) in packet.arrays().zip(arrays) {
        assert!(!sent.is_empty() && range.start % 4 == 0);
        packet.with(range, &mut scratch, |got| assert!(got == sent));
    }
    assert_eq!(packet.size(), arrays.iter().map(|a| a.len()).sum::<usize>());
    assert_eq!(packet.base_count as usize, base);
    assert_eq!(packet.leaves.base_clusters, detail.base_clusters);
    assert_eq!(packet.leaves.extra_clusters, detail.extra_clusters);
    assert_eq!(packet.leaves.reference, detail.reference);
    assert_eq!(packet.leaves.max_leaf_scale, detail.max_leaf_scale);
    let element = packet.element.decode().expect("an element");
    assert_eq!(element.indices, mesh.foliage.element.indices);
    assert_eq!(element.levels, mesh.foliage.element.levels);

    let read = packet.organ.as_ref().expect("in flower");
    assert_eq!(read.head, organ.head);
    assert_eq!(read.element.level_indices, sent.element.level_indices);

    let mut wind = detail.wind;
    for seconds in [1.0, 1.05, 1.1] {
        let now = Drive {
            seconds,
            lag: 0.0,
            strength: 0.7,
            direction_rad: 0.4,
            gust: 0.5,
            contacts: &[],
        };
        wind.drive(now);
        packet.wind.drive(now);
    }
    let bytes = |w: &WindSolver| bytemuck::cast_slice::<_, u8>(w.poses()).to_vec();
    assert!(bytes(&wind) == bytes(&packet.wind));
}

#[test]
fn a_packet_cut_short_or_miscounted_is_refused() {
    let mesh = cherry();
    let whole = encode_detail(&mesh, 10).expect("packed");
    for keep in [
        0,
        7,
        PREFACE,
        PREFACE + 40,
        whole.len() / 2,
        whole.len() - 1,
    ] {
        assert!(read(whole[..keep].to_vec()).is_err(), "{keep} bytes");
    }
    let mut longer = whole.clone();
    longer.push(0);
    assert!(read(longer).is_err());
    // One leaf more than its limbs, then one more for the base than there are.
    let mut more = whole.clone();
    more[PREFACE + 8] ^= 1;
    assert!(read(more).is_err());
    let mut base = whole;
    base[PREFACE + 4 * ARRAY_COUNT..][..4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(read(base).is_err());
}

#[test]
fn a_detail_past_a_buffer_is_refused_by_name() {
    let packet = read(encode_detail(&cherry(), 0).expect("packed")).expect("whole");
    assert!(packet.validate(u64::from(u32::MAX)).is_ok());
    let refused = packet.validate(1_024).expect_err("too small a buffer");
    assert!(matches!(refused, RenderError::Oversize { bytes, .. } if bytes > 1_024));
}
