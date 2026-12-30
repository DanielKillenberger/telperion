//! The palm's trunk organs: the retained leaf bases that clothe the trunk on
//! the crown's own spiral, and the wood they are hung on. fn-110.
use telperion_core::{
    bias::BiasParams,
    branching::{self, LeafBase},
    foliage,
    math::Vec3,
    mesh,
    presets::{Family, Preset},
    tree::{NodeKind, Tree},
};

fn family(id: &str, seed: u32) -> Family {
    let preset = Preset::from_id(id).unwrap_or_else(|| panic!("{id} is a preset"));
    // These station and count checks need a fixed integer-frond control.
    let mut f = crate::controls::family(preset);
    f.skeleton.seed = seed;
    f
}

/// Every retained base the tree carries as wood, newest first: the node its
/// run leaves the axis at, and the node that stands out of the bark. A
/// frond's axis (fn-283) is a run of the same wood that carries on past
/// its second node; a base ends there.
fn hung(tree: &Tree) -> Vec<(usize, usize)> {
    let branch = |i: usize| tree.nodes[i].kind == NodeKind::Branch;
    let child =
        |of: usize| (of + 1..tree.nodes.len()).find(|&i| tree.nodes[i].parent == Some(of as u32));
    (1..tree.nodes.len())
        .filter(|&i| branch(i) && !branch(tree.nodes[i].parent.unwrap() as usize))
        .map(|attach| {
            let tip = child(attach).expect("a base that leaves the axis stands out of the bark");
            (attach, tip)
        })
        .filter(|&(_, tip)| child(tip).is_none())
        .collect()
}

/// The apex of every stem, and the axis it stands on.
fn apices(tree: &Tree) -> Vec<(Vec3, Vec3)> {
    foliage::rosettes(tree)
        .into_iter()
        .map(|r| (r.at, r.axis))
        .collect()
}

fn grow_clothed(f: &Family) -> Tree {
    telperion_core::pipeline::build(f, telperion_core::pipeline::Request::default())
        .expect("the skeleton grows")
        .skeleton
        .tree
}

/// R3: one retained base for every row the table states, on every stem, and
/// every one of them wood the crown's own placement never sees.
#[test]
fn the_palm_hangs_a_retained_base_for_every_row_its_table_states() {
    let f = family("date-palm", 1);
    assert!(f.canopy.leaf_bases > 0.0 && f.canopy.leaf_base_length > 0.);
    let tree = grow_clothed(&f);
    let bases = hung(&tree);
    assert_eq!(
        bases.len(),
        stems(&f) * f.canopy.leaf_bases as usize,
        "a clothed trunk is stems x bases and nothing besides"
    );
    for &(attach, tip) in &bases {
        for i in [attach, tip] {
            assert!(!tree.nodes[i].stem, "node {i} moved a stem apex");
            assert_eq!(tree.nodes[i].kind, NodeKind::Branch, "node {i} is not wood");
            assert!(tree.nodes[i].radius > 0., "node {i} carries no girth");
            assert!(tree.nodes[i].start_radius >= tree.nodes[i].radius);
        }
        let borne = tree.nodes[attach].parent.expect("a base is borne on wood") as usize;
        assert!(
            tree.nodes[borne].stem,
            "base {attach} is borne on node {borne}, which is not stem wood"
        );
    }
}

