//! `look`: a session's HEAD written where the Studio's dev server serves
//! looks, in the schema `packages/render/look.ts` opens: the preset the
//! session leans on most, the rows HEAD moves off it, and the family core
//! makes of the two, which the Studio checks its own overlay against.
use std::path::Path;

use serde_json::json;
use telperion_core::{params, presets::Preset};

use crate::args::Args;
use crate::history::overlay;
use crate::reply::{refuse, Done};
use crate::session::{self, Session};

/// Where the dev server serves looks from, and its address.
const LOOKS: &str = "apps/studio/looks";
const SERVER: &str = "http://localhost:5173";

pub fn look(root: &Path, args: &Args) -> Done {
    args.only(&[])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let n = s.head()?;
    let point = s.built(n)?;
    let leading =
        s.brief.base.iter().fold(
            &s.brief.base[0],
            |best, next| {
                if next.1 > best.1 {
                    next
                } else {
                    best
                }
            },
        );
    let preset = Preset::from_id(&leading.0)
        .ok_or_else(|| refuse("unknown-preset", format!("{} is not a preset", leading.0)))?
        .parameters();
    let overrides = overlay(&preset, &point);
    let kept =
        params::overlay(&preset, &overrides).map_err(|e| refuse("look-mismatch", e.to_string()))?;
    if params::metadata(&kept) != params::metadata(&point) {
        let why = "the rows HEAD moves off its preset do not lay back into HEAD";
        return Err(refuse("look-mismatch", why));
    }
    let seed = s.brief.seeds[0];
    let note = s.patch(n)?["note"].clone();
    let body = json!({
        "schema": "harness-look", "schema_version": 1,
        "species": s.brief.id, "preset": leading.0, "seed": seed,
        "source": {
            "run": s.dir.display().to_string(), "revision": null, "round": n,
            "label": note, "kept": null, "key": null,
        },
        "overrides": overrides,
        "preset_family": params::metadata(&preset),
        "family": params::metadata(&kept),
    });
    let path = root.join(LOOKS).join(format!("{}.json", s.name));
    session::write_json(&path, &body)?;
    let url = format!("{SERVER}/?look={}&seed={seed}", s.name);
    Ok(json!({"session": s.name, "iter": n, "path": path.display().to_string(), "url": url}))
}
