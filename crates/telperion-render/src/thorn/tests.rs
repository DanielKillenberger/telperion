//! What the flowers' set becomes with prickles behind them.
use super::*;
use telperion_core::{foliage::withered, presets::Preset, Family};

fn grown(preset: Preset, age: f64, density: f64) -> TreeMesh {
    let mut f: Family = preset.parameters();
    (f.age, f.skeleton.seed) = (age, 1);
    f.traits.form.prickle_density = density;
    telperion_core::mesh::drawn(&f).unwrap()
}

fn read(leaf: [u32; 3]) -> (f64, f64) {
    let code = (leaf[2] >> 16) - MARK;
    let value = |c: &Codes, code: u32| c.0 * (f64::from(code) / c.1).exp2();
    let length = value(&LENGTHS, code % LENGTHS.2);
    (length, length * value(&LIMBS, code / LENGTHS.2))
}

/// `thorn.wgsl` narrows a prickle by what its word holds, so on wood of any
/// thickness its foot is as wide as the core's own, and as old as the bark
/// around it, whose colour asks for the limb's radius (reviews of #590).
#[test]
fn a_word_keeps_how_wide_a_prickle_stands() {
    for (length, radius) in [(5.9e-4, 2e-4), (0.02, 0.0067), (0.02, 0.03), (0.01, 6.)] {
        let (l, r) = read([0, 0, word(length, radius) << 16]);
        let (drawn, own) = (Thorns::across(l, r), Thorns::across(length, radius));
        assert!((drawn / own - 1.).abs() < 0.075, "{drawn} for {own}");
        assert!((r / radius - 1.).abs() < 0.1, "{r} for {radius} m");
    }
    // The shader reads the same codes, and gives metres as `read` does.
    let limb = format!(
        "return thorn_length(words) * exp2(f32(code) / {:?}) / 3.0;",
        LIMBS.1
    );
    assert!(include_str!("../shaders/thorn.wgsl").contains(&limb));
}

#[test]
fn flowers_keep_their_places_and_prickles_stand_behind_them() {
    let mesh = grown(Preset::YoshinoCherry, 6., 200.);
    let (flowers, thorns) = (mesh.organ.as_ref().unwrap(), mesh.thorns.as_ref().unwrap());
    let all = borne(&mesh).unwrap();
    all.element.validate().unwrap();
    let count = flowers.instances.len();
    assert_eq!(all.instances.len(), count + thorns.foliage.instances.len());
    let marked = |leaf: &[u32; 3]| leaf[2] >> 16 >= MARK && !withered(*leaf);
    let (florets, prickles) = all.instances.leaves.split_at(count);
    assert!(!florets.iter().any(marked) && prickles.iter().all(marked));
    let step = all.instances.reference.step().length();
    for k in (0..count).step_by(97) {
        let moved = all
            .instances
            .position(k)
            .distance(flowers.instances.position(k));
        assert!(moved <= step, "a floret moved {moved} m");
    }
    for (k, &leaf) in prickles.iter().enumerate().step_by(31) {
        let own = &thorns.foliage.instances;
        let (length, radius) = read(leaf);
        let is = own.reference.scale(own.leaves[k]) * thorns.length;
        assert!((length / is - 1.).abs() < 0.021, "{length} for {is}");
        assert!((radius / f64::from(thorns.radii[k]) - 1.).abs() < 0.1);
        assert!(all.instances.position(count + k).distance(own.position(k)) <= step);
    }
}

/// Among cones, whose scales turn about a hinge, no prickle has one to turn by.
#[test]
fn no_prickle_turns_as_the_scale_of_a_cone() {
    let mut f = Preset::ScotsPine.parameters();
    (f.age, f.skeleton.seed) = (12., 1);
    f.traits.form.prickle_density = 200.;
    let b = &mut f.bloom;
    (b.flowering, b.florets, b.rachis, b.fruit_set) = (1., 1., 0., 1.);
    (b.ovary_expansion, b.petals, b.stamens, b.petalody) = (1., 1., 64., 1.);
    (b.axis_growth, b.persistence, b.lasts, b.stagger) = (1., 1., 0.05, 0.);
    (b.stamen_length, b.stamen_width, b.open) = (0.018, 0.017, 88.);
    (b.fruit_ripening, b.fruit_hang) = (0.6, 0.4);
    b.display_phase = (b.opens + 0.8) % 1.;
    let mesh = telperion_core::mesh::drawn(&f).unwrap();
    let (cones, thorns) = (mesh.organ.as_ref().unwrap(), mesh.thorns.as_ref().unwrap());
    assert!(!cones.instances.scales.is_empty() && !thorns.radii.is_empty());
    let all = borne(&mesh).unwrap();
    all.element.validate().unwrap();
    all.instances.validate().unwrap();
    let (scales, still) = all.instances.scales.split_at(cones.instances.len());
    assert_eq!(scales, cones.instances.scales);
    assert!(still.len() == thorns.radii.len() && still.iter().all(|s| *s == [0; 2]));
    let (hinges, still) = all.element.hinges.split_at(cones.element.positions.len());
    assert_eq!(hinges, cones.element.hinges);
    assert!(!still.is_empty() && still.iter().all(|h| *h == [[0.; 3]; 2]));
    let sent = crate::forest::wire::encode_tree_mesh(&mesh).unwrap();
    let (sent, _) = crate::forest::wire::decode_tree_mesh(&sent).unwrap();
    assert_eq!(sent.organ.unwrap().instances, all.instances);
}

