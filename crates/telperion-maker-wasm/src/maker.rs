//! One tree being made in a page, and one tree measured for it.
use serde_json::{json, Value};
use telperion_core::{params, params::saved, Family};
use telperion_maker::reply::Stop;
use telperion_maker::starts::{self, Start};
use telperion_maker::{aims, encoded, measure, seeded, sweep, Answer, Maker, Making, Shelf, SEEDS};
use wasm_bindgen::prelude::*;

use crate::crew::Crew;

fn said(stop: Stop) -> JsError {
    match stop {
        Stop::Usage(why) => JsError::new(&format!("bad-argument · {why}")),
        Stop::Refused(refusal) => JsError::new(&format!("{} · {}", refusal.code, refusal.message)),
    }
}

fn read(args: &str) -> Result<Value, JsError> {
    serde_json::from_str(args).map_err(|e| JsError::new(&e.to_string()))
}

/// What `family` measures, as JSON; nothing where it does not grow.
#[wasm_bindgen]
pub fn grown(family: &str, sparing: bool) -> Option<String> {
    let family = saved::read(family.as_bytes()).ok()?;
    let measures = measure::tree(&family, sparing).ok()?;
    serde_json::to_string(&measures).ok()
}

#[wasm_bindgen]
pub struct WebMaker {
    shelf: Shelf,
    crew: Crew,
    making: Option<Making>,
    /// What stood before the last step, for a step nobody saw.
    before: Option<Making>,
    picture: Vec<u8>,
}

#[wasm_bindgen]
impl WebMaker {
    /// A maker that starts from the presets and from `accepted`, trees kept
    /// as saved documents under their names, and grows and draws by `crew`.
    #[wasm_bindgen(constructor)]
    pub fn new(crew: Crew, accepted: &str) -> Result<WebMaker, JsError> {
        let accepted = read(accepted)?;
        let mut held = Vec::new();
        for (id, tree) in accepted.as_object().into_iter().flatten() {
            let family = saved::open(tree).map_err(|why| JsError::new(&format!("{id}: {why}")))?;
            held.push(Start::new(id, family));
        }
        let starts = starts::all(held);
        let families: Vec<_> = starts.iter().map(|s| s.family.clone()).collect();
        let rows = sweep::rows_of(&families);
        Ok(Self {
            shelf: Shelf { starts, rows },
            crew,
            making: None,
            before: None,
            picture: Vec::new(),
        })
    }

    /// The names of the starts, and the flower clusters of those that bear any.
    pub fn starts(&self) -> String {
        let each = self.shelf.starts.iter();
        json!(each
            .map(|s| json!({"id": s.id, "flowers": s.flowers()}))
            .collect::<Vec<_>>())
        .to_string()
    }

    /// Begins the tree `args` tell of and makes its first look.
    pub async fn start(&mut self, args: String) -> Result<String, JsError> {
        let args = read(&args)?;
        let sheet = json!({"common": args["species"], "scientific": args["scientific_name"],
            "age_asked": args["age"], "numbers": args["sizes"]});
        let maker = Maker {
            shelf: &self.shelf,
            hands: &self.crew,
        };
        let name = args["species"].as_str().unwrap_or("a tree");
        let begun = telperion_maker::Grower::now(&self.crew);
        let mut making = Making::new(name, sheet, Vec::new(), begun);
        let answer = maker.start(&mut making, &args).await.map_err(said)?;
        self.told(making, answer)
    }

    pub async fn improve(&mut self, args: String) -> Result<String, JsError> {
        let args = read(&args)?;
        let maker = Maker {
            shelf: &self.shelf,
            hands: &self.crew,
        };
        let mut making = self.making.clone().ok_or_else(none)?;
        let answer = maker.improve(&mut making, &args).await.map_err(said)?;
        self.told(making, answer)
    }

    pub fn causes(&mut self, args: &str) -> Result<String, JsError> {
        let args = read(args)?;
        let maker = Maker {
            shelf: &self.shelf,
            hands: &self.crew,
        };
        let making = self.making.as_mut().ok_or_else(none)?;
        let answer = maker.causes(making, &args).map_err(said)?;
        Ok(json!({"text": answer.text}).to_string())
    }

    pub async fn finish(&mut self, args: String) -> Result<String, JsError> {
        let args = read(&args)?;
        let maker = Maker {
            shelf: &self.shelf,
            hands: &self.crew,
        };
        let mut making = self.making.clone().ok_or_else(none)?;
        let finished = maker.finish(&mut making, &args, true, "to the Studio");
        let finished = finished.await.map_err(said)?;
        let record = &finished.record;
        let at = record["look"].as_u64().unwrap_or(1) as usize - 1;
        let tree = canvas(&making, &making.steps[at].family)?;
        self.stands(making);
        Ok(
            json!({"text": finished.answer, "tree": saved::stated(&tree),
            "belief": record["belief"], "look": record["look"], "measures": record["aims"],
            "stands": record["stands"], "gaps": record["gaps"], "left": record["left"]})
            .to_string(),
        )
    }

    /// The last look's picture, a JPEG, handed over once.
    pub fn picture(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.picture)
    }

    /// Takes the last step back.
    pub fn back(&mut self) {
        self.making = self.before.take();
    }

    /// A step counts only once it is whole: one that fails changes nothing.
    fn stands(&mut self, making: Making) {
        self.before = self.making.replace(making);
    }

    fn told(&mut self, making: Making, answer: Answer) -> Result<String, JsError> {
        let step = making.steps.last().ok_or_else(none)?;
        self.picture = answer.pictures.into_iter().next().unwrap_or_default();
        let tree = canvas(&making, &step.family)?;
        let first = starts::first(&making.set.from);
        let base = starts::named(&self.shelf.starts, first).map_err(said)?;
        let measures = aims::record(&making.aims, &step.metrics);
        let told = json!({"text": answer.text, "look": making.steps.len(),
            "tree": saved::stated(&tree), "from": saved::stated(&base.family), "started": first,
            "season": if making.set.flowers.is_some() { "flower" } else { "leaf" },
            "measures": measures});
        self.stands(making);
        Ok(told.to_string())
    }
}

/// `family` as it stands on the page's canvas: in summer leaf, or in flower
/// where flowers were asked for.
fn canvas(making: &Making, family: &Family) -> Result<Family, JsError> {
    let tree = starts::shown(&seeded(family, SEEDS[0]), making.set.flowers);
    reopened(encoded(tree))
}

fn reopened(recipe: Value) -> Result<Family, JsError> {
    params::parse(&recipe).map_err(|e| JsError::new(&e.to_string()))
}

fn none() -> JsError {
    JsError::new("no-tree · call start_tree first")
}
