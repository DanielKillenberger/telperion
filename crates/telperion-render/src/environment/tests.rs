//! The page's scene as the grower, the preview and the pointer read it
//! (studio-environment-and-pruning R3-R6, R8).
use super::preview::{Part, Preview};
use super::*;
use telperion_core::{math::Vec3, mesh::GrowthSession, presets::Preset};

mod scenarios;

fn inside(shape: &Convex, p: P3) -> bool {
    (shape.planes.iter()).all(|&(point, normal)| dot(normal, sub(p, point)) <= 1e-9)
}

fn length(v: P3) -> f64 {
    dot(v, v).sqrt()
}

#[test]
fn a_box_is_the_cores_cuboid_to_the_bit() {
    let (center, half) = ([1.5, 2., -0.75], [0.5, 2., 3.]);
    for yaw in [0., 0.3, -1.2, std::f64::consts::FRAC_PI_2] {
        let ours = Convex::cuboid(center, half, yaw).solid();
        assert_eq!(ours, Solid::cuboid([0.; 3], 0., center, half, yaw), "{yaw}");
    }
    // Yaw turns world +X towards -Z, as a tree's does.
    let turned = Convex::cuboid([0.; 3], [2., 1., 0.5], std::f64::consts::FRAC_PI_2);
    assert!(inside(&turned, [0., 0., -1.9]) && !inside(&turned, [1.9, 0., 0.]));
}

#[test]
fn every_shape_is_convex_closed_and_as_wide_as_stated() {
    let center = [0.5, 3., -1.];
    let shapes = [
        ("box", Convex::cuboid(center, [1., 2., 0.5], 0.4), 6, 8),
        ("cylinder", Convex::cylinder(center, 1.5, 4.), 26, 48),
        ("sphere", Convex::sphere(center, 2.), 80, 42),
    ];
    for (name, shape, planes, corners) in shapes {
        assert_eq!(
            (shape.planes.len(), shape.corners.len()),
            (planes, corners),
            "{name}"
        );
        assert!(shape.corners.iter().all(|&c| inside(&shape, c)), "{name}");
        assert!(inside(&shape, center), "{name}");
        // Every face is a closed polygon of at least three corners, and
        // every corner belongs to at least three faces.
        let faces = shape.faces();
        assert!(faces.iter().all(|f| f.len() >= 3), "{name}");
        for corner in &shape.corners {
            let shared = faces.iter().filter(|f| f.contains(corner)).count();
            assert!(shared >= 3, "{name}: {shared}");
        }
    }
}

/// The furthest a shape's surface stands from the true radius, as a share
/// of it: its corners outside, its faces' nearest points inside.
fn radial_error(shape: &Convex, radius: f64, from_axis: impl Fn(P3) -> f64) -> f64 {
    let out = shape.corners.iter().map(|&c| from_axis(c) / radius - 1.);
    let within = shape.planes.iter().filter_map(|&(point, normal)| {
        let flat = from_axis(along([0.; 3], normal, 1.));
        (flat > 0.5).then(|| 1. - dot(point, normal) / radius)
    });
    out.chain(within).fold(0., |m: f64, e| m.max(e.abs()))
}

#[test]
fn a_cylinder_and_a_sphere_stand_within_their_measured_radial_error() {
    let cylinder = Convex::cylinder([0.; 3], 2., 3.);
    let around = radial_error(&cylinder, 2., |p| p[0].hypot(p[2]));
    let sphere = Convex::sphere([0.; 3], 2.);
    let about = radial_error(&sphere, 2., length);
    println!(
        "radial error: cylinder {:.4} %, sphere {:.4} %",
        around * 100.,
        about * 100.
    );
    // 24 sides: 1 / cos(pi / 24) balanced either side of the radius.
    assert!(around > 0.004 && around < 0.0044, "{around}");
    assert!(about > 0.02 && about < 0.045, "{about}");
    // Balanced: the corners stand as far out as the nearest face stands in.
    let far = sphere.corners.iter().map(|&c| length(c)).fold(0., f64::max);
    let near = (sphere.planes.iter())
        .map(|&(p, n)| dot(p, n))
        .fold(f64::MAX, f64::min);
    assert!(((far - 2.) - (2. - near)).abs() < 1e-12);
}

