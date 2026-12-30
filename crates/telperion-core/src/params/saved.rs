//! Opening a saved tree. `parse` reads the parameters somebody states, and a
//! row left out is Ordinary's. A saved tree is read otherwise: it was whole
//! when it was saved, so a row it lacks is younger than it and takes the value
//! that draws the tree as it was, a row that is gone and drew nothing is
//! dropped, and what is left unanswered is refused by name.
mod older;
use super::{metadata, parse};
use crate::{
    catalogue::{self, Kind},
    presets::Family,
};
use older::{DROPPED, DROPPED_GROUPS, YOUNGER};
use serde_json::{json, Map, Value};

/// The newest `schema_revision` this build reads. A document without one is
/// from before the numbering.
pub const REVISION: u64 = 1;

/// What brings a saved tree up to date, in order, each with the newest
/// `schema_revision` that still needs it. A later form of the parameters adds
/// its steps, a new name before `answer_younger`, which reads the tree as
/// parameters.
///
/// A row whose meaning widens gets a new name, and its step acts where the old
/// name stands, whatever the revision: it reads that value as it was meant then
/// and writes the new row. A tree that states the new name is taken as written.
const STEPS: &[(u64, fn(&mut Value))] = &[
    (1, drop_retired),
    (REVISION, name_plate_stretch),
    (REVISION, name_bark_shedding),
    // Before the dates below: they are judged by the whole tree.
    (REVISION, stand_in_a_wood),
    (REVISION, keep_the_rays),
    (1, answer_younger),
];

/// The old names two of those steps read, each with its new one.
const RENAMED: [(&str, &str); 2] = [
    ("/material/plateElongation", "/material/plateStretch"),
    ("/material/exfoliation", "/material/barkShedding"),
];

/// Every parameter gone so far that shaped its tree went before 0.6.0.
const OLDER: &str = "Trees saved with 0.6.0 or later open; for one from 0.5.0 or earlier see \
    https://github.com/DanielKillenberger/telperion/blob/master/docs/migration-0.6.0.md";

/// Where a saved document keeps its family: `family` in a Studio, `tune` or
/// MCP export and a Library submission, `family_json` in a Library entry.
const FAMILY_FIELDS: [&str; 2] = ["family", "family_json"];

/// What those documents state beside the family, apart from the `seed` and `age`
/// that repeat its own: `Payload` in `apps/studio/fit/tools.ts`, `submission` in
/// `library/schema.ts` and the `trees` row in `migrations/0001_init.sql`.
const DESCRIPTIVE_FIELDS: [&str; 23] = [
    "author",
    "common_name",
    "core_version",
    "created_at",
    "id",
    "licence",
    "metrics",
    "metrics_json",
    "ok",
    "params_revision",
    "provenance",
    "provenance_json",
    "schema_revision",
    "scientific_name",
    "slug",
    "status",
    "summary",
    "tags",
    "tags_json",
    "thumb_bytes",
    "thumb_key",
    "tier",
    "updated_at",
];

/// The rows a document states, and the field they stand in where they do not
/// stand bare.
pub fn rows(document: &Value) -> (&Value, Option<&'static str>) {
    let field = FAMILY_FIELDS
        .into_iter()
        .find(|field| document.get(field).is_some());
    (field.map_or(document, |field| &document[field]), field)
}

/// Judges what `document` states beside the family in its `field`: a seed or
/// an age is the family's own, and anything else is one of the descriptions
/// our documents carry.
pub fn beside(document: &Value, field: &str, family: &Family) -> Result<(), String> {
    for (key, stated) in document.as_object().into_iter().flatten() {
        let own = match key.as_str() {
            "seed" => f64::from(family.skeleton.seed),
            "age" => family.age,
            key if key == field || DESCRIPTIVE_FIELDS.contains(&key) => continue,
            _ => return Err(format!("unknown field \"{key}\" beside \"{field}\"")),
        };
        if stated.as_f64() != Some(own) {
            return Err(format!(
                "\"{key}\" is {stated} beside a \"{field}\" that states {own}"
            ));
        }
    }
    Ok(())
}

