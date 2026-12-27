//! The maker's five tools as an agent sees them. What they say of themselves is
//! all an agent pays for before it begins, so it is short.
use std::sync::PoisonError;

use serde_json::{json, Value};

use super::aims::SEEN;
use super::mcp::{Answer, Tools};
use super::Maker;
use crate::reply::Stop;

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
        let tool = |name: &str, about: &str, properties: Value, required: &[&str]| {
            json!({"name": name, "description": about, "inputSchema":
                {"type": "object", "properties": properties, "required": required}})
        };
        let list = |about: &str| json!({"type": "array", "items": {"type": "string"}, "description": about});
        json!([
            tool(
                "begin",
                "Photographs, facts and the trees to start from.",
                json!({"species": species}),
                &["species"]
            ),
            tool(
                "start",
                "Starts from one known tree or a blend, fits every measure and returns look 1.",
                json!({"species": species, "seen": seen,
                    "flowers": number("Only for showy flowers: when they stand open, as a share of the year (May 0.38). The second tree of a sheet is then shown in flower"),
                    "flower_colour": {"type": "string", "description": "#rrggbb, from the photograph; with flowers"},
                    "fruit": {"type": "object", "required": ["at", "long_m", "wide_m", "colour"], "properties": {
                        "at": number("When it hangs ripe, a share of the year"), "long_m": number("Metres"),
                        "wide_m": number("Metres"), "colour": {"type": "string", "description": "#rrggbb"}},
                        "description": "Only for fruit that marks the plant from afar. The second tree is shown with it, or in flower where both are given"},
                    "flowers_like": {"type": "string", "description": "The start whose flower cluster is nearest; with flowers"},
                    "bark": {"type": "string", "description": "The start whose bark is nearest"},
                    "leaf_breadth": number("Width of one blade, leaflet or needle as a share of its length, off the leaf photograph: a needle 0.05, a willow's 0.12, a lime's 0.9"),
                    "leaves": {"type": "string", "description": "The start whose leaves, or leaflets, are nearest in shape"},
                    "leaflets": {"type": "object", "required": ["count", "axis_m", "long_m"], "properties": {
                        "count": number("Leaflets of one leaf; of a leaf divided twice, its side axes"),
                        "axis_m": number("Metres of stalk and axis together"),
                        "long_m": number("Metres of one leaflet; of a leaf divided twice, of one side axis with its small blades"),
                        "hand": {"type": "boolean", "description": "Whether all leave one point, as fingers"},
                        "twice": {"type": "boolean", "description": "Whether the leaf is divided twice, as an acacia's; leaf_breadth is then a side axis' with its small blades"}},
                        "description": "Only for compound leaves; read off the leaf photograph and the sheet"},
                    "from": {"type": "object",
                    "additionalProperties": {"type": "number"},
                    "description": "Names of starts with their weights; the sheet's own where left out"}}),
                &["species", "seen"]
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
                    "back_to": {"type": "integer", "description": "Step from this look, not the last"},
                    "moves": {"type": "array", "items": {"type": "object",
                        "required": ["parameter"], "properties": {
                            "parameter": {"type": "string"},
                            "by": number("Tenths of its scale, -10 to 10; a colour: tenths lighter"),
                            "colour": {"type": "string", "description": "#rrggbb a colour shall have, in place of by"}}}}}),
                &["species", "why", "moves"]
            ),
            tool(
                "finish",
                "Checks for severe faults, writes the recipe and the record.",
                json!({"species": species,
                    "look": {"type": "integer", "description": "The best look; the last where left out"},
                    "gaps": list("What no parameter reached: what the plant has, what was tried"),
                    "left": list("Faults that remain and were not worked on")}),
                &["species", "gaps", "left"]
            ),
        ])
    }

    fn call(&self, name: &str, args: &Value) -> Result<Answer, Stop> {
        if name == "begin" {
            return self.begin(args);
        }
        let making = self.making(args)?;
        let making = &mut making.lock().unwrap_or_else(PoisonError::into_inner);
        match name {
            "start" => self.start(making, args),
            "causes" => self.causes(making, args),
            "improve" => self.improve(making, args),
            "finish" => self.finish(making, args),
            unknown => Err(Stop::Usage(format!("there is no tool {unknown}"))),
        }
    }
}
