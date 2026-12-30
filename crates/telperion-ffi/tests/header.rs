//! `telperion.h` says what the library is: every struct, function and number
//! in it is compared with the Rust, both read as text, and the C program in
//! the documents is compiled and run. `repr(C)` lays two structs of the same
//! fields in the same order out alike.
use std::collections::BTreeMap;
use std::{fs, path::Path, path::PathBuf, process::Command};

const CRATE: &str = env!("CARGO_MANIFEST_DIR");

/// A field or an argument: its name, and its type as Rust writes it.
type Named = (String, String);

/// `text` with its comments taken out.
fn bare(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("/*") {
        out.push_str(&rest[..at]);
        let end = rest[at..].find("*/").expect("a comment ends");
        rest = &rest[at + end + 2..];
    }
    out.push_str(rest);
    let lines = out.lines().map(|line| line.split("//").next().unwrap());
    lines.collect::<Vec<_>>().join("\n")
}

fn between<'a>(text: &'a str, open: &str, close: &str) -> (&'a str, &'a str) {
    let start = text.find(open).expect(open) + open.len();
    let end = start + text[start..].find(close).expect(close);
    (&text[start..end], &text[end + close.len()..])
}

/// A C declaration, `const float* positions` or `float centre[3]`, as Rust.
fn from_c(declaration: &str, constants: &BTreeMap<String, u64>, argument: bool) -> Named {
    let spaced = declaration.replace('*', " * ").replace('[', " [");
    let mut words: Vec<&str> = spaced.split_whitespace().collect();
    let mut lengths = Vec::new();
    while words.last().unwrap().starts_with('[') {
        let length = words.pop().unwrap().trim_matches(['[', ']']);
        lengths.push(length.parse().unwrap_or_else(|_| constants[length]));
    }
    let name = words.pop().unwrap();
    let constant = words[0] == "const";
    let base = match words[usize::from(constant)] {
        "float" => "f32",
        "double" => "f64",
        "uint8_t" => "u8",
        "uint32_t" => "u32",
        "int32_t" => "i32",
        "uint64_t" => "u64",
        "char" => "c_char",
        "void" => "()",
        other => other,
    };
    // An array argument is a pointer to its elements, and says how many.
    let count = if argument { lengths.pop() } else { None };
    if count.is_some() {
        words.push("*");
    }
    let mut rust = base.to_owned();
    for length in &lengths {
        rust = format!("[{rust}; {length}]");
    }
    let stars = words.iter().filter(|w| **w == "*").count();
    for star in 0..stars {
        let kind = if constant && star == 0 {
            "const"
        } else {
            "mut"
        };
        rust = format!("*{kind} {rust}");
    }
    if let Some(count) = count {
        rust = format!("{rust} x {count}");
    }
    (name.to_owned(), rust)
}

/// A Rust declaration, `pub positions: *const f32`, with its constants worked out.
fn from_rust(declaration: &str, constants: &BTreeMap<String, u64>, argument: bool) -> Named {
    let (name, kind) = declaration.split_once(':').expect(declaration);
    let mut kind = kind.split_whitespace().collect::<Vec<_>>().join(" ");
    for (constant, value) in constants {
        kind = kind.replace(constant.as_str(), &value.to_string());
    }
    // `*mut [f32; 4]` is C's `float out[4]`, a pointer to the first of them.
    if let Some(array) = kind.strip_prefix("*mut [").filter(|_| argument) {
        let (element, count) = array.rsplit_once(';').expect("an array has a length");
        let count = count.trim().trim_end_matches(']');
        kind = format!("*mut {element} x {count}");
    }
    let name = name
        .trim()
        .trim_start_matches("pub ")
        .trim_start_matches("mut ");
    (name.to_owned(), kind)
}

#[derive(Default)]
struct Interface {
    numbers: BTreeMap<String, u64>,
    structs: BTreeMap<String, Vec<Named>>,
    functions: BTreeMap<String, (Vec<Named>, String)>,
}

fn number(text: &str) -> u64 {
    let digits = text.trim().trim_end_matches(['u', ',']);
    match digits.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).unwrap(),
        None => digits.parse().unwrap_or_else(|_| panic!("{text}")),
    }
}