/// The first path `rows` states that the catalogue does not hold: `parse`
/// refuses an unknown parameter without saying which one it was.
fn unknown_path(rows: &Value) -> Option<String> {
    fn unknown(rows: &Value, known: &Value, at: &str) -> Option<String> {
        let known = known.as_object()?;
        rows.as_object()?.iter().find_map(|(key, value)| {
            let path = format!("{at}/{key}");
            match known.get(key) {
                Some(group) => unknown(value, group, &path),
                None => Some(path),
            }
        })
    }
    unknown(rows, &metadata(&Family::default()), "")
}

/// The most bytes a saved document may hold. Its parameters are 8 kB; its
/// sources and notes come along.
pub const LIMIT: usize = 1 << 20;
pub const TOO_LARGE: &str = "a saved tree exceeds 1 MiB";

/// `open` for a document as it was written.
pub fn read(document: &[u8]) -> Result<Family, String> {
    if document.len() > LIMIT {
        return Err(TOO_LARGE.into());
    }
    let document =
        serde_json::from_slice(document).map_err(|why| format!("a saved tree is JSON: {why}"))?;
    open(&document)
}

/// The tree a saved document holds, as today's parameters: `document` is a
/// family's rows, or an export or Library entry that carries them. It comes
/// back whole and judged, or the refusal says what could not be opened.
pub fn open(document: &Value) -> Result<Family, String> {
    let revision = match document.get("schema_revision") {
        Some(stated) => stated
            .as_u64()
            .ok_or_else(|| format!("schema_revision = {stated}"))?,
        None => 0,
    };
    if revision > REVISION {
        return Err(format!(
            "saved by a newer Telperion: its schema_revision is {revision}, and this one reads up to {REVISION}"
        ));
    }
    let (stated, field) = rows(document);
    let mut tree = stated.clone();
    let family = tree
        .as_object_mut()
        .ok_or("a saved tree is an object of its parameters")?;
    // A preset kept as JSON brings its names along (`TreePreset`).
    for name in ["id", "name", "note"] {
        if family.get(name).is_some_and(Value::is_string) {
            family.remove(name);
        }
    }
    for (newest, step) in STEPS {
        if revision <= *newest {
            step(&mut tree);
        }
    }
    if let Some(path) = unknown_path(&tree) {
        // Its step leaves an old name only where the new one stands beside it.
        if let Some((_, new)) = RENAMED.iter().find(|(old, _)| *old == path) {
            return Err(format!(
                "the saved tree states both {path} and {new}, its new name: keep one"
            ));
        }
        return Err(match catalogue::retired(&path) {
            Some(why) => format!(
                "{}. {OLDER}",
                why.strip_suffix(catalogue::OPENS).unwrap_or(why)
            ),
            None => format!("unknown parameter {path}"),
        });
    }
    let ordinary = Family::default();
    let missing = catalogue::entries().find(|e| {
        let kind = e.get(&ordinary).kind();
        !matches!(kind, Kind::OptionalReal | Kind::OptionalSize) && tree.pointer(e.path()).is_none()
    });
    if let Some(row) = missing {
        return Err(format!("the saved tree states no {}", row.path()));
    }
    let family = parse(&tree).map_err(|e| e.to_string())?;
    family.validate().map_err(|e| e.to_string())?;
    if family.age < 1.0 || family.age.fract() != 0.0 {
        return Err(format!(
            "age = {}: a tree grows whole years, one at least",
            family.age
        ));
    }
    if let Some(field) = field {
        beside(document, field, &family)?;
    }
    Ok(family)
}

/// `metadata` without the optional rows the family leaves out, as a browser's
/// `Family` is written.
pub fn stated(family: &Family) -> Value {
    fn bare(v: &mut Value) {
        if let Some(map) = v.as_object_mut() {
            map.retain(|_, value| !value.is_null());
            map.values_mut().for_each(bare);
        }
    }
    let mut rows = metadata(family);
    bare(&mut rows);
    rows
}

fn group<'a>(tree: &'a mut Value, path: &str) -> Option<&'a mut Map<String, Value>> {
    tree.pointer_mut(path)?.as_object_mut()
}