#[test]
fn a_ray_enters_a_shape_where_its_planes_say() {
    let shapes = [
        Convex::cuboid([0., 1., 0.], [1., 1., 2.], 0.7),
        Convex::cylinder([0., 1., 0.], 1., 2.),
        Convex::sphere([0., 1., 0.], 1.),
    ];
    for shape in &shapes {
        let mut met = 0;
        for k in 0..400 {
            let (a, b) = (f64::from(k) * 0.37, f64::from(k) * 0.011);
            let origin = [6. * a.cos(), 1. + 4. * (b * 7.).sin(), 6. * a.sin()];
            let aim = [
                1.4 * (b * 13.).sin(),
                1. + 1.4 * (b * 5.).cos(),
                1.4 * (a * 3.).sin(),
            ];
            let ray = unit(sub(aim, origin));
            match shape.enter(origin, ray) {
                Some(t) => {
                    met += 1;
                    assert!(t > 0. && inside(shape, along(origin, ray, t + 1e-7)));
                    assert!(!inside(shape, along(origin, ray, t - 1e-6)));
                }
                // A ray that misses holds no point inside along its way.
                None => assert!(
                    (0..600).all(|s| !inside(shape, along(origin, ray, f64::from(s) * 0.02)))
                ),
            }
        }
        assert!(met > 50 && met < 400, "{met}");
        assert_eq!(shape.enter([0., 1., 0.], [1., 0., 0.]), Some(0.));
        assert_eq!(shape.enter([9., 1., 0.], [1., 0., 0.]), None);
    }
}