fn header() -> Interface {
    let text = fs::read_to_string(Path::new(CRATE).join("include/telperion.h")).unwrap();
    let text = bare(&text);
    let mut out = Interface::default();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if let ["#define", name, value] = words[..] {
            out.numbers.insert(name.into(), number(value));
        }
    }
    let mut rest = text.as_str();
    while let Some(at) = rest.find("typedef enum ") {
        let (body, after) = between(&rest[at..], "{", "}");
        for item in body.split(',').filter(|i| !i.trim().is_empty()) {
            let (name, value) = item.split_once('=').unwrap();
            out.numbers.insert(name.trim().into(), number(value));
        }
        rest = after;
    }
    for keyword in ["struct ", "enum ", "union "] {
        let typedefs = text.matches(&format!("typedef {keyword}")).count();
        assert_eq!(
            text.matches(keyword).count(),
            typedefs,
            "a {keyword}without typedef"
        );
    }
    let mut rest = text.as_str();
    while let Some(at) = rest.find("typedef struct ") {
        rest = &rest[at + "typedef struct ".len()..];
        let name = rest.split_whitespace().next().unwrap();
        let after = rest[name.len()..].trim_start();
        if !after.starts_with('{') {
            // Only a handle has no fields here: `typedef struct X X;`.
            assert!(
                after.starts_with(&format!("{name};")),
                "typedef struct {name}"
            );
            continue;
        }
        let (body, after) = between(rest, "{", "}");
        let fields = body.split(';').map(str::trim).filter(|f| !f.is_empty());
        let fields = fields.map(|f| from_c(f, &out.numbers, false)).collect();
        assert!(after.trim_start().starts_with(name), "{name}");
        out.structs.insert(name.into(), fields);
        rest = after;
    }
    for statement in text.split(';') {
        let Some((before, arguments)) = statement.split_once('(') else {
            continue;
        };
        let start = before.rfind("\n\n").map_or(before, |at| &before[at..]);
        let head = start.lines().last().unwrap();
        let (name, result) = from_c(head, &out.numbers, false);
        let arguments = arguments.trim_end().trim_end_matches(')').trim();
        let arguments = arguments.split(',').filter(|a| a.trim() != "void");
        let arguments = arguments.map(|a| from_c(a, &out.numbers, true)).collect();
        out.functions.insert(name, (arguments, result));
    }
    out
}

fn rust() -> Interface {
    let mut out = Interface::default();
    let mut sources = Vec::new();
    for file in fs::read_dir(Path::new(CRATE).join("src")).unwrap() {
        let path = file.unwrap().path();
        // What stands in a folder is a file's own and nothing a C program sees.
        if path.is_file() && !path.file_name().unwrap().to_str().unwrap().contains("test") {
            sources.push(bare(&fs::read_to_string(path).unwrap()));
        }
    }
    let all = sources.join("\n");
    for line in all.lines() {
        let Some(line) = line.trim().strip_prefix("pub const TELPERION_") else {
            continue;
        };
        let (name, rest) = line.split_once(':').unwrap();
        let value = rest.split_once('=').unwrap().1.trim_end_matches(';').trim();
        let value = if value == "u32::MAX" {
            "0xFFFFFFFF"
        } else {
            value
        };
        out.numbers
            .insert(format!("TELPERION_{name}"), number(value));
    }
    let mut rest = all.as_str();
    while let Some(at) = rest.find("#[repr(C)]") {
        rest = &rest[at + 10..];
        let head = &rest[..rest.find('{').unwrap()];
        let name = head.split_whitespace().last().unwrap().to_owned();
        let (body, after) = between(rest, "{", "\n}");
        if head.contains("pub enum") {
            for item in body.split(',').filter(|i| !i.trim().is_empty()) {
                let (item, value) = item.split_once('=').unwrap();
                out.numbers.insert(status(item.trim()), number(value));
            }
        } else {
            let fields = split(body).into_iter();
            let fields = fields.map(|f| from_rust(&f, &out.numbers, false)).collect();
            out.structs.insert(name, fields);
        }
        rest = after;
    }
    let mut rest = all.as_str();
    while let Some(at) = rest.find("extern \"C\" fn telperion_") {
        let before = rest[..at].trim_end().trim_end_matches("unsafe").trim_end();
        let before = before.trim_end_matches("pub").trim_end();
        rest = &rest[at + "extern \"C\" fn ".len()..];
        let line = rest.lines().next().unwrap();
        assert!(before.ends_with("#[no_mangle]"), "not exported: {line}");
        let head = &rest[..rest.find('{').unwrap()];
        let (name, arguments) = head.split_once('(').unwrap();
        let (arguments, result) = arguments.rsplit_once(')').unwrap();
        let arguments = split(arguments).into_iter();
        let arguments = arguments
            .map(|a| from_rust(&a, &out.numbers, true))
            .collect();
        let result = result.trim().trim_start_matches("->").trim();
        let result = if result.is_empty() { "()" } else { result };
        out.functions
            .insert(name.into(), (arguments, result.into()));
    }
    out
}

