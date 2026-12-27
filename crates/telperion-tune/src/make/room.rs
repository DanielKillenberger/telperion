//! The growing every maker of one server shares: so many trees at once, and
//! no more wood at once than the memory is meant for.
use std::sync::{Condvar, Mutex};

use crate::explore::each_on;

/// The nodes that may be growing at once, under two gigabytes of them.
const NODES: f64 = 2e6;

pub struct Room {
    threads: usize,
    /// How many trees grow now, and their nodes together.
    held: Mutex<(usize, f64)>,
    left: Condvar,
}

/// A tree's place while it grows.
struct Seat<'a>(&'a Room, f64);

impl Drop for Seat<'_> {
    fn drop(&mut self) {
        let mut held = self.0.held.lock().expect("no holder panics");
        *held = (held.0 - 1, held.1 - self.1);
        self.0.left.notify_all();
    }
}

impl Room {
    pub fn new(threads: usize) -> Self {
        Self {
            threads: threads.max(1),
            held: Mutex::new((0, 0.0)),
            left: Condvar::new(),
        }
    }

    /// How many trees of `nodes` fit at once.
    pub fn fits(&self, nodes: f64) -> usize {
        ((NODES / nodes.max(1.0)) as usize).clamp(1, self.threads)
    }

    /// Waits for a place; a tree larger than all of it grows alone.
    fn seat(&self, nodes: f64) -> Seat<'_> {
        let full = |held: &mut (usize, f64)| {
            held.0 >= self.threads || (held.0 > 0 && held.1 + nodes > NODES)
        };
        let held = self.held.lock().expect("no holder panics");
        let mut held = self.left.wait_while(held, full).expect("no holder panics");
        *held = (held.0 + 1, held.1 + nodes);
        Seat(self, nodes)
    }

    /// `work` over every item, each growing a tree of about `nodes`; the
    /// answers in the items' order.
    pub fn each<T: Sync, R: Send>(
        &self,
        nodes: f64,
        items: &[T],
        work: impl Fn(&T) -> R + Sync,
    ) -> Vec<R> {
        each_on(self.fits(nodes), items, |item| {
            let _seat = self.seat(nodes);
            work(item)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn makers_together_grow_no_more_than_the_room_holds() {
        let (room, now, most) = (Room::new(8), AtomicUsize::new(0), AtomicUsize::new(0));
        let grow = |_: &usize| {
            most.fetch_max(now.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(1));
            now.fetch_sub(1, Ordering::SeqCst);
        };
        let items: Vec<usize> = (0..12).collect();
        std::thread::scope(|scope| {
            for _ in 0..3 {
                scope.spawn(|| room.each(NODES / 2.0, &items, grow));
            }
        });
        assert_eq!(most.load(Ordering::SeqCst), 2);
        // One larger than the room still grows.
        assert_eq!(room.each(NODES * 9.0, &[1], |n| n + 1), [2]);
    }
}
