//! What every test of `tune` shares: a root of its own to keep sessions
//! under, and the binary run as a caller runs it, its one reply read back.
#![allow(dead_code)]
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// A directory of the test's own, standing in for the repository root.
pub struct Root(pub PathBuf);

/// A command's exit code and the one JSON object it printed.
pub struct Reply {
    pub code: i32,
    pub json: Value,
}

impl Reply {
    /// The reply of a command that was expected to finish.
    pub fn ok(self) -> Value {
        assert_eq!(self.code, 0, "expected exit 0: {}", self.json);
        assert_eq!(self.json["ok"], true);
        self.json
    }

    /// The error of a command that was expected to be refused under `code`.
    pub fn refused(self, code: &str) -> Value {
        assert_eq!(self.code, 1, "expected exit 1: {}", self.json);
        assert_eq!(self.json["ok"], false);
        assert_eq!(self.json["error"]["code"], code, "{}", self.json);
        self.json["error"].clone()
    }

    /// Whether the command was refused for want of a hardware adapter.
    pub fn no_adapter(&self) -> bool {
        self.code == 1 && self.json["error"]["code"] == "no-adapter"
    }
}

impl Root {
    /// An empty root named for its test.
    pub fn new(test: &str) -> Self {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
        if dir.exists() {
            std::fs::remove_dir_all(&dir).expect("the last run's root is removed");
        }
        std::fs::create_dir_all(&dir).expect("a root is made");
        Self(dir)
    }

    pub fn path(&self, below: &str) -> PathBuf {
        self.0.join(below)
    }

    pub fn text(&self, below: &str) -> String {
        let path = self.path(below);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    pub fn json(&self, below: &str) -> Value {
        serde_json::from_str(&self.text(below)).expect("a JSON file")
    }

    pub fn write(&self, below: &str, text: &str) {
        let path = self.path(below);
        std::fs::create_dir_all(path.parent().expect("a file has a parent")).expect("its folder");
        std::fs::write(path, text).expect("the file is written");
    }

    /// Writes `brief` beside the sessions and says where.
    pub fn brief(&self, brief: &Value) -> String {
        self.write("brief.json", &brief.to_string());
        self.path("brief.json").display().to_string()
    }

    /// Runs `tune --root <this root> <args>` under `env`.
    pub fn tune_under(&self, env: &[(&str, &str)], args: &[&str]) -> Reply {
        let run = Command::new(env!("CARGO_BIN_EXE_tune"))
            .arg("--root")
            .arg(&self.0)
            .args(args)
            .envs(env.iter().copied())
            .output()
            .expect("tune runs");
        let stdout = String::from_utf8(run.stdout).expect("stdout is text");
        assert_eq!(stdout.lines().count(), 1, "one line on stdout: {stdout}");
        let json: Value = serde_json::from_str(&stdout).expect("stdout is one JSON value");
        assert!(json.is_object(), "stdout is one JSON object: {stdout}");
        Reply {
            code: run.status.code().expect("tune exits"),
            json,
        }
    }

    pub fn tune(&self, args: &[&str]) -> Reply {
        self.tune_under(&[], args)
    }

    /// Starts `session` from `brief`, measured and not drawn.
    pub fn init(&self, session: &str, brief: &Value) -> Value {
        let brief = self.brief(brief);
        self.tune(&["init", session, "--brief", &brief, "--metrics-only"])
            .ok()
    }
}

/// The width and height of the PNG at `path`.
pub fn size(path: &str) -> (u32, u32) {
    let file = std::fs::File::open(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .unwrap_or_else(|e| panic!("{path} is not a PNG: {e}"));
    let info = reader.info();
    (info.width, info.height)
}

fn brief(v: &Value) -> String {
    match v {
        Value::Object(m) => format!("<object ({} keys)>", m.len()),
        Value::Array(a) => format!("<array ({} items)>", a.len()),
        _ => v.to_string(),
    }
}

fn diff_json(left: &Value, right: &Value, path: &str, out: &mut Vec<String>) {
    if out.len() >= 10 || left == right {
        return;
    }
    match (left, right) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, av) in a {
                let next = format!("{path}/{k}");
                match b.get(k) {
                    Some(bv) => diff_json(av, bv, &next, out),
                    None => out.push(format!("{next}: left={}, right=<missing>", brief(av))),
                }
                if out.len() >= 10 {
                    return;
                }
            }
            for (k, bv) in b {
                if !a.contains_key(k) {
                    out.push(format!("{path}/{k}: left=<missing>, right={}", brief(bv)));
                    if out.len() >= 10 {
                        return;
                    }
                }
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            for i in 0..a.len().max(b.len()) {
                let next = format!("{path}/{i}");
                match (a.get(i), b.get(i)) {
                    (Some(av), Some(bv)) => diff_json(av, bv, &next, out),
                    (Some(av), None) => {
                        out.push(format!("{next}: left={}, right=<missing>", brief(av)))
                    }
                    (None, Some(bv)) => {
                        out.push(format!("{next}: left=<missing>, right={}", brief(bv)))
                    }
                    (None, None) => {}
                }
                if out.len() >= 10 {
                    return;
                }
            }
        }
        _ => {
            let at = if path.is_empty() { "/" } else { path };
            out.push(format!(
                "{at}: left={}, right={}",
                brief(left),
                brief(right)
            ));
        }
    }
}

/// Asserts two JSON family objects are equal, naming only the first differing paths on failure.
pub fn assert_json_eq(left: &Value, right: &Value) {
    if left == right {
        return;
    }
    let mut diffs = Vec::new();
    diff_json(left, right, "", &mut diffs);
    panic!("family JSON diverged:\n  {}", diffs.join("\n  "));
}
