//! The growing every maker of one server shares: so many trees at once, no more
//! wood at once than the memory is meant for, and an equal share of both for
//! each maker that grows, so a forest tree never keeps a shrub waiting.
use std::sync::{Condvar, Mutex};

use crate::explore::each_on;

/// The nodes that may be growing at once, under two gigabytes of them.
const NODES: f64 = 2e6;

/// Trees that grow now, and their nodes together.
#[derive(Default, Clone, Copy)]
struct Held {
    trees: usize,
    nodes: f64,
}

#[derive(Default)]
struct Taken {
    all: Held,
    /// How many callers grow trees now.
    callers: usize,
}

pub struct Room {
    threads: usize,
    taken: Mutex<Taken>,
    left: Condvar,
}

/// One caller's part of the room, for as long as it grows trees.
struct Caller<'a> {
    room: &'a Room,
    own: Mutex<Held>,
}

/// A tree's place while it grows.
struct Seat<'a>(&'a Caller<'a>, f64);

impl Held {
    fn add(&mut self, nodes: f64) {
        *self = Self {
            trees: self.trees + 1,
            nodes: self.nodes + nodes,
        };
    }

    fn leave(&mut self, nodes: f64) {
        *self = Self {
            trees: self.trees - 1,
            nodes: self.nodes - nodes,
        };
    }

    /// Whether another tree of `nodes` is too much for a share of `threads`
    /// and `NODES` between `callers`; one tree alone always has its place.
    fn full(&self, nodes: f64, threads: usize, callers: usize) -> bool {
        let share = NODES / callers as f64;
        self.trees >= threads.div_ceil(callers) || (self.trees > 0 && self.nodes + nodes > share)
    }
}

impl Drop for Seat<'_> {
    fn drop(&mut self) {
        let mut taken = self.0.room.taken.lock().expect("no holder panics");
        taken.all.leave(self.1);
        self.0.own.lock().expect("no holder panics").leave(self.1);
        self.0.room.left.notify_all();
    }
}

impl Drop for Caller<'_> {
    fn drop(&mut self) {
        self.room.taken.lock().expect("no holder panics").callers -= 1;
        self.room.left.notify_all();
    }
}

impl Caller<'_> {
    /// Waits for a place in the room and in this caller's share of it.
    fn seat(&self, nodes: f64) -> Seat<'_> {
        let threads = self.room.threads;
        let full = |taken: &mut Taken| {
            let own = *self.own.lock().expect("no holder panics");
            taken.all.full(nodes, threads, 1) || own.full(nodes, threads, taken.callers)
        };
        let taken = self.room.taken.lock().expect("no holder panics");
        let wait = self.room.left.wait_while(taken, full);
        wait.expect("no holder panics").all.add(nodes);
        self.own.lock().expect("no holder panics").add(nodes);
        Seat(self, nodes)
    }
}

impl Room {
    pub fn new(threads: usize) -> Self {
        Self {
            threads: threads.max(1),
            taken: Mutex::default(),
            left: Condvar::new(),
        }
    }

    /// How many trees of `nodes` a caller may grow at once now.
    pub fn fits(&self, nodes: f64) -> usize {
        let callers = self.taken.lock().expect("no holder panics").callers.max(1);
        let share = NODES / callers as f64;
        ((share / nodes.max(1.0)) as usize).clamp(1, self.threads.div_ceil(callers))
    }

    /// `work`, which grows one tree of about `nodes`.
    pub fn one<R: Send>(&self, nodes: f64, work: impl Fn() -> R + Sync) -> R {
        let mut done = self.each(nodes, &[()], |()| work());
        done.pop().expect("one answer")
    }

    /// `work` over every item, each growing a tree of about `nodes`; the
    /// answers in the items' order.
    pub fn each<T: Sync, R: Send>(
        &self,
        nodes: f64,
        items: &[T],
        work: impl Fn(&T) -> R + Sync,
    ) -> Vec<R> {
        self.taken.lock().expect("no holder panics").callers += 1;
        let caller = Caller {
            room: self,
            own: Mutex::default(),
        };
        // Its share grows as others leave, so it waits with a thread for each.
        each_on(self.threads, items, |item| {
            let _seat = caller.seat(nodes);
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

    #[test]
    fn a_shrub_does_not_wait_for_a_forest_trees_whole_round() {
        let (room, order) = (Room::new(4), Mutex::new(Vec::new()));
        let grow = |(who, ms): &(&'static str, u64)| {
            std::thread::sleep(std::time::Duration::from_millis(*ms));
            order.lock().unwrap().push(*who);
        };
        std::thread::scope(|scope| {
            scope.spawn(|| room.each(NODES / 4.0, &[("forest", 40); 16], grow));
            std::thread::sleep(std::time::Duration::from_millis(10));
            room.each(1.0, &[("shrub", 1); 8], grow);
        });
        let order = order.into_inner().unwrap();
        let last = order.iter().rposition(|who| *who == "shrub").unwrap();
        assert!(
            last < 16,
            "the shrub was done after {last} trees: {order:?}"
        );
    }
}
