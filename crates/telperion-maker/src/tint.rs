//! Bark and leaf colour read off the photographs: the middle of the trunk's
//! and of the leaves' photograph beside the same middle of our picture. A
//! photograph's light is unknown, blue in the shade and yellow at evening, so
//! its hue counts in good part and its brightness by half.
use serde_json::Value;
use telperion_core::Family;

use super::moves::CHANNELS;
use super::parts::{self, Part};
use crate::reply::Stop;
use crate::rows::{self, Change};
use crate::sheet::{Image, Tile};

pub type Colour = [f64; 3];

/// How much of a photograph's hue, and of its brightness, counts.
const HUE: f64 = 0.7;
const LIGHT: f64 = 0.5;
/// Colours neither photograph shows: green shoots, what grows on bark, light
/// through a leaf, and what a leaf turns as it dies.
const UNSEEN: [&str; 4] = ["shoot", "lichen", "transmission", "leafDead"];

/// An sRGB byte as the light it stands for.
pub fn linear(v: u8) -> f64 {
    let v = f64::from(v) / 255.0;
    match v <= 0.04045 {
        true => v / 12.92,
        false => ((v + 0.055) / 1.055).powf(2.4),
    }
}

/// The light `#rrggbb` stands for.
pub fn colour(text: &str) -> Option<Colour> {
    let digits = text.strip_prefix('#').filter(|d| d.len() == 6)?;
    let bits = u32::from_str_radix(digits, 16).ok()?;
    let [_, rgb @ ..] = bits.to_be_bytes();
    Some(rgb.map(linear))
}

/// `colour` as a picture holds it.
fn bytes(colour: Colour) -> [u8; 3] {
    colour.map(|v| {
        let v = match v <= 0.0031308 {
            true => 12.92 * v,
            false => 1.055 * v.powf(1.0 / 2.4) - 0.055,
        };
        (255.0 * v.clamp(0.0, 1.0)).round() as u8
    })
}