#[test]
fn a_shape_the_page_states_wrongly_is_refused_by_name() {
    let refused = |json: &str, word: &str| {
        let error = obstacles(json).expect_err(json).to_string();
        assert!(error.contains(word), "{json}: {error}");
    };
    refused("{}", "must be a list");
    refused(r#"[{"kind":"box"}]"#, "id must be named");
    refused(
        r#"[{"id":"a","kind":"cone","center":[0,0,0]}]"#,
        "unknown kind \"cone\"",
    );
    refused(
        r#"[{"id":"a","kind":"box","center":[0,1,0],"size":[1,0,1],"yaw":0}]"#,
        "size",
    );
    refused(
        r#"[{"id":"a","kind":"box","center":[0,1,0],"size":[1,-2,1],"yaw":0}]"#,
        "above zero",
    );
    refused(
        r#"[{"id":"a","kind":"box","center":[0,null,0],"size":[1,1,1],"yaw":0}]"#,
        "center",
    );
    refused(
        r#"[{"id":"a","kind":"box","center":[0,1],"size":[1,1,1],"yaw":0}]"#,
        "center",
    );
    refused(
        r#"[{"id":"a","kind":"box","center":[0,1,0],"size":[1,1,1]}]"#,
        "yaw",
    );
    refused(
        r#"[{"id":"a","kind":"sphere","center":[0,1,0],"radius":0}]"#,
        "radius = 0",
    );
    refused(
        r#"[{"id":"a","kind":"cylinder","center":[0,1,0],"radius":1,"height":-1}]"#,
        "height",
    );
    refused(
        r#"[{"id":"a","kind":"sphere","center":[0,1,0],"radius":1e999}]"#,
        "obstacles",
    );
    for (json, word) in [
        (
            r#"{"kind":"plane","point":[0,1,0],"outward":[0,0,0]}"#,
            "outward",
        ),
        (r#"{"kind":"plane","point":[0,1,0]}"#, "outward"),
        (
            r#"{"kind":"box","center":[0,1,0],"size":[0,1,1],"yaw":0}"#,
            "size",
        ),
        (r#"{"kind":"ball"}"#, "unknown kind"),
    ] {
        let error = region(json).expect_err(json).to_string();
        assert!(
            error.starts_with("invalid input: cut region") && error.contains(word),
            "{error}"
        );
    }
    let named = obstacles(r#"[{"id":"roof","kind":"sphere","center":[0,1,0],"radius":-1}]"#);
    assert_eq!(
        named.unwrap_err().to_string(),
        "invalid input: obstacle \"roof\": radius = -1 must be above zero"
    );
}

#[test]
fn an_obstacle_round_the_trees_base_is_refused_by_the_grower_and_the_tree_stays() {
    let mut family = Preset::Ordinary.parameters();
    family.age = 4.;
    let mut tree = GrowthSession::begin(family).unwrap();
    tree.grow_to(2.).unwrap();
    let before = tree.drawn(2.).unwrap();
    let round =
        obstacles(r#"[{"id":"pot","kind":"cylinder","center":[0,0.5,0],"radius":1,"height":2}]"#);
    tree.set_occluders(occluders(&round.unwrap()));
    let refused = tree.grow_to(3.).unwrap_err().to_string();
    assert!(
        refused.contains("occluder encloses the tree's base"),
        "{refused}"
    );
    // The refusal moved nothing: the same year draws the same tree.
    assert_eq!(tree.committed(), 2);
    assert_eq!(tree.drawn(2.).unwrap().curve, before.curve);
}

/// A camera after an orbit, a pan and a zoom, by its pose.
fn cameras() -> Vec<Camera> {
    let pose = |position: [f64; 3], target: [f64; 3]| Camera {
        position: Vec3::new(position[0], position[1], position[2]),
        target: Vec3::new(target[0], target[1], target[2]),
        field_of_view: crate::FIELD_OF_VIEW,
        near: 0.1,
        far: 400.,
    };
    vec![
        pose([0., 4., 14.], [0., 3., 0.]),
        pose([9., 8., -6.], [0., 3., 0.]),
        pose([-3., 1.2, 2.5], [1.5, 2., -0.5]),
        pose([30., 22., 31.], [2., 6., -4.]),
    ]
}

/// The CSS pixel a world point is drawn at through the renderer's own matrix.
fn pixel(camera: &Camera, (width, height): (f64, f64), p: P3) -> [f64; 2] {
    let m = camera.view_projection(width / height).map(f64::from);
    let row = |r: usize| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r];
    let (x, y, w) = (row(0), row(1), row(3));
    [(x / w + 1.) / 2. * width, (1. - y / w) / 2. * height]
}

/// The page's own conversion from a pointer's CSS pixel to the ray's point.
fn ndc((width, height): (f64, f64), [x, y]: [f64; 2]) -> [f64; 2] {
    [2. * x / width - 1., 1. - 2. * y / height]
}

#[test]
fn a_pointers_ray_passes_through_the_pixel_it_was_cast_from() {
    for size in [(1280., 900.), (390., 844.)] {
        // The backing store rounds at each ratio; the aspect is its own.
        for ratio in [1.0f64, 2.0] {
            let backing = ((size.0 * ratio).round(), (size.1 * ratio).round());
            let aspect = backing.0 / backing.1;
            for camera in cameras() {
                for css in [
                    [0., 0.],
                    [size.0 / 2., size.1 / 2.],
                    [size.0 - 3., 17.],
                    [41.5, size.1 - 9.25],
                ] {
                    let (origin, ray) = world_ray(&camera, aspect, ndc(size, css));
                    assert!((length(ray) - 1.).abs() < 1e-12);
                    for reach in [0.5, 7., 120.] {
                        let back = pixel(&camera, size, along(origin, ray, reach));
                        let off = (back[0] - css[0]).hypot(back[1] - css[1]);
                        assert!(off < 0.01, "{size:?} x{ratio} {css:?} at {reach}: {off} px");
                    }
                }
            }
        }
    }
}

const SCENE: &str = r#"{
  "obstacles": [
    {"id":"wall","kind":"box","center":[3,2,0],"size":[0.5,4,6],"yaw":0,"state":"selected"},
    {"id":"drum","kind":"cylinder","center":[-3,1,0],"radius":1,"height":2},
    {"id":"ghost","kind":"sphere","center":[0,1,4],"radius":1,"state":"ghost"}
  ],
  "cuts": [{"region":{"kind":"plane","point":[0,2.5,0],"outward":[0,-1,0]},"reach":3}]
}"#;

#[test]
fn the_pointer_meets_the_obstacle_drawn_under_it_within_two_pixels() {
    let scene = Preview::parse(SCENE).unwrap();
    for size in [(1280., 900.), (390., 844.)] {
        for camera in cameras().into_iter().take(2) {
            let cast =
                |p: P3| world_ray(&camera, size.0 / size.1, ndc(size, pixel(&camera, size, p)));
            // Aimed at a point on each shape's near side, the ray meets
            // that shape, at a place drawn within two pixels of the aim.
            for (id, aim) in [("wall", [3., 2., 0.]), ("drum", [-3., 1., 0.])] {
                let (origin, ray) = cast(aim);
                let pick = scene.pick(origin, ray).expect(id);
                assert_eq!((pick.id.as_str(), pick.part), (id, Part::Body));
                let [a, b] = [pixel(&camera, size, pick.point), pixel(&camera, size, aim)];
                assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 2., "{id}");
            }
            // The selected wall's handle stands above its top; the drum has none.
            let (origin, ray) = cast([3., 4.6, 0.]);
            let lift = scene.pick(origin, ray).expect("the wall's handle");
            assert_eq!((lift.id.as_str(), lift.part), ("wall", Part::Height));
            // A ghost is not met, and neither is the open ground.
            let (origin, ray) = cast([0., 1., 4.]);
            assert!(scene.pick(origin, ray).is_none_or(|p| p.id != "ghost"));
            // Nor is the same sphere once the grower has refused it there.
            let refused =
                Preview::parse(&SCENE.replace(r#""state":"ghost""#, r#""state":"invalid""#));
            assert!(refused
                .unwrap()
                .pick(origin, ray)
                .is_none_or(|p| p.id != "ghost"));
            let (origin, ray) = cast([0., 0., -2.5]);
            assert_eq!(scene.pick(origin, ray), None);
            // Ground placement: the ray through a ground point's pixel
            // meets the ground back at that point.
            let spot = [1.25, 0., -2.];
            let (origin, ray) = cast(spot);
            let ground = along(origin, ray, -origin[1] / ray[1]);
            assert!(length(sub(ground, spot)) < 1e-6);
        }
    }
}

#[test]
fn the_preview_draws_what_the_scene_holds_and_nothing_for_nothing() {
    let none = Preview::default();
    assert!(none.vertices().is_empty());
    assert_eq!(Preview::parse("{}").unwrap(), none);
    let scene = Preview::parse(SCENE).unwrap();
    let vertices = scene.vertices();
    assert!(!vertices.is_empty() && vertices.len() % 3 == 0);
    // Every corner drawn belongs to the scene: none strays past its reach.
    assert!(vertices
        .iter()
        .all(|v| v.position.iter().all(|c| c.abs() < 8.)));
    // Faces stand where they are; an edge's corners carry a side to widen by.
    let (faces, edges): (Vec<&preview::Vertex>, Vec<&preview::Vertex>) =
        vertices.iter().partition(|v| v.side == 0.);
    assert!(faces.len() > 100 && edges.len() > 100);
    assert!(faces
        .iter()
        .all(|v| v.position == v.other && v.colour[3] < 1.));
    assert!(edges
        .iter()
        .all(|v| v.position != v.other && v.side.abs() == 1.));
    // The cut is amber, the obstacles blue-grey, and only the cut is hatched.
    let amber = vertices
        .iter()
        .filter(|v| v.colour[0] == 1. && v.colour[2] < 0.3);
    assert!(amber.count() > 60);
    let unknown = Preview::parse(
        r#"{"obstacles":[{"id":"a","kind":"sphere","center":[0,1,0],"radius":1,"state":"lit"}]}"#,
    );
    assert!(unknown
        .unwrap_err()
        .to_string()
        .contains("unknown state \"lit\""));
    let cut = Preview::parse(
        r#"{"cuts":[{"region":{"kind":"plane","point":[0,1,0],"outward":[0,1,0]}}]}"#,
    );
    assert!(cut.unwrap_err().to_string().contains("reach"));
}
