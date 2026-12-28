//! A near tree's detail over the wire: what arrives is what was made ready.
use std::sync::Arc;

use telperion_core::{
    mesh::{self, TreeMesh},
    presets::Preset,
    wind::Drive,
};

use super::*;

fn cherry() -> Arc<TreeMesh> {
    let mut family = Preset::YoshinoCherry.parameters();
    family.age = 9.0;
    family.bloom.old_wood_flowering = 1.0;
    Arc::new(mesh::drawn(&family).expect("grown"))
}

fn read(bytes: Vec<u8>) -> Result<DetailPacket> {
    DetailPacket::read(PacketBytes::Here(bytes.into()))
}

#[test]
fn a_packet_hands_over_the_arrays_and_the_sway_it_was_made_of() {
    let mesh = cherry();
    let hero = HeroMesh::packed(Arc::clone(&mesh)).expect("packed");
    let detail = HeroDetail::of(&hero).expect("ready");
    let bytes = encode_detail(&hero).expect("packed");
    // A mesh without its crown is packed on the way to the same bytes.
    assert!(encode_detail(&Arc::clone(&mesh).into()).expect("packed") == bytes);
    let mut packet = read(bytes).expect("whole");
    let sent = mesh.organ.as_ref().expect("in flower");
    let organ = detail.organ.as_ref().expect("in flower");
    let arrays: [&[u8]; ARRAY_COUNT] = [
        bytemuck::cast_slice(&detail.points),
        bytemuck::cast_slice(&detail.segments),
        bytemuck::cast_slice(&detail.crown.leaves),
        bytemuck::cast_slice(&detail.crown.nodes),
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
    assert_eq!(packet.leaf_count() as usize, mesh.foliage.instances.len());
    let head = PackedFoliage {
        leaves: Vec::new(),
        nodes: Vec::new(),
        ..Arc::unwrap_or_clone(detail.crown)
    };
    assert_eq!(packet.crown, head);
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
    let whole = encode_detail(&mesh.into()).expect("packed");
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
    // One leaf more than the crown has, then one group.
    for count in [PREFACE + 8, PREFACE + 12] {
        let mut more = whole.clone();
        let one = u32::from_le_bytes(more[count..][..4].try_into().unwrap()) + 1;
        more[count..][..4].copy_from_slice(&one.to_le_bytes());
        assert!(read(more).is_err());
    }
    // Twigs behind the arrays' eight counts: where they begin, as many as wrap
    // a 32-bit sum to none, and boxes of no size.
    let twigs = PREFACE + 4 * ARRAYS.len();
    let size = 4 * (1 + telperion_core::steps::TWIG_LEVELS);
    for (at, with) in [(0, 1), (4, u32::MAX), (size, f32::NAN.to_bits())] {
        let mut wrong = whole.clone();
        wrong[twigs + at..][..4].copy_from_slice(&with.to_le_bytes());
        assert!(read(wrong).is_err(), "{with:x} at {at}");
    }
    let mut many = whole.clone();
    many[twigs + 4..][..4].copy_from_slice(&(1u32 << 30).to_le_bytes());
    let said = read(many).err().unwrap().to_string();
    assert!(said.contains("gathered twigs and a job can name"), "{said}");
    let mut before = whole.clone();
    before[4..8].copy_from_slice(&(VERSION - 1).to_le_bytes());
    assert!(read(before).is_err());
}

#[test]
fn a_detail_past_a_buffer_is_refused_by_name() {
    let packet = read(encode_detail(&cherry().into()).expect("packed")).expect("whole");
    assert!(packet.validate(u64::from(u32::MAX)).is_ok());
    let refused = packet.validate(1_024).expect_err("too small a buffer");
    assert!(matches!(refused, RenderError::Oversize { bytes, .. } if bytes > 1_024));
}