/// The levels of the two stand apart, and the card still goes before the
/// florets' own.
#[test]
fn no_floret_is_drawn_as_a_prickle() {
    let bare = grown(Preset::YoshinoCherry, 6., 0.);
    let mesh = grown(Preset::YoshinoCherry, 6., 200.);
    let flowers = &bare.organ.as_ref().unwrap().element;
    let all = borne(&mesh).unwrap();
    let [stalks, prickles] = levels(&all.element);
    assert_eq!([stalks, 0], levels(flowers));
    assert_eq!(prickles, 3);
    let (alone, among) = (
        crate::card::carded(flowers),
        crate::card::carded(&all.element),
    );
    assert!(among.levels.len() <= crate::MAX_LEVELS);
    let florets = |e: &Element, from: usize| {
        let own = e.levels[from..].iter();
        own.map(|l| (l.indices.len(), l.deviation))
            .collect::<Vec<_>>()
    };
    assert_eq!(florets(&alone, stalks), florets(&among, stalks + prickles));
}

#[test]
fn a_tree_of_no_flowers_bears_its_prickles_alone() {
    let mesh = grown(Preset::EuropeanBeech, 12., 200.);
    let all = borne(&mesh).unwrap();
    all.element.validate().unwrap();
    assert_eq!(levels(&all.element), [0, 3]);
    assert_eq!(
        all.instances.len(),
        mesh.thorns.as_ref().unwrap().radii.len()
    );
    // A tree without any is handed on as it is.
    assert!(borne(&grown(Preset::EuropeanBeech, 12., 0.)).is_none());
    let flowers = grown(Preset::YoshinoCherry, 6., 0.);
    assert!(matches!(borne(&flowers), Some(Cow::Borrowed(_))));
}

/// A forest's near tree and the Studio's packet bring them along.
#[test]
fn every_wire_carries_them() {
    use crate::{forest::wire, HeroMesh};
    let mesh = grown(Preset::EuropeanBeech, 12., 200.);
    let all = borne(&mesh).unwrap().into_owned();
    let (sent, _) = wire::decode_tree_mesh(&wire::encode_tree_mesh(&mesh).unwrap()).unwrap();
    assert_eq!(sent.organ.unwrap().instances, all.instances);
    let packet = crate::studio_wire::encode_studio_packet(&mesh, 0., true).unwrap();
    let packet = crate::studio_wire::decode_studio_packet(&packet).unwrap();
    assert_eq!(packet.organ_limbs.unwrap().len(), all.instances.len());
    let hero = HeroMesh::packed(std::sync::Arc::new(mesh)).unwrap();
    let detail = wire::encode_detail(&hero).unwrap();
    let detail = wire::PacketBytes::Here(detail.into());
    let detail = wire::DetailPacket::read(detail).unwrap();
    assert_eq!(
        detail.organ.unwrap().head.count as usize,
        all.instances.len()
    );
}

/// The other renderers and the export colour it by the core's own numbers.
#[test]
fn the_shaders_cork_is_the_cores() {
    let [r, g, b] = Thorns::CORK;
    let line = format!("const THORN_CORK: vec3f = vec3f({r}, {g}, {b});");
    assert!(include_str!("../shaders/thorn.wgsl").contains(&line));
}

/// Wind moves a prickle with the limb it stands on, which a page is told
/// though it draws the tree in calm: another's middle may be nearer.
#[test]
fn a_prickle_moves_with_its_own_limb() {
    use crate::studio_wire::{decode_studio_packet, encode_studio_packet};
    use telperion_core::wind::WindSolver;
    let mesh = grown(Preset::YoshinoCherry, 12., 200.);
    let all = borne(&mesh).unwrap();
    let mut solver = WindSolver::waking();
    let organ = Some(&all.instances);
    solver.set_tree(&mesh.curve, mesh.motion, mesh.bounds, None, organ);
    let own = runs(&mesh);
    let own: Vec<u32> = own
        .iter()
        .map(|&run| solver.run_to_branch()[run as usize])
        .collect();
    let nearest = solver.take_lazy_maps().1.unwrap();
    let count = nearest.len() - own.len();
    assert_ne!(nearest[count..], own[..]);
    for windy in [false, true] {
        let bytes = encode_studio_packet(&mesh, 0., windy).unwrap();
        let limbs = decode_studio_packet(&bytes).unwrap().organ_limbs.unwrap();
        assert_eq!(limbs[..count], nearest[..count]);
        assert_eq!(limbs[count..], own[..]);
    }
}

/// A card that holds the leaves and the wood but not flowers and prickles in
/// one buffer refuses the tree by name.
#[test]
fn a_card_is_asked_for_the_flowers_and_prickles_together() {
    let mut mesh = grown(Preset::YoshinoCherry, 6., 200.);
    let all = borne(&mesh).unwrap().instances.len();
    assert_eq!(count(&mesh), all);
    mesh.curve = Default::default();
    mesh.foliage.instances = Instances::default();
    mesh.foliage.element = Element::default();
    let limits = |bytes: usize| wgpu::Limits {
        max_buffer_size: bytes as u64,
        max_storage_buffer_binding_size: bytes as u64,
        ..Default::default()
    };
    let error = crate::fits(&limits(12 * all), &mesh).unwrap_err();
    assert!(
        error.to_string().contains("flowers and prickles"),
        "{error}"
    );
    crate::fits(&limits(24 * all), &mesh).unwrap();
}
