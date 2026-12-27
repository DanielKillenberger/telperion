//! The renderers these tests draw with. One takes half a second to make, most
//! of it for its programs, and a test stands up to thirty forests: what one is
//! done with, cleared, serves the next.
use super::{ForestRenderer, Gpu, STILL_FORMAT};
use std::{
    cell::{OnceCell, RefCell},
    mem::ManuallyDrop,
    ops::{Deref, DerefMut},
};

thread_local! {
    static GPU: OnceCell<ManuallyDrop<Option<Gpu>>> = const { OnceCell::new() };
    /// Never dropped: a driver may be gone before a thread's locals are.
    static SPARE: RefCell<ManuallyDrop<Vec<ForestRenderer>>> =
        const { RefCell::new(ManuallyDrop::new(Vec::new())) };
}

/// The card, or none where none answers.
pub(super) fn gpu() -> Option<Gpu> {
    let ask = || ManuallyDrop::new(pollster::block_on(Gpu::request(None)).ok());
    GPU.with(|gpu| (**gpu.get_or_init(ask)).clone())
}

/// An empty forest, which goes back to the others when it is dropped.
pub(super) struct Lent(Option<ForestRenderer>);

impl Lent {
    pub(super) fn new(gpu: &Gpu) -> Self {
        let spare = SPARE.with_borrow_mut(|spare| spare.pop());
        let new = || ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        Self(Some(spare.unwrap_or_else(new)))
    }
}

impl Deref for Lent {
    type Target = ForestRenderer;
    fn deref(&self) -> &ForestRenderer {
        self.0.as_ref().unwrap()
    }
}

impl DerefMut for Lent {
    fn deref_mut(&mut self) -> &mut ForestRenderer {
        self.0.as_mut().unwrap()
    }
}

impl Drop for Lent {
    fn drop(&mut self) {
        // After a failure nobody asks for another.
        if std::thread::panicking() {
            return;
        }
        let mut forest = self.0.take().unwrap();
        forest.clear();
        forest.coarser = super::COARSER;
        SPARE.with_borrow_mut(|spare| spare.push(forest));
    }
}