/// `colour` as `#rrggbb`.
pub fn hex(colour: Colour) -> String {
    let [r, g, b] = bytes(colour);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Bark is anything but sky and clear green; a leaf is clear green or, where
/// wax covers it, blue-green, which a sky is not.
fn counts(part: Part, [r, g, b]: [u8; 3]) -> bool {
    let [r, g, b] = [r, g, b].map(f64::from);
    let green = g > 1.12 * r.max(b) || (g > 1.02 * r && g > 1.45 * b);
    let waxen = g > 1.15 * r && b < 1.15 * g;
    match part {
        Part::Leaves => green || waxen,
        Part::Flowers => !green,
        Part::Bark => !green && b < 1.15 * r,
    }
}

/// The median colour of `part` in the middle of `image`; none where too
/// little of the middle is that.
fn seen(image: &Image, part: Part) -> Option<Colour> {
    // A trunk stands upright in the middle, leaves lie about it.
    let wide = if part == Part::Bark { 0.12 } else { 0.35 };
    let within = |at: u32, of: u32, half: f64| {
        let off = (f64::from(at) + 0.5) / f64::from(of) - 0.5;
        off.abs() < half
    };
    let mut held: [Vec<u8>; 3] = Default::default();
    let mut all = 0;
    for (n, p) in image.rgba.chunks_exact(4).enumerate() {
        let (x, y) = (n as u32 % image.width, n as u32 / image.width);
        if !within(x, image.width, wide) || !within(y, image.height, 0.3) {
            continue;
        }
        all += 1;
        if counts(part, [p[0], p[1], p[2]]) {
            (0..3).for_each(|c| held[c].push(p[c]));
        }
    }
    if held[0].len() * 6 < all {
        return None;
    }
    Some(held.map(|mut v| {
        v.sort_unstable();
        linear(v[v.len() / 2])
    }))
}

/// The colour the leaves of `family` have by themselves, where they are red or
/// golden and shall be green: a picture does not tell such a leaf from bark.
fn turning(family: &Family, wanted: Colour) -> Option<Colour> {
    let m = &family.material;
    let leaf = [m.leaf_front_red, m.leaf_front_green, m.leaf_front_blue];
    let green = |colour| counts(Part::Leaves, bytes(colour));
    (green(wanted) && !green(leaf)).then_some(leaf)
}

/// Both sides of the leaves of `family`.
fn sides(family: &mut Family) -> [[&mut f64; 3]; 2] {
    let m = &mut family.material;
    [
        [
            &mut m.leaf_front_red,
            &mut m.leaf_front_green,
            &mut m.leaf_front_blue,
        ],
        [
            &mut m.leaf_back_red,
            &mut m.leaf_back_green,
            &mut m.leaf_back_blue,
        ],
    ]
}

/// `made` with each side of its leaves that was green in `family` and no longer
/// is drawn to the hue of `wanted` instead, as far as it stays green. A picture
/// shows only what is green, so such a side would be out of its sight and drawn
/// on without end.
fn kept_green(family: &Family, mut made: Family, wanted: Colour) -> Family {
    let green = |colour: &Colour| counts(Part::Leaves, bytes(*colour));
    let mut before = family.clone();
    for (was, is) in sides(&mut before).into_iter().zip(sides(&mut made)) {
        let (was, now) = (was.map(|v| *v), is.each_ref().map(|v| **v));
        if !green(&wanted) || !green(&was) || green(&now) {
            continue;
        }
        let bright = light(now) / light(wanted);
        let drawn = |far: i32| {
            let far = f64::from(far) / 4.0;
            [0, 1, 2].map(|c| was[c] + far * ((wanted[c] * bright).min(1.0) - was[c]))
        };
        let kept = (0..=4).rev().map(drawn).find(green).unwrap_or(was);
        is.into_iter().zip(kept).for_each(|(v, k)| *v = k);
    }
    made
}

fn light([r, g, b]: Colour) -> f64 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Our colour drawn towards theirs, as far as a photograph can be trusted.
fn towards(ours: Colour, theirs: Colour) -> Colour {
    let whole = light(theirs) / light(ours).max(1e-4);
    [0, 1, 2].map(|c| {
        let own = theirs[c] / ours[c].max(1e-4);
        ours[c] * (own / whole).powf(HUE) * whole.powf(LIGHT)
    })
}

/// How the bark and the leaves shall look in our pictures.
#[derive(Default, Clone, Copy)]
pub struct Wanted {
    pub bark: Option<Colour>,
    pub leaves: Option<Colour>,
}

impl Wanted {
    /// What the photographs ask of a tree whose `bark` and `spray` are drawn.
    pub fn of(photographs: &[Tile], bark: &Image, spray: &Image) -> Self {
        let read = |slot: &str, part, ours: &Image| {
            let (_, photo) = photographs.iter().find(|(name, _)| name == slot)?;
            Some(towards(seen(ours, part)?, seen(photo, part)?))
        };
        Self {
            bark: read("trunk", Part::Bark, bark),
            leaves: read("leaves", Part::Leaves, spray),
        }
    }

    /// What `told` says in colours, by a maker who keeps the photographs.
    pub fn told(told: &Value) -> Self {
        let read = |name: &str| told[name].as_str().and_then(colour);
        Self {
            bark: read("bark_colour"),
            leaves: read("leaf_colour"),
        }
    }

    /// These, and `other` where these say nothing.
    pub fn or(self, other: Self) -> Self {
        Self {
            bark: self.bark.or(other.bark),
            leaves: self.leaves.or(other.leaves),
        }
    }
}

/// How far a channel may be off and still look the same.
const SAME: f64 = 0.12;

/// `family` with the colours of its bark and leaves changed by as much as its
/// pictures are off what is `wanted`; none where they look so already. What
/// tints and weathers a colour is thereby reckoned with.
pub fn matched(
    family: &Family,
    wanted: &Wanted,
    bark: &Image,
    spray: &Image,
) -> Result<Option<Family>, Stop> {
    let mut changes: Vec<Change> = Vec::new();
    for (part, wanted, ours) in [
        (Part::Bark, wanted.bark, bark),
        (Part::Leaves, wanted.leaves, spray),
    ] {
        let Some(wanted) = wanted else { continue };
        let own = || (part == Part::Leaves).then(|| turning(family, wanted))?;
        let Some(ours) = seen(ours, part).or_else(own) else {
            continue;
        };
        let factor = [0, 1, 2].map(|c| (wanted[c] / ours[c].max(1e-4)).clamp(0.25, 4.0));
        if factor.iter().all(|f| f.ln().abs() < SAME) {
            continue;
        }
        for entry in rows::live().filter(|e| parts::of(e) == Some(part)) {
            let channel = CHANNELS.iter().position(|c| entry.path().ends_with(c));
            let bounds = entry.info().bounds;
            let name = entry.path().rsplit('/').next().unwrap_or_default();
            if UNSEEN.iter().any(|w| name.starts_with(w)) {
                continue;
            }
            // Where less than nothing is admitted the row is a tint on another.
            let (Some(channel), true) = (channel, bounds.low >= 0.0) else {
                continue;
            };
            let value = entry.get(family).number();
            changes.extend(value.map(|v| Change {
                path: entry.path().to_string(),
                kind: entry.get(family).kind(),
                value: Some((v * factor[channel]).min(bounds.high)),
            }));
        }
    }
    if changes.is_empty() {
        return Ok(None);
    }
    let made = rows::lay(family, &changes)?;
    Ok(Some(match wanted.leaves {
        Some(leaves) => kept_green(family, made, leaves),
        None => made,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::params;

    fn plain(colour: [u8; 3]) -> Image {
        let rgba = [colour[0], colour[1], colour[2], 255].repeat(100 * 100);
        Image {
            width: 100,
            height: 100,
            rgba,
        }
    }

    #[test]
    fn bark_takes_the_photographs_hue_and_leaves_without_a_photograph_stay() {
        let beech = params::by_identity("european-beech").unwrap();
        let photo = vec![("trunk".to_string(), plain([150, 90, 60]))];
        let (bark, spray) = (plain([100, 100, 100]), plain([60, 120, 40]));
        let wanted = Wanted::of(&photo, &bark, &spray);
        let made = matched(&beech, &wanted, &bark, &spray).unwrap().unwrap();
        let (was, is) = (&beech.material, &made.material);
        assert!(is.bark_red / is.bark_blue > 1.5 * was.bark_red / was.bark_blue);
        assert_eq!(is.leaf_front_green, was.leaf_front_green);
    }

    #[test]
    fn red_leaves_turn_green_where_green_is_wanted() {
        let mut maple = params::by_identity("european-beech").unwrap();
        let m = &mut maple.material;
        [m.leaf_front_red, m.leaf_front_green, m.leaf_front_blue] = [0.3, 0.04, 0.03];
        let wanted = Wanted {
            bark: None,
            leaves: colour("#48702f"),
        };
        let red = plain([170, 60, 50]);
        let made = matched(&maple, &wanted, &red, &red).unwrap().unwrap();
        let is = &made.material;
        assert!(is.leaf_front_green > 1.5 * is.leaf_front_red);
        // A red one that shall be red, or a green one the picture does not
        // show, keeps what it was given.
        let kept = Wanted {
            bark: None,
            leaves: colour("#902020"),
        };
        assert!(matched(&maple, &kept, &red, &red).unwrap().is_none());
        let beech = params::by_identity("european-beech").unwrap();
        assert!(matched(&beech, &wanted, &red, &red).unwrap().is_none());
    }

    /// A redwood's dark needles are pale below: the picture shows the dark side
    /// as green, and what no longer is green it does not show at all.
    #[test]
    fn no_side_of_a_green_leaf_is_drawn_past_green() {
        let mut dark = params::by_identity("european-beech").unwrap();
        let m = &mut dark.material;
        [m.leaf_front_red, m.leaf_front_green, m.leaf_front_blue] = [0.009, 0.046, 0.012];
        [m.leaf_back_red, m.leaf_back_green, m.leaf_back_blue] = [0.039, 0.081, 0.041];
        let bark = plain([100, 95, 90]);
        let green = |colour| counts(Part::Leaves, bytes(colour));
        let mut last = dark.clone();
        // The second is so grey that its hue alone, made brighter, is no green.
        for (asked, seen) in [("#445d34", [20, 50, 25]), ("#414937", [25, 60, 30])] {
            let (wanted, spray) = (colour(asked), plain(seen));
            let wanted = Wanted {
                bark: None,
                leaves: wanted,
            };
            last = dark.clone();
            for _ in 0..4 {
                last = matched(&last, &wanted, &bark, &spray).unwrap().unwrap();
                let shown = sides(&mut last).map(|side| side.map(|v| *v));
                assert!(shown.into_iter().all(green), "{asked}: {shown:?}");
            }
        }
        let is = &last.material;
        assert!(is.leaf_front_green > dark.material.leaf_front_green);
        // What a leaf turns as it dies is in no photograph of a green one.
        assert_eq!(is.leaf_dead_red, dark.material.leaf_dead_red);
    }

    #[test]
    fn a_tree_that_looks_as_wanted_is_left_alone() {
        let beech = params::by_identity("european-beech").unwrap();
        let (bark, spray) = (plain([100, 95, 90]), plain([60, 120, 40]));
        let wanted = Wanted {
            bark: colour("#645f5a"),
            leaves: None,
        };
        assert!(matched(&beech, &wanted, &bark, &spray).unwrap().is_none());
        assert_eq!(hex(colour("#645f5a").unwrap()), "#645f5a");
    }

    #[test]
    fn a_picture_without_the_part_is_no_reading() {
        assert!(seen(&plain([90, 120, 220]), Part::Bark).is_none());
        assert!(seen(&plain([120, 110, 100]), Part::Leaves).is_none());
        assert!(seen(&plain([60, 120, 40]), Part::Leaves).is_some());
    }
}