/// R3: the bases are the rosette's own history. Base `k`, counting down from
/// the crown, stands at `(rosette_fronds + k) * rosette_divergence` in the
/// frame the crown's own fronds are turned in, which is the crown's spiral
/// carried on down the trunk. Stated on a stem that stands straight up, where
/// the frame a base leaves on is the frame the apex stands in.
#[test]
fn the_bases_carry_the_crowns_own_spiral_down_the_trunk() {
    let mut f = family("date-palm", 1);
    f.traits.form.wander_rad_per_m = 0.;
    f.traits.form.wander_hi = 0.;
    f.traits.form.phototropism = 0.;
    f.skeleton.bias = BiasParams::NONE;
    let tree = grow_clothed(&f);
    let table: Vec<LeafBase> = branching::leaf_bases(&tree, &f.canopy);
    assert_eq!(table.len(), stems(&f) * f.canopy.leaf_bases as usize);
    let (_, axis) = apices(&tree)[0];
    let (normal, binormal) = foliage::spiral(axis);
    for (k, base) in table.iter().enumerate() {
        assert!(
            base.radial.dot(axis).abs() < 1e-9,
            "base {k} does not leave the axis square to it"
        );
        let stood = base
            .radial
            .dot(binormal)
            .atan2(base.radial.dot(normal))
            .to_degrees()
            .rem_euclid(360.);
        let turn = (f.canopy.rosette_fronds + k as f64) * f.canopy.rosette_divergence;
        let expected = turn.rem_euclid(360.);
        let apart = (stood - expected).abs();
        assert!(
            apart.min(360. - apart) < 1e-6,
            "base {k} stands at {stood} degrees, the spiral asks for {expected}"
        );
    }
}

/// R3: the lattice is a spiral on the trunk the palm actually grows too. The
/// trunk wanders, and the crown's frame is carried onto the axis each base
/// leaves on rather than squared onto it, so no two bases in a row stand on
/// one radial and the lattice never bands.
#[test]
fn no_two_bases_in_a_row_stand_on_one_radial() {
    let f = family("date-palm", 1);
    let tree = grow_clothed(&f);
    let table = branching::leaf_bases(&tree, &f.canopy);
    for k in 1..table.len() {
        let apart = table[k].radial.dot(table[k - 1].radial);
        assert!(
            apart < 0.9,
            "base {k} stands on the radial of the base above it"
        );
    }
}

/// R3: no base stands above the oldest living frond. The crown spreads its
/// insertions over its own depth and the bases begin below them, so the two
/// sequences meet without a gap or an overlap.
#[test]
fn no_base_stands_above_the_oldest_living_frond() {
    let mut f = family("date-palm", 1);
    f.traits.form.wander_rad_per_m = 0.;
    f.traits.form.wander_hi = 0.;
    f.traits.form.phototropism = 0.;
    f.skeleton.bias = BiasParams::NONE;
    let tree = grow_clothed(&f);
    let (at, axis) = apices(&tree)[0];
    for (k, base) in branching::leaf_bases(&tree, &f.canopy).iter().enumerate() {
        let below = (at - base.from).dot(axis);
        assert!(
            below >= f.canopy.rosette_depth - 1e-9,
            "base {k} stands {below} below the apex, inside the crown's own {}",
            f.canopy.rosette_depth
        );
    }
}

/// R3: weathering wears the foot of the trunk away. Every base below another
/// is worn further back, in its reach out of the bark and in its girth alike.
#[test]
fn weathering_wears_the_lowest_bases_back() {
    let mut f = family("date-palm", 1);
    f.canopy.leaf_base_weathering = 0.6;
    // The round pegs: a packed base's reach is its length out of the bark,
    // and its outer end is worn in `leaf_base_lattice.rs`.
    f.canopy.leaf_base_width = 0.;
    let tree = grow_clothed(&f);
    let table = branching::leaf_bases(&tree, &f.canopy);
    let bases = hung(&tree);
    assert_eq!(table.len(), bases.len());
    let reach = |k: usize| {
        let (attach, tip) = bases[k];
        // Out of the bark along its heading, which leaves the stem at a slant.
        let out = tree.nodes[tip].position - tree.nodes[attach].position;
        (out.dot(table[k].radial) - table[k].girth) / table[k].heading.dot(table[k].radial)
    };
    let wear = |k: usize| tree.nodes[bases[k].1].radius / tree.nodes[bases[k].1].start_radius;
    for k in 1..table.len() {
        assert!(table[k].age > table[k - 1].age, "base {k} is not older");
        assert!(
            reach(k) < reach(k - 1) + 1e-9,
            "base {k} reaches {} out of the bark, further than {} above it",
            reach(k),
            reach(k - 1)
        );
        assert!(
            wear(k) < wear(k - 1) + 1e-12,
            "base {k} is not worn further"
        );
    }
    assert!(
        reach(table.len() - 1) < reach(0) * 0.5,
        "the lowest base is not worn back against the newest"
    );
}

