//! Draws one tree alone from so far away: on the part of the screen it fills,
//! and judged by the whole of it.
use super::{lent::Lent, linear, Seen, Subject, NEARER, PETALS_NEARER, SCREEN};
use crate::{Camera, DiagnosticMode, SceneRow, FIELD_OF_VIEW};
use telperion_core::math::Vec3;

/// The forest of `subject` alone, seen from `distance` metres.
pub(super) fn drawn(forest: &mut Lent, subject: &Subject, distance: f64) -> Seen {
    let window = (subject.window(distance), 1.0);
    drawn_on(forest, subject.tall(), distance, window)
}

/// The same under each of `scenes`.
pub(super) fn drawn_under(
    forest: &mut Lent,
    subject: &Subject,
    distance: f64,
    scenes: &[SceneRow],
) -> Vec<Seen> {
    let window = (subject.window(distance), 1.0);
    lit_by(forest, subject.tall(), distance, window, scenes)
}

/// On part of a screen so many times as large.
pub(super) fn drawn_on(
    forest: &mut Lent,
    tall: f64,
    distance: f64,
    screen: ([u32; 2], f64),
) -> Seen {
    let scene = *forest.scene.row();
    let mut seen = lit_by(forest, tall, distance, screen, &[scene]);
    seen.remove(0)
}

/// Draws until nothing moves any more and looks at none of it.
pub(super) fn settle(forest: &mut Lent, subject: &Subject, distance: f64) {
    let window = subject.window(distance);
    let camera = eye(subject.tall(), distance, (window, 1.0));
    forest.judge_on((window, 1.0));
    settled(forest, &camera, window);
}

/// What a tree is drawn with follows the view within six frames.
pub(super) fn settled(forest: &mut Lent, camera: &Camera, screen: [u32; 2]) {
    let size = screen.into();
    let frame = forest.frame("settling", size);
    for _ in 0..6 {
        forest.draw_blocking(camera, size, frame.target()).unwrap();
    }
}

/// The eye before a tree, on part of a screen so many times as large.
pub(super) fn eye(tall: f64, distance: f64, (screen, larger): ([u32; 2], f64)) -> Camera {
    let part = f64::from(screen[1]) / (larger * f64::from(SCREEN[1]));
    Camera {
        // Below a shrub's middle, which else hides ground and no sky.
        position: Vec3::new(0.0, f64::min(1.7, 0.4 * tall), distance),
        target: Vec3::new(0.0, 0.5 * tall, 0.0),
        field_of_view: 2.0
            * (part * (0.5 * FIELD_OF_VIEW).to_radians().tan())
                .atan()
                .to_degrees(),
        near: 0.1,
        far: 1200.0,
    }
}

/// The same view under each of `scenes`, each with a black picture of its own.
pub(super) fn lit_by(
    forest: &mut Lent,
    tall: f64,
    distance: f64,
    (screen, larger): ([u32; 2], f64),
    scenes: &[SceneRow],
) -> Vec<Seen> {
    let camera = eye(tall, distance, (screen, larger));
    forest.judge_on((screen, larger));
    let mut before = None;
    let mut picture = |scene, mode, nearer| {
        forest.set_scene(scene);
        forest.set_diagnostic_mode(mode);
        PETALS_NEARER.set(nearer);
        // In black the same is drawn as in the light.
        if before.replace(nearer) != Some(nearer) {
            settled(forest, &camera, screen);
        }
        let still = forest.render(&camera, screen[0], screen[1]).unwrap();
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        linear(&still)
    };
    let (black, finest) = (DiagnosticMode::WindActivity, NEARER.get());
    // In their finest mesh, petals smaller than a pixel have no true colour.
    let lit: Vec<_> = scenes
        .iter()
        .map(|&scene| picture(scene, DiagnosticMode::Off, 1.0))
        .collect();
    let petals: Vec<_> = scenes
        .iter()
        .map(|&scene| (finest > 1.0).then(|| picture(scene, black, 1.0)))
        .collect();
    let black: Vec<_> = scenes
        .iter()
        .map(|&scene| picture(scene, black, finest))
        .collect();
    PETALS_NEARER.set(1.0);
    let pictures = lit.into_iter().zip(petals).zip(black);
    let seen = |((lit, petals), black)| Seen {
        size: screen,
        lit,
        black,
        petals,
    };
    pictures.map(seen).collect()
}

/// How many pixels long a metre is so far off.
pub(super) fn metre(distance: f64) -> f64 {
    f64::from(SCREEN[1]) / (2.0 * distance * (0.5 * FIELD_OF_VIEW).to_radians().tan())
}
