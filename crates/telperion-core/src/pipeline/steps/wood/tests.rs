use super::*;

#[test]
fn only_a_stick_wider_than_its_chord_gives_the_leader_its_own_run() {
    // Three runs in one box. The two side runs tie, so their order matters.
    let gather = Gather {
        size: 2.0,
        parted: false,
        tips: false,
    };
    let stretch = |run, point, a, b, radius| Stretch {
        ends: [a, b],
        radii: [radius; 2],
        run,
        point,
        dead: false,
        sky: 1.0,
    };
    let gather_with = |radius| {
        let twigs = [
            stretch(0, 1, Vec3::ZERO, Vec3::X, radius),
            stretch(1, 1, Vec3::ZERO, Vec3::Y * 0.5, 0.25),
            stretch(1, 2, Vec3::Y * 0.5, Vec3::Y, 0.25),
            stretch(2, 1, Vec3::ZERO, Vec3::Z, radius),
        ];
        Sticks::gathered(&twigs, gather, 1.0).0
    };

    let equal = gather_with(0.125);
    assert_eq!(equal.len(), 1);
    assert_eq!(equal[0].twig.half, 0.5);
    assert!(equal[0].leader);

    let wide = gather_with(0.25);
    assert_eq!(wide.len(), 2);
    assert!(wide[0].leader && !wide[1].leader);
    assert_eq!(wide[0].twig.ends, [Vec3::ZERO, Vec3::Y]);
    assert_eq!(wide[0].twig.half, 0.25);
    assert_eq!(wide[1].twig.ends, [Vec3::ZERO, Vec3::X]);
    assert_eq!(wide[1].twig.half, 0.5);
}
