use super::*;

fn planted_jump(split: bool) {
    compare(
        |draw| {
            let mut first = [linear(180); 13];
            let last = if split { 7 } else { 6 };
            first[6..=last].fill(linear(154));
            let mut second = first;
            let code = match draw {
                Draw::Page if split => 153,
                Draw::Page => 152,
                Draw::First | Draw::Second => display((linear(153) + linear(155)) / 2.),
            };
            second[6..=last].fill(linear(code));
            let mut centre = 128;
            if split {
                // Track the other half of the same border in the second frame.
                second.rotate_left(1);
                centre += 1;
            }
            vec![
                vec![Row {
                    centre: 128,
                    light: first,
                }],
                vec![Row {
                    centre,
                    light: second,
                }],
            ]
        },
        true,
    );
}

#[test]
#[should_panic(expected = "excess <= 0.")]
fn a_two_code_jump_at_the_centre_is_rejected() {
    planted_jump(false);
}

#[test]
#[should_panic(expected = "excess <= 0.")]
fn a_jump_split_at_a_pixel_border_is_rejected() {
    planted_jump(true);
}

#[test]
#[should_panic(expected = "shoot outside common window")]
fn an_escaping_shoot_fails_the_pan() {
    let frames = [128, 131].map(|centre| {
        vec![Row {
            centre,
            light: [0.; 13],
        }]
    });
    excess_jump(&frames, &frames, &frames);
}

fn missing(some: bool) {
    compare(
        |_| {
            let mut rows = Vec::new();
            for i in 0..3 {
                let mut light = [1.; 13];
                if some && i != 1 {
                    light[6] = 0.8;
                }
                rows.push(Row { centre: 128, light });
            }
            vec![rows]
        },
        false,
    );
}

#[test]
#[should_panic(expected = "blank row")]
fn all_blank_is_rejected() {
    missing(false);
}

#[test]
#[should_panic(expected = "blank row")]
fn one_blank_in_all_three_is_rejected() {
    missing(true);
}
