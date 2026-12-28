//! The maker's five tools as an agent sees them. What they say of themselves is
//! all an agent pays for before it begins, so it is short.
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{json, Value};

use super::aims::SEEN;
use super::belief::{PARTS, WORDS};
use super::mcp::{Answer, Tools};
use super::starts::FRUITLESS;
use super::{Maker, Making};
use crate::reply::Stop;

/// How each part of the finished tree is judged.
const STANDS: &str = "Each part of the best look, held against the photographs at the distance the picture is taken from, not by searching. `right`: somebody who knows the species takes it at a glance for another individual of it, small faults included. Else it would be another kind of plant, or broken, or lacks what the species is known by there: `off` where another look might mend it, `unreached` where no parameter did or the engine has no such part";

impl Tools for Maker<'_> {
    fn list(&self) -> Value {
        let species = json!({"type": "string", "description": "The species' slug"});
        let number = |about: &str| json!({"type": "number", "description": about});
        let seen: serde_json::Map<String, Value> = SEEN
            .iter()
            .map(|(name, _, about)| (name.to_string(), number(about)))
            .collect();
        let seen = json!({"type": "object", "additionalProperties": false, "properties": seen,
            "description": "What the photographs of whole trees show; only what you can read"});
        let parts: serde_json::Map<String, Value> = (PARTS.iter())
            .map(|(name, by)| (name.to_string(), json!({"enum": WORDS, "description": by})))
            .collect();
        let stands = json!({"type": "object", "properties": parts,
            "required": PARTS.map(|(name, _)| name), "description": STANDS});
        let tool = |name: &str, about: &str, properties: Value, required: &[&str]| {
            json!({"name": name, "description": about, "inputSchema":
                {"type": "object", "properties": properties, "required": required}})
        };
        let list = |about: &str| json!({"type": "array", "items": {"type": "string"}, "description": about});
        json!([
            tool(
                "begin",
                "Photographs, facts and the trees to start from; or the last look of a tree of this species that was left unfinished.",
                json!({"species": species, "anew": {"type": "boolean",
                    "description": "Start over though an unfinished tree is there"}}),
                &["species"]
            ),
            tool(
                "start",
                "Starts from one known tree or a blend, fits every measure and returns look 1.",
                json!({"species": species, "seen": seen,
                    "flowers": {"type": "object", "required": ["at", "colour"], "properties": {
                        "at": number("When they stand open, a share of the year (May 0.38)"),
                        "colour": {"type": "string", "description": "#rrggbb, from the photograph"},
                        "like": {"type": "string", "description": "The start whose flower cluster is nearest"}},
                        "description": "Only for showy flowers. The second tree of a sheet is then shown in flower"},
                    "fruit": {"type": "object", "additionalProperties": false,
                        "anyOf": [{"required": ["at", "long_m", "wide_m", "colour"], "not": {"required": ["none"]}},
                            {"required": ["none"], "maxProperties": 1}], "properties": {
                        "at": number("When it hangs ripe, a share of the year"), "long_m": number("Metres"),
                        "wide_m": number("Metres"), "colour": {"type": "string", "description": "#rrggbb"},
                        "together": number("How many hang in one bunch; a single cone 1. Left out, as at the start"),
                        "none": {"enum": FRUITLESS, "description": "In place of all others: `season`, it hangs at no time the photographs show; `unseen`, it is too small or too few to be seen on the whole tree"}},
                        "description": "Fruit or cones, asked of every tree. Give them even where you doubt that a parameter can: the reply tells. The second tree and its spray are shown with them; where flowers are given too, only the spray"},
                    "bark": {"type": "string", "description": "The start whose bark is nearest"},
                    "leaf_breadth": number("Width of one blade, leaflet or needle as a share of its length, off the leaf photograph: a needle 0.05, a willow's 0.12, a lime's 0.9"),
                    "leaves": {"type": "string", "description": "The start whose leaves, or leaflets, are nearest in shape"},
                    "leaflets": {"type": "object", "required": ["count", "axis_m", "long_m"], "properties": {
                        "count": number("Leaflets of one leaf"),
                        "axis_m": number("Metres of stalk and axis together"),
                        "long_m": number("Metres of one leaflet"),
                        "hand": {"type": "boolean", "description": "Whether all leave one point, as fingers"}},
                        "description": "Only for compound leaves; read off the leaf photograph and the sheet. A leaf divided twice comes only by `leaves` from a start that has such: then leave this out"},
                    "from": {"type": "object",
                    "additionalProperties": {"type": "number"},
                    "description": "Names of starts with their weights; the sheet's own where left out"}}),
                &["species", "seen", "fruit"]
            ),
            tool(
                "causes",
                "Parameters that act on each fault, with what moving them did.",
                json!({"species": species, "faults": list("One cause each, in plain words")}),
                &["species", "faults"]
            ),
            tool(
                "improve",
                "Moves parameters by degree, fits the measures again, returns the next look.",
                json!({"species": species, "why": {"type": "string"}, "seen": seen,
                    "back_to": {"type": "integer", "minimum": 1, "description": "Step from this look, not the last"},
                    "moves": {"type": "array", "items": {"type": "object",
                        "required": ["parameter"], "anyOf": [{"required": ["by"]}, {"required": ["colour"]}], "properties": {
                            "parameter": {"type": "string"},
                            "by": number("Tenths of its scale, -10 to 10; a colour: tenths lighter"),
                            "colour": {"type": "string", "description": "#rrggbb a colour shall have, in place of by"}}}}}),
                &["species", "why", "moves"]
            ),
            tool(
                "finish",
                "Checks for severe faults, writes the recipe and the record.",
                json!({"species": species, "stands": stands,
                    "look": {"type": "integer", "minimum": 1, "description": "The best look; the last where left out"},
                    "gaps": list("What no parameter reached: what the plant has, what was tried"),
                    "left": list("Faults that remain and were not worked on")}),
                &["species", "stands", "gaps", "left"]
            ),
        ])
    }

    fn gone(&self) {
        self.leave();
    }

    type Held = Arc<Mutex<Making>>;

    fn held(&self, args: &Value) -> Option<Self::Held> {
        self.held(args)
    }

    fn call(&self, name: &str, args: &Value, held: Option<Self::Held>) -> Result<Answer, Stop> {
        if name == "begin" {
            // It takes the tree up from where it is kept, once nobody holds it.
            drop(held);
            return self.begin(args);
        }
        if name == "finish" {
            return self.finishing(args, held);
        }
        let making = self.making(args, held)?;
        let making = &mut making.lock().unwrap_or_else(PoisonError::into_inner);
        match name {
            "start" => self.start(making, args),
            "causes" => self.causes(making, args),
            "improve" => self.improve(making, args),
            unknown => Err(Stop::Usage(format!("there is no tool {unknown}"))),
        }
    }
}