/// `ErrNullPtr` as the header has it.
fn status(variant: &str) -> String {
    let mut out = "TELPERION".to_owned();
    for letter in variant.chars() {
        if letter.is_uppercase() {
            out.push('_');
        }
        out.push(letter.to_ascii_uppercase());
    }
    out
}

/// The declarations of a list, parted at the commas outside every bracket.
fn split(list: &str) -> Vec<String> {
    let (mut out, mut depth) = (vec![String::new()], 0);
    for letter in list.chars() {
        match letter {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            _ => {}
        }
        match letter == ',' && depth == 0 {
            true => out.push(String::new()),
            false => out.last_mut().unwrap().push(letter),
        }
    }
    out.retain(|item| !item.trim().is_empty());
    out
}

fn alike<T: PartialEq + std::fmt::Debug>(
    what: &str,
    header: &BTreeMap<String, T>,
    rust: &BTreeMap<String, T>,
) {
    let mut names: Vec<_> = header.keys().chain(rust.keys()).collect();
    names.sort();
    names.dedup();
    let differ: Vec<_> = names
        .into_iter()
        .filter(|name| header.get(*name) != rust.get(*name))
        .map(|n| {
            format!(
                "{n}\n  header {:?}\n  rust   {:?}",
                header.get(n),
                rust.get(n)
            )
        })
        .collect();
    assert!(differ.is_empty(), "{what} differ:\n{}", differ.join("\n"));
}

#[test]
fn the_header_is_the_library() {
    let (mut header, rust) = (header(), rust());
    // Rust writes some arrays as plain pointers. Their length only C states.
    for (name, (arguments, _)) in &mut header.functions {
        let Some((others, _)) = rust.functions.get(name) else {
            continue;
        };
        for (argument, other) in arguments.iter_mut().zip(others) {
            if !other.1.contains(" x ") {
                argument
                    .1
                    .truncate(argument.1.find(" x ").unwrap_or(argument.1.len()));
            }
        }
    }
    println!(
        "{} numbers, {} structs, {} functions",
        header.numbers.len(),
        header.structs.len(),
        header.functions.len()
    );
    assert!(header.structs.len() > 30 && header.functions.len() > 60);
    alike("numbers", &header.numbers, &rust.numbers);
    alike("structs", &header.structs, &rust.structs);
    alike("functions", &header.functions, &rust.functions);
}

/// The program a reader copies out of `docs/native-entry.md`.
#[test]
fn the_documents_program_grows_its_tree() {
    let page = Path::new(CRATE).join("../../docs/native-entry.md");
    let page = fs::read_to_string(page).unwrap();
    let (program, _) = between(&page, "```c\n", "```");
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let (source, tree) = (out.join("tree.c"), out.join("tree"));
    fs::write(&source, program).unwrap();
    // The library stands beside this test, or in `deps` below it.
    let test = std::env::current_exe().unwrap();
    let deps = test.parent().unwrap();
    let named = format!(
        "{}telperion_ffi{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    );
    let library = [deps, deps.parent().unwrap()]
        .into_iter()
        .map(|folder| folder.join(&named))
        .find(|path| path.exists())
        .expect("cargo builds the C library with its tests");
    let folder = library.parent().unwrap().display();
    let compiler = std::env::var("CC").unwrap_or_else(|_| "cc".into());
    let built = Command::new(&compiler)
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg(format!("-I{CRATE}/include"))
        .arg(&source)
        .arg(&library)
        .arg(format!("-Wl,-rpath,{folder}"))
        .arg("-o")
        .arg(&tree)
        .status()
        .unwrap_or_else(|e| panic!("{compiler} is needed to compile the program: {e}"));
    assert!(
        built.success(),
        "the program in docs/native-entry.md compiles"
    );
    let ran = Command::new(&tree).output().unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    println!("{said}");
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert!(said.starts_with("20 years, "), "{said}");
}
