//! The same rule asked about real places, from their measured climates.
use super::{climate::Climate, nutrients, share::on_level, species::Species};

/// Cells of a line: name, latitude, sun, twelve warmths, twelve rains, the
/// species that ever came there (without it, all of them), and the share of
/// Germany's forests on poorer soil (without it, soil holds nothing back).
const CAME: usize = 27;
const RANK: usize = 28;

fn climate(cells: &[&str]) -> Climate {
    let number = |k: usize| cells[k].trim().parse::<f32>().ok();
    let month = |from: usize| std::array::from_fn(|m| number(from + m).expect("twelve months"));
    let latitude = number(1).expect("a latitude");
    let sine = latitude.to_radians().sin();
    Climate::measured(sine, month(3), month(15), number(2))
}

/// For each place: its year, its water, its tree cover, and for each species
/// how well the place suits it and its part of the crowns.
pub fn answer(species: &[Species], asked: &str) -> String {
    let each = |what: &str| -> Vec<String> {
        let names = species.iter().map(|s| format!("{} {what}", s.name));
        names.collect()
    };
    let mut out = format!(
        "place,coldest,warmest,day degrees,soil water,supply,cover,{},{}\n",
        each("suits").join(","),
        each("part").join(",")
    );
    for line in asked.lines().filter(|l| !l.is_empty()) {
        let cells: Vec<&str> = line.split(',').collect();
        let climate = climate(&cells);
        let mut here = species.to_vec();
        if let Some(came) = cells.get(CAME) {
            here.iter_mut()
                .for_each(|s| s.sown &= came.contains(&s.name));
        }
        let rank = cells.get(RANK).and_then(|c| c.trim().parse().ok());
        let feeds = rank.map_or(f32::INFINITY, nutrients::of_rank);
        let (site, shares) = on_level(&here, &climate, feeds);
        let year = [
            site.coldest,
            site.warmest,
            climate.day_degrees(5.0),
            site.water.upper,
            site.water.supply,
            shares.cover,
        ];
        let numbers = year
            .into_iter()
            .chain(species.iter().map(|s| s.suits(&site)))
            .chain(shares.part);
        let row: Vec<String> = numbers.map(|v| format!("{v:.3}")).collect();
        out += &format!("{},{}\n", cells[0], row.join(","));
    }
    out
}
