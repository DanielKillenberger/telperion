//! What the maker believes of its tree at the end, so that whoever holds a
//! hundred of them knows which to look at: it is ready, wants a second look, or
//! was not reached. Asked for faults, an agent finds some in every tree; so it
//! is asked of each part whether somebody takes it for the plant's.
use serde_json::Value;

use crate::reply::Stop;

/// The parts judged, and what each is judged by.
pub const PARTS: [(&str, &str); 4] = [
    ("habit", "height against width, how the trunk divides, how limbs leave it"),
    ("crown", "its outline and fullness, and that its edge is leaves and not bare whips, at both seeds"),
    ("leaves", "their kind, as needle, simple blade, lobed, feathered, hand or fan, not their finer form"),
    ("bark", "its kind of pattern, as plates, furrows, flakes, rings or smooth, and what the trunk wears, as dead leaves or thorns"),
];
/// What a part may be, the first being well.
pub const WORDS: [&str; 3] = ["right", "off", "unreached"];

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
pub fn of(stands: Option<&Stands>, severe: &[String], gaps: &[String]) -> String {
    let Some(stands) = stands else {
        return "second look, because nobody has seen it since it was fitted again".into();
    };
    let mut why: Vec<String> = stands.off.iter().map(|p| format!("{p} is off")).collect();
    why.extend(severe.iter().cloned());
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
        let args =
            json!({"stands": {"habit": "right", "leaves": "right", "bark": bark, "crown": crown}});
        let stands = read(&args, &all(gaps)).ok()?;
        Some(of(Some(&stands), &all(severe), &all(gaps)))
    }

    #[test]
    fn a_tree_is_ready_only_where_every_part_is_right_and_no_number_is_far() {
        assert_eq!(told("right", "right", &[], &["no fruit"]).unwrap(), "ready");
        let far = told("right", "right", &["height_m is 3"], &[]).unwrap();
        assert_eq!(far, "second look, because height_m is 3");
        let thorns = told("unreached", "right", &[], &["thorns"]).unwrap();
        assert_eq!(thorns, "not reached, because thorns");
        let both = told("unreached", "off", &[], &["thorns"]).unwrap();
        assert_eq!(both, "second look, because crown is off");
        assert_eq!(told("unreached", "right", &[], &[]), None);
        assert_eq!(told("fine", "right", &[], &[]), None);
        assert!(of(None, &[], &[]).starts_with("second look"));
    }
}
