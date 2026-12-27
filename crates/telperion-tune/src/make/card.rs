//! The graphics card, lent for as long as it is drawn on. The computer's other
//! users need it too: a server that has not drawn for a while gives it back,
//! and only one server holds it at a time. Whoever wants every server off the
//! card holds the same lock: `flock $XDG_RUNTIME_DIR/telperion-tree-maker.card
//! COMMAND`.
use std::fs::File;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::host;
use crate::reply::{refuse, Refusal, Stop};
use crate::stage::Stage;

/// How long the card stays with a server that does not draw.
const REST: Duration = Duration::from_secs(20);

struct Held {
    stage: Stage,
    drawn: Instant,
    /// Free again once this closes.
    _lock: File,
}

pub struct Card {
    lock: PathBuf,
    held: Mutex<Option<Held>>,
}

impl Card {
    pub fn new() -> Self {
        Self {
            lock: host::beside("card"),
            held: Mutex::new(None),
        }
    }

    fn open(&self) -> Result<Held, Stop> {
        let io = |e: std::io::Error| refuse("io", format!("{}: {e}", self.lock.display()));
        let lock = File::create(&self.lock).map_err(io)?;
        lock.lock().map_err(io)?;
        let begun = Instant::now();
        let stage = Stage::open()?;
        eprintln!(
            "tune: the card, after {:.1} s",
            begun.elapsed().as_secs_f64()
        );
        Ok(Held {
            stage,
            drawn: Instant::now(),
            _lock: lock,
        })
    }

    /// Draws once no other agent's picture is being drawn. A card others use
    /// too may refuse a frame, and its device draws no more: a new one then
    /// tries once.
    pub fn draw<T>(&self, work: impl Fn(&mut Stage) -> Result<T, Refusal>) -> Result<T, Stop> {
        let mut card = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let mut last = None;
        for _ in 0..2 {
            let mut held = match card.take() {
                Some(held) => held,
                None => self.open()?,
            };
            match work(&mut held.stage) {
                Ok(done) => {
                    held.drawn = Instant::now();
                    *card = Some(held);
                    return Ok(done);
                }
                Err(why) => {
                    eprintln!("tune: could not draw: {}", why.message);
                    last = Some(why);
                }
            }
        }
        Err(last.expect("two tries failed").into())
    }

    /// Gives the card back where nothing was drawn for a while.
    pub fn rest(&self) {
        // A lock somebody holds is a card in use.
        if let Ok(mut card) = self.held.try_lock() {
            if card.as_ref().is_some_and(|h| h.drawn.elapsed() > REST) {
                *card = None;
            }
        }
    }
}
