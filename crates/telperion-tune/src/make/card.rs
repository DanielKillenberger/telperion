//! The graphics card, lent for one look at a time: opening it takes a tenth of
//! a second, and kept open it holds the memory of the largest tree it drew.
//! One lock lets one server draw at a time, and keeps every server off the card
//! while somebody else holds it: `flock $XDG_RUNTIME_DIR/telperion-tree-maker.card
//! COMMAND`, or the file `TREE_MAKER_CARD_LOCK` names where programs share one.
use std::fs::File;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use super::host;
use crate::reply::{refuse, Refusal, Stop};
use crate::stage::Stage;

/// A wait for others worth telling of, in seconds.
const LONG: f64 = 1.0;

pub struct Card {
    lock: PathBuf,
    /// Held by the agent whose look is drawn.
    seat: Mutex<()>,
    /// How long other programs have kept this server waiting.
    kept: Mutex<Kept>,
}

/// The seconds waited so far, and since when a wait lasts.
#[derive(Default)]
struct Kept {
    done: f64,
    since: Option<Instant>,
}

impl Kept {
    fn now(&self) -> f64 {
        self.done + self.since.map_or(0.0, |at| at.elapsed().as_secs_f64())
    }
}

/// The card while one look is drawn; dropped, it is anybody's again.
pub struct Turn<'a> {
    stage: Option<Stage>,
    /// How long other programs kept the card before this turn, in seconds, also
    /// while another agent of this server stood before it.
    pub waited: f64,
    _lock: File,
    _seat: MutexGuard<'a, ()>,
}

impl Card {
    pub fn new() -> Self {
        Self {
            lock: std::env::var_os("TREE_MAKER_CARD_LOCK")
                .map_or_else(|| host::beside("card"), PathBuf::from),
            seat: Mutex::new(()),
            kept: Mutex::default(),
        }
    }

    /// The seconds other programs have kept this server waiting until now.
    pub fn waited(&self) -> f64 {
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .now()
    }

    /// The card, once no other agent and no other program draws.
    pub fn turn(&self) -> Result<Turn<'_>, Stop> {
        let kept = || self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let before = self.waited();
        let seat = self.seat.lock().unwrap_or_else(PoisonError::into_inner);
        let io = |e: std::io::Error| refuse("io", format!("{}: {e}", self.lock.display()));
        let lock = File::create(&self.lock).map_err(io)?;
        kept().since = Some(Instant::now());
        let held = lock.lock();
        let done = kept().now();
        *kept() = Kept { done, since: None };
        held.map_err(io)?;
        let waited = done - before;
        if waited > LONG {
            eprintln!("tune: waited {waited:.0} s for the card");
        }
        Ok(Turn {
            stage: None,
            waited,
            _lock: lock,
            _seat: seat,
        })
    }
}

impl Turn<'_> {
    /// Draws. A card others use too may refuse a frame, and its device draws
    /// no more: a new one then tries once.
    pub fn draw<T>(&mut self, work: impl Fn(&mut Stage) -> Result<T, Refusal>) -> Result<T, Stop> {
        let mut last = None;
        for _ in 0..2 {
            let mut stage = match self.stage.take() {
                Some(stage) => stage,
                None => Stage::open()?,
            };
            match work(&mut stage) {
                Ok(done) => {
                    self.stage = Some(stage);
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
}