fn drop_retired(tree: &mut Value) {
    for (at, keys) in DROPPED {
        if let Some(group) = group(tree, at) {
            for key in *keys {
                group.remove(*key);
            }
        }
    }
    if let Some(skeleton) = group(tree, "/skeleton") {
        for name in DROPPED_GROUPS {
            if skeleton.get(name) == Some(&json!({})) {
                skeleton.remove(name);
            }
        }
    }
}

/// A tree once stated how high its trunk was bare and how hard that was
/// kept, and now how closely it grew among neighbours: it takes the wood that
/// draws it most alike. A value out of the old rows' range stays, and
/// `open` refuses it by name.
fn stand_in_a_wood(tree: &mut Value) {
    const BARE: &str = "/traits/form/crownClearFrac";
    const STRENGTH: &str = "/traits/form/crownClearStrength";
    let (Some(bare), strength) = (number(tree, BARE), tree.pointer(STRENGTH)) else {
        return;
    };
    // A tree from before the strength had none.
    let strength = strength.map_or(Some(0.0), Value::as_f64);
    let Some(strength) = strength.filter(|s| (0.0..=12.0).contains(s)) else {
        return;
    };
    if !(0.0..=0.8).contains(&bare) {
        return;
    }
    if let Some(form) = group(tree, "/traits/form") {
        form.remove("crownClearFrac");
        form.remove("crownClearStrength");
    }
    if tree.pointer("/traits/form/neighbourCloseness").is_none() {
        let closeness = older::closeness(bare, strength);
        answer(tree, "/traits/form/neighbourCloseness", closeness);
    }
}

/// The curl from which bark is shed as paper (`exfoliation.wgsl::peel_response`).
const PAPERY: f64 = 0.08;

/// `plateElongation` shaped only bark that peels, so there it carries over. Any
/// other bark drew plates of one shape, whatever the row said. A value the old
/// row never took carries over too, so the new row refuses it. A tree that
/// states both names is refused by the old one.
fn name_plate_stretch(tree: &mut Value) {
    let peels = ["/material/exfoliation", "/material/barkShedding"]
        .iter()
        .any(|path| number(tree, path).is_some_and(|share| share > 0.0));
    let Some(material) = group(tree, "/material") else {
        return;
    };
    if material.contains_key("plateStretch") {
        return;
    }
    if let Some(stated) = material.remove("plateElongation") {
        let taken = stated.as_f64().is_some_and(|v| (0.0..=16.0).contains(&v));
        let stretch = if peels || !taken { stated } else { json!(3.44) };
        material.insert("plateStretch".into(), stretch);
    }
}

/// `exfoliation` showed only the share of what it shed that `peelCurl` let
/// through, so that product carries over. Under the curl of paper it was a tint
/// of a few hundredths, where the new row sheds whole flakes: there nothing is
/// shed, and the plates' raised edges it hid show again. A value it never took carries over, so the new row refuses it.
fn name_bark_shedding(tree: &mut Value) {
    let curl = number(tree, "/material/peelCurl").unwrap_or(0.0);
    let Some(material) = group(tree, "/material") else {
        return;
    };
    if material.contains_key("barkShedding") {
        return;
    }
    if let Some(stated) = material.remove("exfoliation") {
        let share = stated.as_f64().filter(|v| (0.0..=1.0).contains(v));
        let shown = if curl < PAPERY { 0.0 } else { curl };
        let shed = share.map_or(stated, |v| json!(v * shown));
        material.insert("barkShedding".into(), shed);
    }
}

fn answer_younger(tree: &mut Value) {
    if tree.pointer("/bloom/pedicelWidth").is_none() {
        // A stalk was as thick as the stamens drawn before it had a width.
        let glows = tree.pointer("/supernatural/enabled") == Some(&json!(true));
        let width = glows
            .then(|| number(tree, "/supernatural/bloom/stamenWidth"))
            .flatten()
            .or_else(|| number(tree, "/bloom/stamenWidth"))
            .unwrap_or(0.0004);
        answer(tree, "/bloom/pedicelWidth", width);
    }
    let undated = tree.pointer("/bloom/displayPhase").is_none();
    if undated {
        answer(tree, "/bloom/displayPhase", 0.5);
    }
    for &(path, value) in YOUNGER {
        if tree.pointer(path).is_none() {
            answer(tree, path, value);
        }
    }
    // The dates are written over, so what the tree states is judged first; a
    // value that is wrong stays, and `open` refuses it by name.
    if undated && parse(tree).is_ok_and(|family| family.validate().is_ok()) {
        rest_in_summer(tree);
    }
}

