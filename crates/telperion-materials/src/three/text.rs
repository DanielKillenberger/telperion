//! The shaders' text as it ships: short names, and what one shader shares with
//! another told once.
use std::collections::HashMap;

/// The short names given so far, by what each names, so that what two shaders
/// share is written alike in both.
#[derive(Default)]
pub(super) struct Names(HashMap<String, String>);

impl Names {
    /// A name of two or three letters, `thing`'s alone.
    pub(super) fn of(&mut self, thing: String) -> String {
        let letter = |k: usize| char::from(b'a' + (k % 26) as u8);
        let k = self.0.len();
        let name = match k.checked_sub(26 * 26) {
            None => [k / 26, k].map(letter).iter().collect(),
            Some(k) => [k / 676, k / 26, k].map(letter).iter().collect(),
        };
        self.0.entry(thing).or_insert(name).clone()
    }
}

/// `marked` told from `plain`: the statements the two share by the first and
/// one past the last of each run in `plain`, and between them its own text.
pub(super) fn marks(plain: &str, marked: &str) -> String {
    let (plain, marked) = (statements(plain), statements(marked));
    let mut parts: Vec<Result<(usize, usize), String>> = Vec::new();
    let mut at = 0;
    while at < marked.len() {
        let run = |from: usize| {
            let pairs = plain[from..].iter().zip(&marked[at..]);
            from + pairs.take_while(|(a, b)| a == b).count()
        };
        let long = |&(from, to): &(usize, usize)| -> usize {
            plain[from..to].iter().map(|s| s.len()).sum()
        };
        let longest = (0..plain.len()).map(|k| (k, run(k))).max_by_key(long);
        match (longest, parts.last_mut()) {
            // A shorter run costs as much to name as to write.
            (Some(shared), _) if long(&shared) > 16 => {
                at += shared.1 - shared.0;
                parts.push(Ok(shared));
                continue;
            }
            (_, Some(Err(own))) => *own += marked[at],
            _ => parts.push(Err(marked[at].into())),
        }
        at += 1;
    }
    let parts = parts.iter().map(|part| match part {
        Ok((from, to)) => format!("[{from},{to}]"),
        Err(own) => format!("`{own}`"),
    });
    let parts = parts.collect::<Vec<_>>().join(",\n");
    format!("export const MARKS: readonly (string | [number, number])[] = [{parts}];\n")
}

/// A shader's text cut behind each `;` and line, as `packages/three/marks.ts`
/// cuts it.
fn statements(text: &str) -> Vec<&str> {
    text.split_inclusive([';', '\n']).collect()
}

/// `thing` and how often it was met.
pub(super) fn numbered(met: &mut HashMap<String, usize>, thing: String) -> String {
    let times = met.entry(thing.clone()).or_default();
    *times += 1;
    format!("{thing} {times}")
}

/// Names each value naga holds on its way, `_e12` by its place, after what it
/// holds and the function it is in, for the reason `shorten` gives.
pub(super) fn steady(source: &str, names: &mut Names) -> String {
    let (mut text, mut function) = (String::new(), "");
    let (mut held, mut met) = (HashMap::new(), HashMap::new());
    for statement in statements(source) {
        let words = words(statement);
        if let [kind, " ", name, open, ..] = words[..] {
            let heads = !["return", "else"].contains(&kind) && open.starts_with('(');
            if heads && (text.is_empty() || text.ends_with('\n')) {
                function = name;
                held.clear();
                met.clear();
            }
        }
        let says = |k: usize| {
            words
                .get(k + 1)
                .is_some_and(|w| w.starts_with('=') && !w.starts_with("=="))
        };
        let own = (0..words.len()).find(|&k| words[k].starts_with("_e") && says(k));
        let mut line: Vec<&str> = words
            .iter()
            .map(|w| held.get(w).map_or(*w, String::as_str))
            .collect();
        let Some(k) = own else {
            text += &line.concat();
            continue;
        };
        let holds = format!("{function} {}", line[k + 1..].concat());
        let name = format!("_{}", names.of(numbered(&mut met, holds)));
        line[k] = &name;
        text += &line.concat();
        held.insert(words[k], name);
    }
    text
}

/// A text cut into its words and what stands between them.
fn words(text: &str) -> Vec<&str> {
    let letter = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
    text.as_bytes()
        .chunk_by(|a, b| letter(a) == letter(b))
        .map(|word| std::str::from_utf8(word).expect("naga writes ASCII"))
        .collect()
}

/// What stands before the stage, without the lines a material states itself
/// and without the indentation.
pub(super) fn functions(source: &str, stage: &str, dropped: &[&str]) -> String {
    let end = source.find(stage).unwrap_or(source.len());
    let lines = source[..end].lines().map(str::trim);
    let kept = lines.filter(|l| !l.is_empty() && !dropped.iter().any(|d| l.starts_with(d)));
    let source = kept.map(tight).collect::<Vec<_>>().join("\n");
    // A line ends only behind a block, where `light.webgpu.ts` cuts the functions apart.
    source.replace(";\n", ";").replace("{\n", "{")
}

/// The line without the brackets that change nothing, the spaces beside its
/// operators and the zeros before its decimal points: the file ships.
fn tight(line: &str) -> String {
    let line: Vec<char> = unbracketed(line).chars().collect();
    let word = |k: Option<usize>| {
        k.and_then(|k| line.get(k))
            .is_some_and(|c| c.is_alphanumeric() || *c == '_')
    };
    let kept = |k: usize| match line[k] {
        ' ' => word(k.checked_sub(1)) && word(Some(k + 1)),
        '0' if line.get(k + 1) == Some(&'.') => word(k.checked_sub(1)),
        _ => true,
    };
    (0..line.len())
        .filter(|&k| kept(k))
        .map(|k| line[k])
        .collect()
}

/// The line without the brackets round a whole value: one that is returned,
/// assigned, an argument, or bracketed already.
fn unbracketed(line: &str) -> String {
    let (mut open, mut dropped) = (Vec::new(), Vec::new());
    for (at, c) in line.char_indices() {
        match c {
            '(' => open.push(at),
            ')' => {
                let start = open.pop().expect("naga closes what it opened");
                let before = line[..start].trim_end();
                let begins = ["(", ",", " =", "return"]
                    .iter()
                    .any(|b| before.ends_with(b));
                if begins && line[at + 1..].starts_with([')', ',', ';']) {
                    dropped.extend([start, at]);
                }
            }
            _ => {}
        }
    }
    line.char_indices()
        .filter(|(at, _)| !dropped.contains(at))
        .map(|(_, c)| c)
        .collect()
}
