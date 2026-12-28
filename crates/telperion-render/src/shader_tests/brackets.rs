//! Operators WGSL does not let stand side by side without brackets. Its
//! grammar gives `<<`, `&`, `|` and `^` plain operands only and never joins
//! `&&` to `||`; naga reads them by precedence and Chrome refuses the shader.

/// The operators of two characters or more, the longest first.
const LONG: [&str; 21] = [
    "<<=", ">>=", "<<", ">>", "<=", ">=", "==", "!=", "&&", "||", "->", "+=", "-=", "*=", "/=",
    "%=", "&=", "|=", "^=", "++", "--",
];

/// The tokens of `source` with their lines, comments and layout left out.
fn tokens(source: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    for (n, line) in source.lines().enumerate() {
        let mut rest = line.split("//").next().unwrap_or("").trim_start();
        while let Some(first) = rest.chars().next() {
            let word = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
            let end = if word(first) {
                rest.find(|c| !word(c)).unwrap_or(rest.len())
            } else {
                let long = LONG.iter().find(|op| rest.starts_with(**op));
                long.map_or(first.len_utf8(), |op| op.len())
            };
            out.push((n + 1, &rest[..end]));
            rest = rest[end..].trim_start();
        }
    }
    out
}

/// Whether the `<` at `at` opens a type's list, as in `array<vec2<f32>, 4>`,
/// and where that ends: one past its `>`, or past a `>>` that closes two.
fn list_end(tokens: &[(usize, &str)], at: usize) -> Option<usize> {
    const TAKE: [&str; 10] = [
        "array", "atomic", "bitcast", "mat", "ptr", "texture", "var", "vec", "binding", "sampler",
    ];
    let name = tokens[at.checked_sub(1)?].1;
    if !TAKE.iter().any(|t| name.starts_with(t)) {
        return None;
    }
    let mut open = 0;
    for (k, (_, token)) in tokens.iter().enumerate().skip(at) {
        match *token {
            "<" => open += 1,
            ">" => open -= 1,
            ">>" => open -= 2,
            ";" | "{" | "}" | "&&" | "||" => return None,
            _ => {}
        }
        if open <= 0 {
            return Some(k + 1);
        }
    }
    None
}

/// Whether `ops`, the operators between two brackets or commas, may stand
/// together.
fn stands(ops: &[&str]) -> bool {
    let has = |op: &str| ops.contains(&op);
    if has("&&") && has("||") {
        return false;
    }
    let bits = ["&", "|", "^"];
    if let Some(bit) = ops.iter().find(|op| bits.contains(op)) {
        return ops.iter().all(|op| op == bit);
    }
    // What a comparison or `&&` parts stands on its own.
    let parts = ["&&", "||", "<", ">", "<=", ">=", "==", "!="];
    let mut parted = ops.split(|op| parts.contains(op));
    parted.all(|part| part.len() < 2 || !part.iter().any(|op| ["<<", ">>"].contains(op)))
}

/// Refuses the first operators in `source` that need brackets between them.
pub(super) fn check(source: &str) -> Result<(), String> {
    const BINARY: [&str; 18] = [
        "+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>", "<", ">", "<=", ">=", "==", "!=", "&&",
        "||",
    ];
    let tokens = tokens(source);
    let mut open: Vec<Vec<&str>> = vec![Vec::new()];
    // Whether a value has just ended, so that `-`, `*` or `&` is no sign.
    let (mut value, mut k) = (false, 0);
    while let Some(&(line, token)) = tokens.get(k) {
        if let Some(end) = (token == "<").then(|| list_end(&tokens, k)).flatten() {
            (value, k) = (true, end);
            continue;
        }
        k += 1;
        let worded = token.starts_with(|c: char| c.is_alphanumeric() || c == '_');
        if BINARY.contains(&token) {
            if value {
                open.last_mut().expect("one is open").push(token);
            }
            value = false;
        } else if ["!", "~"].contains(&token) {
            value = false;
        } else if worded && !["return", "if", "while", "switch", "case"].contains(&token) {
            value = true;
        } else {
            let ends = !["(", "["].contains(&token);
            let ops = open.last().expect("one is open");
            if ends && !stands(ops) {
                let told = ops.join("` and `");
                return Err(format!("line {line}: `{told}` need brackets"));
            }
            match token {
                "(" | "[" => open.push(Vec::new()),
                ")" | "]" if open.len() > 1 => drop(open.pop()),
                _ => open.last_mut().expect("one is open").clear(),
            }
            value = [")", "]"].contains(&token);
        }
    }
    Ok(())
}

#[test]
fn operators_that_need_brackets_are_refused() {
    for sound in [
        "a | (b << 2u)",
        "(a & b) == c",
        "a | b | c",
        "a << 2u",
        "a + b * -c < d && !e",
        "a << 2u < b",
        "f(a << 1u, b & c) + d[e >> 1u]",
        "vec2<u32>(a & b, c) >> vec2<u32>(1u)",
        "bitcast<array<vec2<f32>, 2>>(a) & b",
        "(a && b) || c",
        "a & -b",
    ] {
        assert_eq!(check(&format!("let x = {sound};")), Ok(()), "{sound}");
    }
    for faulty in [
        "a | b << 2u",
        "a & b == c",
        "a | b & c",
        "a + 1u << 2u",
        "a << b << c",
        "a && b || c",
        "f(a, b ^ c + d)",
        "d[a >> 1u & 3u]",
    ] {
        assert!(check(&format!("let x = {faulty};")).is_err(), "{faulty}");
    }
}