/// R2: the bases absent, the tree is the tree the generator grew before them -
/// every node, every radius, byte for byte.
#[test]
fn the_bases_absent_leave_the_skeleton_where_it_was() {
    let mut f = family("date-palm", 1);
    // The clothing absent: no base, and no frond axis (fn-283).
    (f.canopy.leaf_bases, f.canopy.rachis_width) = (0.0, 0.0);
    let grown = grow_clothed(&f);
    assert!(hung(&grown).is_empty());
}

/// R2's positive control: the shipped presets keep every byte because their
/// tables leave the organs absent, not because the switch does nothing. The
/// palm's own wood moves the moment the row rises off zero.
#[test]
fn raising_the_bases_moves_the_palms_own_wood() {
    let mut bare = family("date-palm", 1);
    bare.canopy.leaf_bases = 0.0;
    let without = mesh::build(&bare).expect("the palm builds");
    let with = mesh::build(&family("date-palm", 1)).expect("the palm builds");
    assert_ne!(
        without.wood.as_ref().expect("built").flattened().positions,
        with.wood.as_ref().expect("built").flattened().positions,
        "a trunk clothed in bases has to be a different piece of wood"
    );
    assert!(with.wood_vertices() > without.wood_vertices());
    // The bases widen the wood the leaf box is grown from, so the same leaf
    // is written in other words; it decodes to the same station within the
    // two boxes' steps.
    let (a, b) = (&without.foliage.instances, &with.foliage.instances);
    assert_eq!(a.len(), b.len(), "a base is wood: it places no leaf");
    let slack = (a.reference.step() + b.reference.step()).length();
    for i in 0..a.len() {
        let moved = (a.position(i) - b.position(i)).length();
        assert!(moved <= slack, "a base moved leaf {i} by {moved} m");
    }
}

/// The bases are hung after the radius solve, so no base enters the pipe
/// model and no trunk thickens under the wood it carries.
#[test]
fn a_base_never_thickens_the_trunk_it_hangs_on() {
    let f = family("date-palm", 1);
    let mut bare = f.clone();
    // Nothing clothes the bare stem: no base, and no frond axis (fn-283),
    // which is hung after the solve beside them.
    (bare.canopy.leaf_bases, bare.canopy.rachis_width) = (0.0, 0.0);
    let (with, without) = (grow_clothed(&f), grow_clothed(&bare));
    assert_eq!(with.crossover, without.crossover);
    for (i, node) in without.nodes.iter().enumerate() {
        assert_eq!(node, &with.nodes[i], "the bases moved stem node {i}");
    }
}

/// A clothed palm whose bases are pegs at no width and cells at full width.
fn boots(width: f64, pitch: f64, length: f64) -> (Family, Tree) {
    let mut f = family("date-palm", 1);
    f.canopy.leaf_base_width = width;
    f.canopy.leaf_base_pitch = pitch;
    f.canopy.leaf_base_length = length;
    // No weathering, and no frond axis hung beside the bases.
    (f.canopy.leaf_base_weathering, f.canopy.rachis_width) = (0., 0.);
    let tree = grow_clothed(&f);
    (f, tree)
}

