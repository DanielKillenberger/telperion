//! The table of what each species stands, and how well one does at a place.
//! The rule reads numbers only: no species is named outside `species.csv`.
use super::{
    climate::Climate,
    mote::smoothstep,
    water::{Soil, Water},
};
use std::collections::HashMap;

const TABLE: &str = include_str!("species.csv");

/// From where a species is absent to where it is at home.
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub absent: f32,
    pub home: f32,
}

impl Edge {
    fn at(self, x: f32) -> f32 {
        if self.home > self.absent {
            smoothstep(self.absent, self.home, x)
        } else {
            1.0 - smoothstep(self.home, self.absent, x)
        }
    }
}

#[derive(Clone, Debug)]
pub struct Species {
    pub name: String,
    pub preset: String,
    /// Wild trees are sown; planted forms are only listed.
    pub sown: bool,
    pub cold: Option<Edge>,
    pub mild: Option<Edge>,
    pub hot: Option<Edge>,
    pub warmth: Option<Edge>,
    pub warmth_base: f32,
    pub dry: Option<Edge>,
    /// Rain of a year, mm, where only that is known: too little and too much.
    pub least_rain: Option<Edge>,
    pub most_rain: Option<Edge>,
    /// 1 grows only in the open, 5 under a closed roof.
    pub shade: f32,
    /// 1 stands wet ground for days, 5 for more than a year.
    pub wet_soil: Option<f32>,
    /// Poor ground, on the scale of EIVE 1.0. Rich ground holds nothing back.
    pub nutrients: Edge,
    /// Metres of ground its roots need.
    pub root: f32,
    pub life: f32,
    pub height: f32,
}

/// The parts of a place's year every species is asked about.
pub struct Site {
    pub coldest: f32,
    pub warmest: f32,
    rain: f32,
    season: f32,
    climate: Climate,
    pub water: Water,
    pub soil: Soil,
}

// How far a species thins out towards an edge where only the edge is known:
// from the outermost hundredth of its range to the outermost twentieth, the
// median of 460 trees and shrubs of North America (USGS PP 1650-G). Inside the
// middle nine tenths it is at home, as BIOCLIM reckons it.
const COLD_WIDTH: f32 = 1.4;
const MILD_WIDTH: f32 = 1.5;
const HOT_WIDTH: f32 = 0.8;
const WARMTH_WIDTH: f32 = 220.0;
const DRY_WIDTH: f32 = 0.05;
const LEAST_RAIN_WIDTH: f32 = 52.0;
const MOST_RAIN_WIDTH: f32 = 96.0;
/// The warmth of the growing season where the last trees stand, C, and its
/// spread over the Earth's mountains (Körner 2012): one spread warmer, no tree
/// is short of warmth any more.
const TREE_LINE: [f32; 2] = [6.4, 0.7];

impl Site {
    pub fn new(climate: &Climate, water: Water, soil: Soil) -> Self {
        let (season, days) = climate.season();
        Self {
            coldest: climate.coldest(),
            warmest: climate.warmest(),
            rain: climate.rainfall(),
            season: if days < 94.0 { 0.0 } else { season },
            climate: climate.clone(),
            water,
            soil,
        }
    }

    /// 0 above every tree line, 1 well below it.
    fn below_tree_line(&self) -> f32 {
        let [last, spread] = TREE_LINE;
        smoothstep(last, last + spread, self.season)
    }
}

impl Species {
    /// 0 where it cannot live to 1 where nothing holds it back. The scarcest
    /// thing decides (Liebig); a tolerance nobody has measured holds nothing back.
    pub fn suits(&self, site: &Site) -> f32 {
        let at = |edge: Option<Edge>, x: f32| edge.map_or(1.0, |e| e.at(x));
        let degrees = |_| site.climate.day_degrees(self.warmth_base);
        let warmth = self.warmth.map(degrees).unwrap_or_default();
        [
            site.below_tree_line(),
            at(self.cold, site.coldest),
            at(self.mild, site.coldest),
            at(self.hot, site.warmest),
            at(self.warmth, warmth),
            at(self.dry, site.water.upper),
            at(self.least_rain, site.rain),
            at(self.most_rain, site.rain),
            self.stands_wet(site.water.soaked),
            smoothstep(0.0, self.root, site.soil.depth * Soil::METRES),
            self.nutrients.at(site.soil.nutrients),
        ]
        .into_iter()
        .fold(1.0, f32::min)
    }

    /// Score 1 is lost once the ground stands full all season, score 5 never.
    fn stands_wet(&self, soaked: f32) -> f32 {
        let score = self.wet_soil.unwrap_or(5.0);
        1.0 - soaked * (1.0 - (score - 1.0) / 4.0).clamp(0.0, 1.0)
    }
}

/// The table, species by species in its own order.
pub fn all() -> Vec<Species> {
    let mut names: Vec<&str> = Vec::new();
    let mut rows: HashMap<(&str, &str), &str> = HashMap::new();
    for line in TABLE.lines().skip(1) {
        let mut cells = line.splitn(5, ',');
        let mut next = || cells.next().expect("five cells a row");
        let (name, trait_, value) = (next(), next(), next());
        if !names.contains(&name) {
            names.push(name);
        }
        if !value.is_empty() {
            rows.insert((name, trait_), value);
        }
    }
    let number = |name: &str, key: &str| {
        let value = rows.get(&(name, key))?;
        Some(value.parse::<f32>().expect("a number"))
    };
    let middle = |key: &str| {
        let mut all: Vec<f32> = names.iter().filter_map(|n| number(n, key)).collect();
        all.sort_by(f32::total_cmp);
        all[all.len() / 2]
    };
    let edge = |name: &str, key: &str, width: f32| {
        let absent = number(name, &format!("{key}_edge"))?;
        let home = number(name, &format!("{key}_core")).unwrap_or(absent + width);
        Some(Edge { absent, home })
    };
    let species = |name: &&str| Species {
        name: (*name).to_owned(),
        preset: rows[&(*name, "preset")].to_owned(),
        sown: rows[&(*name, "sown")] == "yes",
        cold: edge(name, "cold", COLD_WIDTH),
        mild: edge(name, "mild", -MILD_WIDTH),
        hot: edge(name, "hot", -HOT_WIDTH),
        warmth: edge(name, "warmth", WARMTH_WIDTH),
        warmth_base: number(name, "warmth_base").unwrap_or(5.0),
        dry: edge(name, "dry", DRY_WIDTH),
        least_rain: edge(name, "least_rain", LEAST_RAIN_WIDTH),
        most_rain: edge(name, "most_rain", -MOST_RAIN_WIDTH),
        shade: number(name, "shade").unwrap_or(1.0),
        wet_soil: number(name, "wet_soil"),
        nutrients: edge(name, "nutrients", 0.0).unwrap_or(Edge {
            absent: middle("nutrients_edge"),
            home: middle("nutrients_core"),
        }),
        root: number(name, "root").unwrap_or_else(|| middle("root")),
        life: number(name, "life").unwrap_or_else(|| middle("life")),
        height: number(name, "height").unwrap_or_else(|| middle("height")),
    };
    names.iter().map(species).collect()
}
