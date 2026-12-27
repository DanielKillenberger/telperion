//! The Model Context Protocol over a pair of streams: one JSON-RPC message a
//! line. It carries the maker's tools and knows nothing of trees.
use std::io::{BufRead, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Mutex, PoisonError};

use serde_json::{json, Value};

use crate::reply::Stop;

/// What a tool answers: a text and, where it drew one, a JPEG.
pub struct Answer {
    pub text: String,
    pub picture: Option<Vec<u8>>,
}

/// A set of tools: their declarations, and the call of one by name.
pub trait Tools: Sync {
    fn list(&self) -> Value;
    fn call(&self, name: &str, arguments: &Value) -> Result<Answer, Stop>;
}

/// The protocol's version where a client names none.
const VERSION: &str = "2025-06-18";
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let at = |i: usize| u32::from(three.get(i).copied().unwrap_or(0));
        let bits = at(0) << 16 | at(1) << 8 | at(2);
        for k in 0..4 {
            match k <= three.len() {
                true => out.push(char::from(LETTERS[(bits >> (18 - 6 * k) & 63) as usize])),
                false => out.push('='),
            }
        }
    }
    out
}

/// Why a call stopped, in one line.
pub fn why(stop: Stop) -> String {
    match stop {
        Stop::Usage(why) => why,
        Stop::Refused(r) if r.admits.is_null() => format!("{}: {}", r.code, r.message),
        Stop::Refused(r) => format!("{}: {} (admits {})", r.code, r.message, r.admits),
    }
}

fn called(tools: &impl Tools, params: &Value) -> Value {
    let name = params["name"].as_str().unwrap_or_default();
    // A fault in one agent's call is told to it, and the others work on.
    let call = AssertUnwindSafe(|| tools.call(name, &params["arguments"]));
    let done = catch_unwind(call).unwrap_or_else(|_| {
        let why = "the server failed at this call; try another start or fewer moves";
        Err(Stop::Usage(why.into()))
    });
    match done {
        Ok(answer) => {
            let mut content = vec![json!({"type": "text", "text": answer.text})];
            if let Some(jpeg) = answer.picture {
                let data = base64(&jpeg);
                content.push(json!({"type": "image", "data": data, "mimeType": "image/jpeg"}));
            }
            json!({"content": content})
        }
        Err(stop) => {
            json!({"content": [{"type": "text", "text": why(stop)}], "isError": true})
        }
    }
}

fn answered(tools: &impl Tools, instructions: &str, message: &Value) -> Option<Value> {
    let id = message.get("id")?;
    let params = &message["params"];
    let result = match message["method"].as_str().unwrap_or_default() {
        "initialize" => json!({
            "protocolVersion": params["protocolVersion"].as_str().unwrap_or(VERSION),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "tree-maker", "version": env!("CARGO_PKG_VERSION")},
            "instructions": instructions,
        }),
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools.list()}),
        "tools/call" => called(tools, params),
        unknown => {
            let error = json!({"code": -32601, "message": format!("no method {unknown}")});
            return Some(json!({"jsonrpc": "2.0", "id": id, "error": error}));
        }
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

/// Answers the messages of `from` until the client closes it, side by side:
/// a client's agents do not wait for each other.
pub fn serve(
    tools: &impl Tools,
    instructions: &str,
    from: impl BufRead,
    out: impl Write + Send,
) -> std::io::Result<()> {
    let out = Mutex::new(out);
    std::thread::scope(|scope| {
        for line in from.lines() {
            let Ok(message) = serde_json::from_str::<Value>(&line?) else {
                continue;
            };
            let out = &out;
            scope.spawn(move || {
                let Some(reply) = answered(tools, instructions, &message) else {
                    return;
                };
                let mut out = out.lock().unwrap_or_else(PoisonError::into_inner);
                // A client that has left reads no answer; its end of lines
                // ends the loop.
                let _ = writeln!(out, "{reply}").and_then(|()| out.flush());
            });
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;
    impl Tools for Echo {
        fn list(&self) -> Value {
            json!([{"name": "echo"}])
        }
        fn call(&self, name: &str, arguments: &Value) -> Result<Answer, Stop> {
            match name {
                "echo" => Ok(Answer {
                    text: arguments["say"].as_str().unwrap_or_default().into(),
                    picture: Some(b"Ma".to_vec()),
                }),
                _ => Err(Stop::Usage(format!("no tool {name}"))),
            }
        }
    }

    #[test]
    fn a_call_answers_with_its_text_and_picture_and_a_refusal_is_told_as_one() {
        let ask = |name: &str| {
            let message = json!({"id": 1, "method": "tools/call",
                "params": {"name": name, "arguments": {"say": "oak"}}});
            answered(&Echo, "", &message).unwrap()["result"].clone()
        };
        let said = ask("echo");
        assert_eq!(said["content"][0]["text"], "oak");
        assert_eq!(said["content"][1]["data"], "TWE=");
        assert_eq!(ask("elm")["isError"], true);
        assert_eq!(ask("elm")["content"][0]["text"], "no tool elm");
    }

    #[test]
    fn a_notification_gets_no_reply() {
        let message = json!({"method": "notifications/initialized"});
        assert!(answered(&Echo, "", &message).is_none());
    }

    #[test]
    fn base64_pads_every_length() {
        let coded = ["M", "Ma", "Man", "Many"].map(|s| base64(s.as_bytes()));
        assert_eq!(coded, ["TQ==", "TWE=", "TWFu", "TWFueQ=="]);
    }
}