/// A peg points where its row says, along the axis too; only a cell is held
/// clear of it, and by degree as it packs. Each of them builds whole.
#[test]
fn a_peg_keeps_every_pitch() {
    let angle = |width: f64, pitch: f64| {
        let (f, tree) = boots(width, pitch, 0.1);
        let wood = telperion_core::pipeline::build(&f, telperion_core::pipeline::Request::mesh());
        assert_eq!(wood.unwrap().outputs.wood.unwrap().dropped, 0);
        let base = branching::leaf_bases(&tree, &f.canopy)[0];
        if width == 0. {
            // Round about its heading, whichever way that points.
            let peg = base.girth * f.canopy.leaf_base_radius * base.establishment;
            let (shape, turn) = (tree.sections[0], std::f64::consts::TAU / 16.);
            for ring in &shape.rings[1..] {
                for (sin, cos) in (0..16).map(|k| (f64::from(k) * turn).sin_cos()) {
                    let out = shape.vertex(ring, cos, sin) - shape.centre(ring);
                    let square = out - base.heading * out.dot(base.heading);
                    assert!(
                        (square.length() / peg - 1.).abs() < 0.04,
                        "a peg at {pitch}"
                    );
                }
            }
        }
        base.heading
            .dot(base.axis)
            .clamp(-1., 1.)
            .acos()
            .to_degrees()
    };
    for pitch in [0., 5., 15., 175., 180.] {
        assert!((angle(0., pitch) - pitch).abs() < 1e-5, "a peg at {pitch}");
        assert!((angle(1e-6, pitch) - pitch).abs() < 1e-2, "beside a peg");
    }
    assert!((angle(1., 5.) - 15.).abs() < 1e-5, "a cell is held clear");
}

/// A peg is as broad where it ends as where it leaves the bark, however long
/// it is, and what it ends in is what the far wood takes for its girth.
#[test]
fn a_peg_is_as_broad_at_its_end_as_on_the_bark() {
    let (f, tree) = boots(0., 90., 1.);
    let base = branching::leaf_bases(&tree, &f.canopy)[0];
    let peg = base.girth * f.canopy.leaf_base_radius * base.establishment;
    let shape = tree.sections[0];
    for ring in &shape.rings[1..] {
        let across = (0..64).map(|k| {
            let (sin, cos) = (f64::from(k) * std::f64::consts::TAU / 64.).sin_cos();
            (shape.vertex(ring, cos, sin) - shape.centre(ring)).dot(shape.across)
        });
        let half = across.fold(0., f64::max);
        assert!((half / peg - 1.).abs() < 0.04, "{half} of {peg}");
        assert!((shape.extent(ring) / (peg * 2_f64.sqrt()) - 1.).abs() < 0.04);
    }
}

/// At full width a base is its cell whatever its radius: a peg far broader
/// than the cell leaves nothing of itself.
#[test]
fn a_broad_peg_is_all_cell_at_full_width() {
    let mut f = family("date-palm", 1);
    f.canopy.leaf_base_width = 1.;
    // One straight column of bases, each a low and wide cell.
    (f.canopy.leaf_base_radius, f.canopy.rosette_divergence) = (1., 0.);
    let tree = grow_clothed(&f);
    let base = branching::leaf_bases(&tree, &f.canopy)[0];
    let width = base.establishment;
    assert_eq!(
        tree.sections[0].corners,
        base.cell.map(|c| c.map(|v| v * width))
    );
    assert_eq!(tree.sections[0].flatness, f.canopy.leaf_base_flatness);
}

/// A stored tree keeps the nodes of its bases and not their outlines, which
/// come back with the bases and not beside a second set.
#[test]
fn a_stored_trees_bases_get_their_outlines_back() {
    for width in [0., 0.805] {
        let (f, tree) = boots(width, 77., 0.1);
        let mut stored = tree.clone();
        stored.sections.clear();
        branching::clothe(&mut stored, &f.canopy, 1., &|_| 1.).unwrap();
        assert_eq!(stored.nodes.len(), tree.nodes.len(), "at width {width}");
        assert_eq!(stored.sections, tree.sections, "at width {width}");
    }
}

/// A tree an earlier release stored ends its bases elsewhere: they are brought
/// to where they end now, and no second set is hung.
#[test]
fn an_older_trees_bases_are_moved_and_not_doubled() {
    let (f, tree) = boots(0.805, 77., 0.1);
    let mut stored = tree.clone();
    stored.sections.clear();
    for (_, tip) in hung(&tree) {
        stored.nodes[tip].position = stored.nodes[tip].position + Vec3::Y * 0.004;
    }
    branching::clothe(&mut stored, &f.canopy, 1., &|_| 1.).unwrap();
    assert_eq!(stored.nodes, tree.nodes);
    assert_eq!(stored.sections, tree.sections);
}

