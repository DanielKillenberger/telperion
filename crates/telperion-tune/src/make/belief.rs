//! What the maker believes of its tree at the end, so that whoever holds a
//! hundred of them knows which to look at: it is ready, wants a second look, or
//! was not reached. Asked for faults, an agent finds some in every tree; so it
//! is asked of each part whether somebody takes it for the plant's.
use serde_json::{json, Value};

use crate::reply::Stop;

/// The parts judged, and what each is judged by.
pub const PARTS: [(&str, &str); 5] = [
    ("habit", "height against width, how the trunk divides, how limbs leave it"),
    ("crown", "its outline and fullness, and that its edge is leaves and not bare whips, at both seeds"),
    ("leaves", "their kind, as needle, simple blade, lobed, feathered, hand or fan, not their finer form"),
    ("bark", "its kind of pattern, as plates, furrows, flakes, rings or smooth, and what the trunk wears, as dead leaves or thorns"),
    ("fruit", "fruit or cones: their size, colour and number on the second tree; right too where the plant shows none from there"),
];
/// What a part may be, the first being well.
pub const WORDS: [&str; 3] = ["right", "off", "unreached"];

/// What is said of a tree that bears nothing though it was asked to.
pub const BARREN: &str = "no parameter has a tree of this build bear flower, fruit or cone";

/// Holds what is said of a tree's fruit to whether it is `barren`.
pub fn fruit(args: &mut Value, barren: bool) {
    if let Some(gaps) = args["gaps"].as_array_mut() {
        gaps.retain(|gap| gap != BARREN);
    }
    if !barren {
        return;
    }
    args["stands"]["fruit"] = json!("unreached");
    match args["gaps"].as_array_mut() {
        Some(gaps) => gaps.insert(0, json!(BARREN)),
        None => args["gaps"] = json!([BARREN]),
    }
}

/// The parts of a tree that are not right.
#[derive(Debug, Default)]
pub struct Stands {
    off: Vec<&'static str>,
    unreached: Vec<&'static str>,
}

/// What `args.stands` says of every part. A part no parameter reached wants its
/// gap named.
pub fn read(args: &Value, gaps: &[String]) -> Result<Stands, Stop> {
    let mut out = Stands::default();
    for (part, _) in PARTS {
        match args["stands"][part].as_str() {
            Some("right") => {}
            Some("off") => out.off.push(part),
            Some("unreached") => out.unreached.push(part),
            _ => {
                let why = format!("stands.{part} is one of {WORDS:?}");
                return Err(Stop::Usage(why));
            }
        }
    }
    if !out.unreached.is_empty() && gaps.is_empty() {
        let why = format!(
            "{} unreached: name under gaps what is missing",
            out.unreached.join(", ")
        );
        return Err(Stop::Usage(why));
    }
    Ok(out)
}

/// The belief in one line; `stands` is none where nobody looked at the tree.
/// What a `barren` tree lacks is said before any other fault.
pub fn of(stands: Option<&Stands>, severe: &[String], gaps: &[String], barren: bool) -> String {
    let mut why: Vec<String> = match stands {
        Some(stands) => stands.off.iter().map(|p| format!("{p} is off")).collect(),
        None => vec!["nobody has seen it since it was fitted again".into()],
    };
    why.extend(severe.iter().cloned());
    if barren {
        why.splice(0..0, gaps.iter().cloned());
        return format!("not reached, because {}", why.join("; "));
    }
    let Some(stands) = stands else {
        return format!("second look, because {}", why.join("; "));
    };
    match (why.is_empty(), stands.unreached.is_empty()) {
        (true, true) => "ready".into(),
        (true, false) => format!("not reached, because {}", gaps.join("; ")),
        _ => format!("second look, because {}", why.join("; ")),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn told(bark: &str, crown: &str, severe: &[&str], gaps: &[&str]) -> Option<String> {
        let all = |texts: &[&str]| texts.iter().map(|t| t.to_string()).collect::<Vec<_>>();
        let args = json!({"stands": {"habit": "right", "leaves": "right", "fruit": "right",
                "bark": bark, "crown": crown}});
        let stands = read(&args, &all(gaps)).ok()?;
        Some(of(Some(&stands), &all(severe), &all(gaps), false))
    }

    #[test]
    fn a_tree_is_ready_only_where_every_part_is_right_and_no_number_is_far() {
        assert_eq!(told("right", "right", &[], &["no scent"]).unwrap(), "ready");
        let far = told("right", "right", &["height_m is 3"], &[]).unwrap();
        assert_eq!(far, "second look, because height_m is 3");
        let thorns = told("unreached", "right", &[], &["thorns"]).unwrap();
        assert_eq!(thorns, "not reached, because thorns");
        let both = told("unreached", "off", &[], &["thorns"]).unwrap();
        assert_eq!(both, "second look, because crown is off");
        assert_eq!(told("unreached", "right", &[], &[]), None);
        assert_eq!(told("fine", "right", &[], &[]), None);
        assert!(of(None, &[], &[], false).starts_with("second look"));
    }

    #[test]
    fn a_tree_that_bears_nothing_is_not_reached_whatever_its_maker_says() {
        let right = PARTS.map(|(part, _)| (part.to_string(), json!("right")));
        let stands: serde_json::Map<_, _> = right.into_iter().collect();
        for mut args in [
            json!({"stands": stands, "gaps": []}),
            json!({"stands": stands}),
        ] {
            fruit(&mut args, true);
            let gaps = super::super::work::texts(&args, "gaps");
            let stands = read(&args, &gaps).unwrap();
            let told = |stands, severe: &[String]| of(stands, severe, &gaps, true);
            let bare = format!("not reached, because {BARREN}");
            assert_eq!(told(Some(&stands), &[]), bare);
            assert!(told(Some(&stands), &["height_m is 3".into()]).starts_with(&bare));
            assert!(told(None, &[]).starts_with(&bare));
            // An engine that has it bear takes the gap back.
            fruit(&mut args, false);
            assert_eq!(args["gaps"], json!([]));
        }
    }
}
