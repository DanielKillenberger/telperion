//! The graphics card, lent for one picture at a time: opening it takes a tenth
//! of a second, and kept open it holds the memory of the largest tree it drew.
//! One lock lets one server draw at a time, and keeps every server off the card
//! while somebody else holds it: `flock $XDG_RUNTIME_DIR/telperion-tree-maker.card
//! COMMAND`, or the file `TREE_MAKER_CARD_LOCK` names where programs share one.
use std::fs::File;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use super::host;
use crate::reply::{refuse, Refusal, Stop};
use crate::stage::Stage;

/// A wait for others worth telling of, in seconds.
const LONG: f64 = 1.0;

pub struct Card {
    lock: PathBuf,
    /// Seconds this server has waited for others on the card.
    waited: Mutex<f64>,
}

impl Card {
    pub fn new() -> Self {
        Self {
            lock: std::env::var_os("TREE_MAKER_CARD_LOCK")
                .map_or_else(|| host::beside("card"), PathBuf::from),
            waited: Mutex::new(0.0),
        }
    }

    /// Draws once no other agent's picture is being drawn. A card others use
    /// too may refuse a frame, and its device draws no more: a new one then
    /// tries once.
    pub fn draw<T>(&self, work: impl Fn(&mut Stage) -> Result<T, Refusal>) -> Result<T, Stop> {
        let mut waited = self.waited.lock().unwrap_or_else(PoisonError::into_inner);
        let io = |e: std::io::Error| refuse("io", format!("{}: {e}", self.lock.display()));
        let asked = Instant::now();
        let lock = File::create(&self.lock).map_err(io)?;
        lock.lock().map_err(io)?;
        let wait = asked.elapsed().as_secs_f64();
        if wait > LONG {
            *waited += wait;
            let all = *waited;
            eprintln!("tune: waited {wait:.0} s for the card, {all:.0} s in all");
        }
        let mut last = None;
        for _ in 0..2 {
            match work(&mut Stage::open()?) {
                Ok(done) => return Ok(done),
                Err(why) => {
                    eprintln!("tune: could not draw: {}", why.message);
                    last = Some(why);
                }
            }
        }
        Err(last.expect("two tries failed").into())
    }
}
