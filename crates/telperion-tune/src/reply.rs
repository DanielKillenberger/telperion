//! The protocol: one JSON object on stdout a command, and the exit code that
//! says how it ended. A refusal names what was refused and what would have
//! been admitted; a usage error carries the usage line.
use serde_json::{json, Value};

/// Why a command stopped without doing what was asked.
#[derive(Debug)]
pub enum Stop {
    /// Exit 1: the input was understood and refused.
    Refused(Refusal),
    /// Exit 2: the command line was not understood.
    Usage(String),
}

/// What a command answers: its reply's fields, or why it stopped.
pub type Done = Result<Value, Stop>;

/// One refusal, as `{"code","path","message","admits"}`.
#[derive(Debug)]
pub struct Refusal {
    pub code: &'static str,
    /// The row or file refused, where one was.
    pub path: Option<String>,
    pub message: String,
    /// What would have been admitted in its place, where that can be said.
    pub admits: Value,
    /// The iteration a refused build was recorded as.
    pub iter: Option<u64>,
}

impl Refusal {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            path: None,
            message: message.into(),
            admits: Value::Null,
            iter: None,
        }
    }
    pub fn at(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
    pub fn admits(mut self, admits: impl Into<Value>) -> Self {
        self.admits = admits.into();
        self
    }
    pub fn recorded(mut self, iter: u64) -> Self {
        self.iter = Some(iter);
        self
    }
}

impl From<Refusal> for Stop {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

/// A refusal with no path: `refuse("no-session", "...")`.
pub fn refuse(code: &'static str, message: impl Into<String>) -> Stop {
    Refusal::new(code, message).into()
}

/// The object a command prints and the code it exits with.
pub fn answer(done: Done) -> (Value, i32) {
    match done {
        Ok(mut fields) => {
            fields["ok"] = json!(true);
            (fields, 0)
        }
        Err(Stop::Refused(r)) => {
            let mut reply = json!({"ok": false, "error": {
                "code": r.code, "path": r.path, "message": r.message, "admits": r.admits,
            }});
            if let Some(iter) = r.iter {
                reply["iter"] = json!(iter);
            }
            (reply, 1)
        }
        Err(Stop::Usage(message)) => (
            json!({"ok": false, "error": {
                "code": "usage", "path": null, "message": message, "admits": crate::USAGE,
            }}),
            2,
        ),
    }
}
