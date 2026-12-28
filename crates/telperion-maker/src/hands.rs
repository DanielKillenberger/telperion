//! What is done for a maker where it runs: trees grown side by side, and drawn.
//! A computer answers at once and a page when its workers have; the maker waits
//! for both alike.
use telperion_core::Family;

use crate::measure::Flat;
use crate::reply::Stop;
use crate::sheet::{Image, Tile};
use crate::starts::Start;
use crate::sweep::Row;

#[allow(async_fn_in_trait)]
pub trait Grower {
    /// The seconds since some moment before the maker began.
    fn now(&self) -> f64;
    /// How many trees of `nodes` grow at once now.
    fn fits(&self, nodes: f64) -> usize;
    /// What each of `trees`, of about `nodes`, measures, `sparing` its finest
    /// twigs; none where it does not grow or was not begun `until` then.
    async fn grown(
        &self,
        nodes: f64,
        trees: &[Family],
        sparing: bool,
        until: Option<f64>,
    ) -> Vec<Option<Flat>>;
    /// The same of one tree.
    async fn one(&self, nodes: f64, tree: &Family, sparing: bool) -> Option<Flat> {
        let trees = std::slice::from_ref(tree);
        self.grown(nodes, trees, sparing, None).await.pop()?
    }
}

#[allow(async_fn_in_trait)]
pub trait Hands: Grower {
    type Scene<'a>: Scene
    where
        Self: 'a;
    /// Has `start` know what each of `rows` does to it.
    async fn learn(&self, start: &Start, rows: &[Row]) -> Result<(), Stop>;
    /// Grows `trees` of about `nodes` to be drawn.
    async fn stand(&self, trees: Vec<Family>, nodes: f64) -> Result<Self::Scene<'_>, Stop>;
}

/// Trees that stand to be drawn.
#[allow(async_fn_in_trait)]
pub trait Scene {
    /// Of each of them, whether it bears a flower, a fruit or a cone.
    fn bears(&self) -> Vec<bool>;
    /// The bark and a spray of tree `at`, clad as `family` is.
    async fn near(&mut self, at: usize, family: &Family, metrics: &Flat) -> Result<Near, Stop>;
    /// The first two whole, before one camera.
    async fn whole(&mut self, families: &[Family; 2]) -> Result<Vec<Tile>, Stop>;
    /// The seconds others have kept it from drawing.
    fn waited(&self) -> f64;
}

/// A tree from as near as its photographs of bark and leaves.
pub struct Near {
    pub bark: Image,
    pub spray: Image,
}

/// Grows on this computer's threads, for the tests.
#[cfg(test)]
pub struct Threads;

#[cfg(test)]
impl Grower for Threads {
    fn now(&self) -> f64 {
        static BEGUN: std::sync::LazyLock<std::time::Instant> =
            std::sync::LazyLock::new(std::time::Instant::now);
        BEGUN.elapsed().as_secs_f64()
    }
    fn fits(&self, _: f64) -> usize {
        4
    }
    async fn grown(
        &self,
        _: f64,
        trees: &[Family],
        sparing: bool,
        until: Option<f64>,
    ) -> Vec<Option<Flat>> {
        let mut out = Vec::new();
        for four in trees.chunks(4) {
            if until.is_some_and(|until| self.now() > until) {
                out.extend(four.iter().map(|_| None));
                continue;
            }
            std::thread::scope(|scope| {
                let grow = |tree| scope.spawn(move || crate::measure::tree(tree, sparing).ok());
                let growing: Vec<_> = four.iter().map(grow).collect();
                out.extend(growing.into_iter().map(|g| g.join().unwrap()));
            });
        }
        out
    }
}
