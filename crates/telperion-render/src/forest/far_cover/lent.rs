//! The renderers these tests draw with. One takes half a second to make, most
//! of it for its programs, and a test stands up to thirty forests: what one is
//! done with, cleared, serves the next. They and the card go with the test's own
//! thread, before its process does: a driver still compiles behind a card that
//! is held, and a process that ends meanwhile dies in it (27 Dec 2026).
use super::{ForestRenderer, Gpu, SCREEN, STILL_FORMAT};
use std::{
    cell::{OnceCell, RefCell},
    ops::{Deref, DerefMut},
};

/// The card and the renderers of one test.
#[derive(Default)]
struct Kept {
    gpu: OnceCell<Option<Gpu>>,
    spare: RefCell<Vec<ForestRenderer>>,
}

impl Drop for Kept {
    /// On a thread of its own: in a debug build wgpu notes its locks in a local
    /// of the thread, which is gone before this one is.
    fn drop(&mut self) {
        let kept = (self.gpu.take(), self.spare.take());
        std::thread::scope(|scope| {
            scope.spawn(move || drop(kept));
        });
    }
}

thread_local! {
    static KEPT: Kept = Kept::default();
}

/// The card, or none where none answers.
pub(super) fn gpu() -> Option<Gpu> {
    let ask = || pollster::block_on(Gpu::request(None)).ok();
    KEPT.with(|kept| kept.gpu.get_or_init(ask).clone())
}

/// An empty forest, which goes back to the others when it is dropped.
pub(super) struct Lent {
    forest: Option<ForestRenderer>,
    /// How many times its policy's sizes are those it was given (`judge_on`).
    share: f64,
}

impl Lent {
    pub(super) fn new(gpu: &Gpu) -> Self {
        let spare = KEPT.with(|kept| kept.spare.borrow_mut().pop());
        let new = || ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        Self {
            forest: Some(spare.unwrap_or_else(new)),
            share: 1.0,
        }
    }

    /// Has the first tree come in as far as that: as one walks up to it, its
    /// crown fills up by as much as its detail is in (`streaming.rs`).
    pub(super) fn come_in(&mut self, blend: f32) {
        let tree = &mut self.trees[0];
        (tree.hero_blend, tree.detail_blend) = (blend, blend);
    }

    /// Judges how near a tree is by its share of the whole screen on a part of
    /// it, so many times as large: a picture's height is what it is judged by.
    pub(super) fn judge_on(&mut self, (part, larger): ([u32; 2], f64)) {
        let share = larger * f64::from(SCREEN[1]) / f64::from(part[1]);
        let by = share / std::mem::replace(&mut self.share, share);
        let policy = &mut self.policy;
        policy.hero_px *= by;
        policy.mid_px *= by;
        policy.horizon_px *= by;
    }
}

impl Deref for Lent {
    type Target = ForestRenderer;
    fn deref(&self) -> &ForestRenderer {
        self.forest.as_ref().unwrap()
    }
}

impl DerefMut for Lent {
    fn deref_mut(&mut self) -> &mut ForestRenderer {
        self.forest.as_mut().unwrap()
    }
}

impl Drop for Lent {
    fn drop(&mut self) {
        // After a failure nobody asks for another.
        if std::thread::panicking() {
            return;
        }
        let mut forest = self.forest.take().unwrap();
        forest.clear();
        forest.coarser = super::COARSER;
        // On its first frame a forest takes its trees in at once.
        forest.frame_index = 0;
        KEPT.with(|kept| kept.spare.borrow_mut().push(forest));
    }
}