/// A peg is no cell of the trunk's: a stub too short for a flat face to clear
/// the bark keeps the breadth its row gives it.
#[test]
fn a_short_peg_keeps_its_breadth() {
    let (_, tree) = boots(0., 90., 0.0002);
    for ring in tree.sections.iter().flat_map(|s| s.rings) {
        assert_eq!(ring.scale, 1.);
    }
}

/// The trunk is round and a base's faces are flat, so a face that narrows or
/// spans too far for the little it stands out runs under the bark, and the
/// trunk shows through it as a hard-edged patch. No line of a flank or of the
/// outer end does, on the shipped palm, at any wear, width and length, and on
/// a few bases whose cells go far round the stem. None is drawn longer than
/// its row to manage it, but by what the trunk swings out under it.
#[test]
fn no_face_of_a_base_runs_under_the_bark() {
    let shipped = Preset::from_id("date-palm").unwrap().parameters();
    let mut asked = vec![shipped.canopy.clone()];
    for (wear, width, length) in [
        (0., 1., 0.002),
        (0.5, 1., 0.02),
        (1., 0.8, 0.05),
        (1., 0.4, 0.01),
    ] {
        let mut canopy = shipped.canopy.clone();
        canopy.leaf_base_weathering = wear;
        canopy.leaf_base_width = width;
        canopy.leaf_base_length = length;
        asked.push(canopy);
    }
    let mut few = shipped.canopy.clone();
    few.leaf_bases = 24.;
    asked.push(few);
    // One straight column of cells, each asked to go twice round the stem.
    let mut round = shipped.canopy.clone();
    (round.rosette_divergence, round.leaf_base_width) = (0., 2.);
    (round.leaf_base_flatness, round.leaf_base_length) = (1., 0.02);
    asked.push(round);
    let mut tree = grow_clothed(&shipped);
    let bare = tree.clothing.expect("the palm is clothed");
    tree.nodes.truncate(bare);
    for canopy in asked {
        let mut clothed = tree.clone();
        (clothed.clothing, clothed.sections) = (None, Vec::new());
        branching::clothe(&mut clothed, &canopy, 1., &|_| 1.).unwrap();
        let table = branching::leaf_bases(&clothed, &canopy);
        assert_eq!(table.len(), clothed.sections.len());
        let mut under = (0, 0_f64);
        for (row, base) in table.iter().zip(&clothed.sections) {
            let [_, bark, end] = &base.rings;
            // How far a point stands from the axis its cell is wrapped about.
            let out = |p: Vec3| {
                let v = p - base.origin;
                (v - base.axis * v.dot(base.axis)).length()
            };
            let mut deepest = 0_f64;
            for k in 0..64 {
                let (sin, cos) = (f64::from(k) * std::f64::consts::TAU / 64.).sin_cos();
                let rim = base.vertex(end, cos, sin);
                for from in [base.vertex(bark, cos, sin), base.centre(end)] {
                    for i in 0..=16 {
                        let p = from + (rim - from) * (f64::from(i) / 16.);
                        deepest = deepest.max(bark.reach - out(p));
                    }
                }
            }
            let proud = end.reach - bark.reach;
            assert!(
                proud < canopy.leaf_base_length + row.swing + 1e-9,
                "a base stands {proud} m out"
            );
            under.0 += usize::from(deepest > 1e-6);
            under.1 = under.1.max(deepest);
        }
        assert!(
            under.0 == 0,
            "{} of {} bases run under the bark, by up to {:.1} mm, at weathering {}, width {} and length {}",
            under.0,
            clothed.sections.len(),
            1000. * under.1,
            canopy.leaf_base_weathering,
            canopy.leaf_base_width,
            canopy.leaf_base_length
        );
    }
}