/// `lobeDepth` cuts between the main veins too, where it once cut side lobes
/// alone. A tree that states neither `mainVeins` nor `lobeBluntness` is from
/// before: seven rays stood apart in it whatever `lobeDepth` said, so the more
/// its leaf was rays the deeper it opens, all the way where it had no side
/// lobes. A leaf half rays, half side lobes opens near what it was, no nearer.
/// Side lobes were round, rays pointed. A value that is missing or that its row
/// never took stays, and `open` refuses it by name.
fn keep_the_rays(tree: &mut Value) {
    let states = |row: &str| tree.pointer(&format!("/element/{row}")).is_some();
    if states("mainVeins") || states("lobeBluntness") {
        return;
    }
    let row = |name: &str| number(tree, &format!("/element/{name}"));
    let (Some(rays), Some(lobes), Some(depth)) =
        (row("palmate"), row("lobeCount"), row("lobeDepth"))
    else {
        return;
    };
    if !(0.0..=64.0).contains(&lobes) || lobes.fract() != 0.0 {
        return;
    }
    let [count, deeper, blunt] = leaf_before_main_veins([lobes, depth, rays]);
    if rays > 0.0 && (0.0..=1.0).contains(&depth) {
        answer(tree, "/element/lobeDepth", deeper);
        if let Some(leaf) = group(tree, "/element").filter(|_| count == 0.0) {
            leaf.insert("lobeCount".into(), json!(0));
        }
    }
    if blunt > 0.0 {
        answer(tree, "/element/lobeBluntness", blunt);
    }
}

/// `lobeCount`, `lobeDepth` and `lobeBluntness` of a leaf from before
/// `mainVeins`, of its `lobeCount`, `lobeDepth` and `palmate`. It had seven
/// main veins.
pub fn leaf_before_main_veins([lobes, depth, rays]: [f64; 3]) -> [f64; 3] {
    let lobed = lobes > 0.0 && depth > 0.0;
    if rays <= 0.0 {
        return [lobes, depth, if lobed { 1.0 } else { 0.0 }];
    }
    if !lobed {
        return [0.0, 1.0, 0.0];
    }
    let mostly = (2.0 * rays - 1.0).clamp(0.0, 1.0);
    let rays_alone = mostly * mostly * (3.0 - 2.0 * mostly);
    [lobes, depth + (1.0 - depth) * rays_alone, 0.0]
}

/// Before a tree had a display phase it stood in full summer leaf with its
/// flowers `seasonAdvance` past mid-bloom, whatever date they opened. Leaf and
/// flower now share one calendar, so the flowers open on the date that puts
/// them at that same point when the leaves are full.
fn rest_in_summer(tree: &mut Value) {
    let (Some(lasts), Some(_), Some(advance)) = (
        number(tree, "/bloom/lasts"),
        number(tree, "/bloom/opens"),
        number(tree, "/bloom/seasonAdvance"),
    ) else {
        return;
    };
    let opening = |shown: f64| (((0.5 - 0.5 * shown - advance) % 1.0) + 1.0) % 1.0;
    let glow = number(tree, "/supernatural/bloom/lasts");
    if glow.is_some() || number(tree, "/supernatural/bloom/opens").is_some() {
        let opens = opening(glow.unwrap_or(lasts));
        answer(tree, "/supernatural/bloom/opens", opens);
    }
    answer(tree, "/bloom/seasonAdvance", 0.0);
    answer(tree, "/bloom/opens", opening(lasts));
}

fn number(tree: &Value, path: &str) -> Option<f64> {
    tree.pointer(path)?.as_f64()
}

/// Writes a row into the group that holds it. A document without the group
/// is not a whole tree, and the rows it lacks are refused by name.
fn answer(tree: &mut Value, path: &str, value: f64) {
    let (at, key) = path.rsplit_once('/').expect("a catalogue path");
    if let Some(group) = group(tree, at) {
        group.insert(key.into(), json!(value));
    }
}

#[cfg(test)]
mod tests;
