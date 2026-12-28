//! A tree grown in a process of its own, so one that outgrows the memory or
//! stops the generator is one lost try and never the end of another agent's
//! work.
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use serde_json::{json, Value};
use telperion_core::{params::saved, Family};

use crate::measure::{self, Flat};
use crate::reply::{refuse, Done};

/// This very build: on Linux also where another stands in its place by now.
fn this_build() -> Option<PathBuf> {
    match cfg!(target_os = "linux") {
        true => Some("/proc/self/exe".into()),
        false => std::env::current_exe().ok(),
    }
}

/// What `family` measures; a tree known to be heavy is read `sparing`.
pub fn grown(family: &Family, sparing: bool) -> Option<Flat> {
    // A test's process is not `tune`.
    if cfg!(test) {
        return measure::tree(family, sparing).ok();
    }
    let mut tune = Command::new(this_build()?);
    tune.args(["serve", "--tree"])
        .args(sparing.then_some("--sparing"));
    tune.stdin(Stdio::piped()).stdout(Stdio::piped());
    let told = |mut child: Child| {
        let family = saved::stated(family).to_string();
        let sent = child.stdin.take()?.write_all(family.as_bytes());
        let answer = child.wait_with_output().ok()?;
        sent.ok()?;
        let answer: Value = serde_json::from_slice(&answer.stdout).ok()?;
        serde_json::from_value(answer["measures"].clone()).ok()
    };
    told(tune.spawn().ok()?)
}

/// `tune serve --tree`: measures the tree on its input and ends.
pub fn alone(sparing: bool) -> Done {
    // Where memory runs out, this process goes and not the server.
    let _ = std::fs::write("/proc/self/oom_score_adj", "1000");
    let mut stated = Vec::new();
    let read = std::io::stdin().read_to_end(&mut stated);
    read.map_err(|e| refuse("io", e.to_string()))?;
    let family = saved::read(&stated).map_err(|e| refuse("bad-family", e.to_string()))?;
    let measures = measure::tree(&family, sparing).map_err(|why| refuse("build-refused", why))?;
    Ok(json!({"measures": measures}))
}
