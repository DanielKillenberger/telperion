//! The page's workers as the maker's hands.
use serde_json::{json, Value};
use telperion_core::{params::saved, Family};
use telperion_maker::measure::Flat;
use telperion_maker::reply::{refuse, Stop};
use telperion_maker::sheet::{Image, Tile};
use telperion_maker::starts::Start;
use telperion_maker::sweep::{Row, Sweep};
use telperion_maker::views::{self, Stand, TILE};
use telperion_maker::{Grower, Hands, Near, Scene};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// What `crew.ts` does for the maker.
    pub type Crew;
    #[wasm_bindgen(method)]
    fn now(this: &Crew) -> f64;
    #[wasm_bindgen(method)]
    fn fits(this: &Crew, nodes: f64) -> usize;
    /// The measures of each tree as JSON, or nothing where it does not grow.
    #[wasm_bindgen(method, catch)]
    async fn grown(
        this: &Crew,
        nodes: f64,
        trees: Vec<String>,
        sparing: bool,
        until: f64,
    ) -> Result<JsValue, JsValue>;
    /// What was read of the start `id`, as JSON.
    #[wasm_bindgen(method, catch)]
    async fn reading(this: &Crew, id: &str) -> Result<JsValue, JsValue>;
    /// Grows trees to be drawn: the size of the first two and whether the
    /// last bears, as JSON.
    #[wasm_bindgen(method, catch)]
    async fn stand(this: &Crew, trees: Vec<String>) -> Result<JsValue, JsValue>;
    /// Tree `at` clad as `family`, by `camera`, as RGBA.
    #[wasm_bindgen(method, catch)]
    async fn picture(
        this: &Crew,
        at: usize,
        family: String,
        whole: bool,
        bare: bool,
        camera: Vec<f64>,
    ) -> Result<JsValue, JsValue>;
}

/// What a worker threw, in its own words.
fn failed(code: &'static str) -> impl Fn(JsValue) -> Stop {
    move |thrown| {
        let error = thrown.dyn_ref::<js_sys::Error>();
        let told = error.map(|e| String::from(e.message()));
        refuse(
            code,
            told.or(thrown.as_string())
                .unwrap_or("a worker failed".into()),
        )
    }
}

fn stated(family: &Family) -> String {
    saved::stated(family).to_string()
}

fn parsed(answer: &JsValue) -> Option<Value> {
    serde_json::from_str(&answer.as_string()?).ok()
}

impl Grower for Crew {
    fn now(&self) -> f64 {
        Crew::now(self)
    }

    fn fits(&self, nodes: f64) -> usize {
        Crew::fits(self, nodes)
    }

    async fn grown(
        &self,
        nodes: f64,
        trees: &[Family],
        sparing: bool,
        until: Option<f64>,
    ) -> Vec<Option<Flat>> {
        let trees: Vec<String> = trees.iter().map(stated).collect();
        let count = trees.len();
        let until = until.unwrap_or(f64::INFINITY);
        let all = Crew::grown(self, nodes, trees, sparing, until).await;
        let all = all.map(|all| js_sys::Array::from(&all)).unwrap_or_default();
        let read = |n: usize| serde_json::from_value(parsed(&all.get(n as u32))?).ok();
        (0..count).map(read).collect()
    }
}

impl Hands for Crew {
    type Scene<'a> = Stood<'a>;

    async fn learn(&self, start: &Start, _: &[Row]) -> Result<(), Stop> {
        if start.sweep.get().is_some() {
            return Ok(());
        }
        let read = self.reading(&start.id).await;
        let read = read.map_err(failed("no-reading"))?;
        let read = parsed(&read).and_then(|v| Sweep::unwire(&v));
        let sweep = read.ok_or_else(|| {
            let why = format!("{} was never read; start from another tree", start.id);
            refuse("no-reading", why)
        })?;
        start.sweep.get_or_init(|| sweep);
        Ok(())
    }

    async fn stand(&self, trees: Vec<Family>, _: f64) -> Result<Stood<'_>, Stop> {
        let trees = trees.iter().map(stated).collect();
        let stood = Crew::stand(self, trees).await;
        let stood = stood.map_err(failed("render-failed"))?;
        let stood = parsed(&stood).unwrap_or(json!({}));
        Ok(Stood {
            crew: self,
            bears: stood["bears"] == true,
            tall: stood["tall"].as_f64().unwrap_or(1.0),
            wide: stood["wide"].as_f64().unwrap_or(1.0),
        })
    }
}

/// Trees that stand with the worker that draws.
pub struct Stood<'a> {
    crew: &'a Crew,
    bears: bool,
    /// The room the first two take together, in metres.
    tall: f64,
    wide: f64,
}

impl Stood<'_> {
    async fn picture(
        &self,
        at: usize,
        family: &Family,
        whole: bool,
        bare: bool,
        stand: Stand,
    ) -> Result<Image, Stop> {
        let camera = vec![
            stand.elevation,
            stand.fill,
            stand.target_height,
            stand.distance,
        ];
        let drawn = self.crew.picture(at, stated(family), whole, bare, camera);
        let drawn = drawn.await.map_err(failed("render-failed"))?;
        Ok(Image {
            width: TILE.0,
            height: TILE.1,
            rgba: js_sys::Uint8Array::new(&drawn).to_vec(),
        })
    }
}

impl Scene for Stood<'_> {
    fn bears(&self) -> bool {
        self.bears
    }

    async fn near(&mut self, at: usize, family: &Family, metrics: &Flat) -> Result<Near, Stop> {
        let spray = views::spray(metrics, views::SPRAY);
        let bark = views::bark(metrics);
        Ok(Near {
            spray: self.picture(at, family, false, false, spray).await?,
            bark: self.picture(at, family, false, true, bark).await?,
        })
    }

    async fn whole(&mut self, families: &[Family; 2]) -> Result<Vec<Tile>, Stop> {
        let stand = views::level(self.tall, self.wide);
        let mut out = Vec::new();
        for (at, family) in families.iter().enumerate() {
            let image = self.picture(at, family, true, false, stand).await?;
            out.push(("ours".to_string(), image));
        }
        Ok(out)
    }

    fn waited(&self) -> f64 {
        0.0
    }
}
