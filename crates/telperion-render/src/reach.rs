//! A shader module cut to what its entry points reach. A composed source is
//! a shared prelude and one pass's stages, and most passes call little of the
//! prelude. Chrome parses a module whole, on the main thread of the GPU
//! process every tab is drawn through, so what no stage reaches is left out
//! before the browser sees it.
use std::collections::HashMap;

/// `source` without its comments and without the declarations nothing in it
/// can reach. An `override` stays, since a pipeline may set it by name.
pub(crate) fn reached(source: &str) -> String {
    let source = uncommented(source);
    let declarations = declarations(&source);
    let mut named: HashMap<&str, usize> = HashMap::new();
    let mut open = Vec::new();
    for (at, text) in declarations.iter().enumerate() {
        match name(text) {
            Some(name) => drop(named.insert(name, at)),
            None => open.push(at),
        }
    }
    let mut kept = vec![false; declarations.len()];
    for &at in &open {
        kept[at] = true;
    }
    while let Some(at) = open.pop() {
        for word in words(declarations[at]) {
            if let Some(&next) = named.get(word) {
                if !std::mem::replace(&mut kept[next], true) {
                    open.push(next);
                }
            }
        }
    }
    let kept = declarations.iter().zip(kept).filter(|(_, kept)| *kept);
    kept.map(|(text, _)| *text).collect()
}

/// The source with each comment as one space. WGSL has no string literal a
/// comment's mark could stand in.
fn uncommented(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(at) = rest.find('/') {
        let (before, from) = rest.split_at(at);
        out.push_str(before);
        rest = if from.starts_with("//") {
            &from[from.find('\n').unwrap_or(from.len())..]
        } else if from.starts_with("/*") {
            out.push(' ');
            &from[block_comment(from)..]
        } else {
            out.push('/');
            &from[1..]
        };
    }
    out.push_str(rest);
    out
}

/// How long the block comment `from` opens with is; they nest.
fn block_comment(from: &str) -> usize {
    let (mut at, mut depth) = (0, 0);
    while at < from.len() {
        if from[at..].starts_with("/*") {
            (at, depth) = (at + 2, depth + 1);
        } else if from[at..].starts_with("*/") {
            (at, depth) = (at + 2, depth - 1);
            if depth == 0 {
                break;
            }
        } else {
            at += from[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    at
}

/// The module's top-level declarations, in order, each with its attributes:
/// one ends at a `;` or a closing brace outside every bracket.
fn declarations(source: &str) -> Vec<&str> {
    let (mut found, mut start, mut depth) = (Vec::new(), 0, 0_i32);
    for (at, byte) in source.bytes().enumerate() {
        depth += match byte {
            b'{' | b'(' | b'[' => 1,
            b'}' | b')' | b']' => -1,
            _ => 0,
        };
        if depth == 0 && matches!(byte, b'}' | b';') {
            found.push(&source[start..=at]);
            start = at + 1;
        }
    }
    found.push(&source[start..]);
    found
}

/// The name another declaration reaches this one by, or none for what stays
/// whatever refers to it: an entry point, an `override`, a directive.
fn name(declaration: &str) -> Option<&str> {
    let mut depth = 0_i32;
    let mut words = tokens(declaration).filter(|token| {
        // Attribute arguments and a variable's address space name nothing.
        match *token {
            "(" | "<" => depth += 1,
            ")" | ">" => depth -= 1,
            _ => return depth == 0,
        }
        false
    });
    while let Some(word) = words.next() {
        match word {
            "vertex" | "fragment" | "compute" | "override" => return None,
            "fn" | "struct" | "alias" | "const" | "var" => return words.next(),
            _ => {}
        }
    }
    None
}

/// The identifiers and the brackets of a declaration, in order.
fn tokens(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let from = rest.find(|c| in_word(c) || "()<>".contains(c))?;
        let tail = &rest[from..];
        let length = match tail.find(|c| !in_word(c)) {
            Some(0) => 1,
            Some(end) => end,
            None => tail.len(),
        };
        let (token, after) = tail.split_at(length);
        rest = after;
        Some(token)
    })
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c| !in_word(c)).filter(|word| !word.is_empty())
}

fn in_word(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

#[cfg(test)]
mod tests;
