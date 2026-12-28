//! The protocol: one JSON object on stdout a command, and the exit code that
//! says how it ended. A refusal names what was refused and what would have
//! been admitted; a usage error carries the usage line.
use serde_json::{json, Value};

pub use telperion_maker::reply::{refuse, Refusal, Stop};

/// What a command answers: its reply's fields, or why it stopped.
pub type Done = Result<Value, Stop>;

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
