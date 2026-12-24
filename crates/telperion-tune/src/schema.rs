//! `tune schema`: the JSON Schemas of what a caller writes and reads: the
//! brief, a reply's refusal, a ledger entry and an iteration's metrics.
use serde_json::{json, Value};

use crate::brief::FIELDS;
use crate::stage::{COMPOSED, SINGLE};

const DRAFT: &str = "https://json-schema.org/draft/2020-12/schema";

fn brief() -> Value {
    let range = json!({"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2});
    let years = json!({"type": "integer", "minimum": 1});
    json!({
        "$schema": DRAFT, "title": "brief", "type": "object", "additionalProperties": false,
        "description": "What a session starts from, is measured at and against, and looked at beside.",
        "properties": {
            "id": {"type": "string", "pattern": "^(?!self$)[a-z][a-z0-9]*(-[a-z0-9]+)*$",
                "description": "The preset id `promote` writes; the session's name where unstated."},
            "names": {"type": "object", "required": ["common", "scientific"],
                "properties": {"common": {"type": "string"}, "scientific": {"type": "string"}},
                "description": "What a new preset id registers under."},
            "base": {"type": "object", "minProperties": 1,
                "additionalProperties": {"type": "number", "minimum": 0},
                "description": "Preset id to weight: the session starts at their weighted centroid. The baseline preset where unstated. Not beside `init --family`."},
            "seeds": {"type": "array", "minItems": 1, "items": {"type": "integer", "minimum": 0},
                "description": "The seeds every iteration is measured at; [1, 2, 3] where unstated."},
            "age": years.clone(),
            "ages": {"type": "array", "minItems": 1, "items": years,
                "description": "The ages the `ages` view draws."},
            "targets": {"type": "object", "additionalProperties": range,
                "description": "Metric name to its admitted [low, high], judged on the seeds' mean."},
            "references": {"type": "array", "items": {"type": "string"},
                "description": "PNG images beside the brief, shown first on every contact sheet."},
            "sourced": {"type": "object", "additionalProperties": {"type": "string", "minLength": 1},
                "description": "Row path to its citation: the /traits/wood rows a patch may move."},
            "seen": {"type": "object", "additionalProperties": {"type": "string", "minLength": 1},
                "description": "Target metric to the photograph or source its range was read from."},
            "faults": {"type": "array", "items": {"type": "string"},
                "description": "What is still wrong, in words, one sentence each."},
        },
    })
}

fn refusal() -> Value {
    json!({
        "$schema": DRAFT, "title": "refusal", "type": "object", "required": ["ok", "error"],
        "description": "A command's reply when it exits 1 (refused) or 2 (usage).",
        "properties": {
            "ok": {"const": false},
            "error": {"type": "object", "required": ["code", "path", "message", "admits"], "properties": {
                "code": {"type": "string"},
                "path": {"type": ["string", "null"], "description": "The row, field or file refused."},
                "message": {"type": "string"},
                "admits": {"description": "What would have been admitted in its place, or null."},
            }},
            "iter": {"type": "integer", "description": "The iteration a refused build was recorded as."},
        },
    })
}

fn ledger() -> Value {
    json!({
        "$schema": DRAFT, "title": "ledger entry", "type": "object", "required": ["event", "iter", "at"],
        "description": "One line of ledger.jsonl.",
        "properties": {
            "event": {"enum": ["iter", "measured", "checkout", "promote", "brief", "search"]},
            "iter": {"type": "integer"},
            "at": {"type": "integer", "description": "Seconds since the Unix epoch."},
            "parent": {"type": ["integer", "null"]},
            "set": {"type": "object", "description": "Row path to the value the patch set."},
            "note": {"type": ["string", "null"]},
            "sources": {"type": "object", "description": "Physiology row to the citation it moved under."},
            "status": {"enum": ["ok", "refused"]},
            "generator": {"type": "string"},
            "distance": {"type": "number"},
            "met": {"type": "boolean"},
            "refusal": {"type": "string"},
        },
    })
}

fn metrics() -> Value {
    let target = json!({"type": "object", "properties": {
        "range": {"type": "array"}, "value": {"type": ["number", "null"]},
        "status": {"enum": ["inside", "below", "above", "unmeasured"]},
        "distance": {"type": ["number", "null"],
            "description": "Zero inside; outside, the gap to the nearer end in widths of the range (of a point range, in the point's magnitude)."},
    }});
    json!({
        "$schema": DRAFT, "title": "metrics", "type": "object", "required": ["status", "generator", "age"],
        "description": "An iteration's metrics.json.",
        "properties": {
            "status": {"enum": ["ok", "refused"]},
            "generator": {"type": "string", "description": "The digest of the generator that measured it."},
            "age": {"type": "number"},
            "refusal": {"type": "string", "description": "The generator's words, where the build was refused."},
            "mean": {"type": "object", "additionalProperties": {"type": ["number", "null"]},
                "description": "Each metric's mean over the seeds; crown_profile.0 to .9 are the crown's width in ten height bands as shares of the tree's height."},
            "spread": {"type": "object", "description": "Each metric's lowest and highest seed."},
            "seeds": {"type": "object", "description": "Seed to the species metrics of that specimen, and `geometry`, a digest of its shape."},
            "targets": {"type": "object", "additionalProperties": target},
            "distance": {"type": "number", "description": "The largest target distance."},
            "met": {"type": "boolean", "description": "Whether every target is inside its range."},
        },
    })
}

pub fn schema() -> Value {
    let views: Vec<&str> = SINGLE.iter().chain(&COMPOSED).copied().collect();
    json!({
        "schemas": {"brief": brief(), "refusal": refusal(), "ledger": ledger(), "metrics": metrics()},
        "brief_fields": FIELDS, "views": views, "exit": {"0": "ok", "1": "refused", "2": "usage"},
    })
}