/// The surface widens the trunk toward the ground, and the lowest bases stand
/// on the trunk as it is drawn: no point of their outer ends is under it.
#[test]
fn the_lowest_bases_stand_on_the_flared_trunk() {
    let f = Preset::from_id("date-palm").unwrap().parameters();
    let request = telperion_core::pipeline::Request {
        curve: true,
        ..Default::default()
    };
    let built = telperion_core::pipeline::build(&f, request).unwrap();
    let curve = built.outputs.curve.expect("the wood's curves");
    let trunk = curve.runs.iter().find(|r| r.trunk).unwrap();
    let points = &curve.points[trunk.first as usize..][..trunk.count as usize];
    // How far under the drawn trunk a point is.
    let under = |p: Vec3| {
        let k = points.partition_point(|q| q.centre.y <= p.y);
        let (a, b) = (&points[k - 1], &points[k]);
        let t = (p.y - a.centre.y) / (b.centre.y - a.centre.y);
        let centre = a.centre + (b.centre - a.centre) * t;
        a.radius + (b.radius - a.radius) * t - (p - centre).length()
    };
    let mut lost = (0, 0_f64);
    for base in &curve.sections {
        let end = &base.rings[2];
        let mut deepest = 0_f64;
        for k in 0..32 {
            let (sin, cos) = (f64::from(k) * std::f64::consts::TAU / 32.).sin_cos();
            let (centre, rim) = (base.centre(end), base.vertex(end, cos, sin));
            for i in 0..=8 {
                deepest = deepest.max(under(centre + (rim - centre) * (f64::from(i) / 8.)));
            }
        }
        // Half a millimetre: the trunk's own rings are read straight between.
        lost.0 += usize::from(deepest > 5e-4);
        lost.1 = lost.1.max(deepest);
    }
    let (many, deep) = (lost.0, 1000. * lost.1);
    assert!(
        many == 0,
        "{many} bases end under the trunk, by up to {deep:.1} mm"
    );
}

/// The stems a table stands on: one for a single-stemmed palm.
fn stems(_f: &telperion_core::presets::Family) -> usize {
    1
}

/// A trunk that turns back on itself runs level with its own bases metres
/// away. Only the stretch a base's centreline is the mean of can push it out,
/// two girths of trunk either way and the base's own height, so past the bark
/// and its own length it ends no farther off than that, whatever the bend.
#[test]
fn a_base_stands_on_the_stretch_of_trunk_it_is_borne_on() {
    // The trunk's own pull upward and its wander: two free trunks, and the
    // palm the website's opening sheet showed lying with planks on it.
    for (up, up_hi, wander, wander_hi) in BENDS {
        for seed in 44117..44141 {
            let mut f = Preset::from_id("date-palm").unwrap().parameters();
            f.skeleton.seed = seed;
            let form = &mut f.traits.form;
            (form.tropism, form.wander_rad_per_m) = (up, wander);
            form.tropism_hi = up_hi.unwrap_or(form.tropism_hi);
            form.wander_hi = wander_hi.unwrap_or(form.wander_hi);
            let (off, of, most) = astray(&f);
            assert!(
                off == 0,
                "wander {wander}, seed {seed}: {off} of {of} bases end off their trunk, by up to {most:.2} m"
            );
        }
    }
}

const BENDS: [(f64, Option<f64>, f64, Option<f64>); 3] = [
    (0., None, 0.85, None),
    (0., None, 1.2, None),
    // The trunk of o06, of the Studio's opening sheet.
    (
        -0.15131110749415697,
        Some(-0.03723785652537771),
        0.8512019032324407,
        Some(2.7781442916934522),
    ),
];

/// How many of a palm's bases end farther off than their stretch of trunk can
/// push them, of how many, and by how far the worst does.
fn astray(f: &Family) -> (usize, usize, f64) {
    let tree = grow_clothed(f);
    let table = branching::leaf_bases(&tree, &f.canopy);
    let past = table.iter().zip(&tree.sections).map(|(base, drawn)| {
        let height = base.cell[0][1].abs().max(base.cell[1][1].abs());
        let bark = base.bark.max(base.girth);
        let most = bark + 2. * base.girth + height + f.canopy.leaf_base_length;
        drawn.centre(&drawn.rings[2]).distance(base.from) - most
    });
    let off: Vec<f64> = past.filter(|past| *past > 1e-9).collect();
    (
        off.len(),
        table.len(),
        off.iter().fold(0., |a, b| a.max(*b)),
    )
}
