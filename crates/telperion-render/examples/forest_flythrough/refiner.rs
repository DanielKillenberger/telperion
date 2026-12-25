//! Background Hero refinement for the fly-through (R3, R6): worker threads
//! own every tree's grown `GrowthSession` and read each requested tree's full
//! mesh off it, growing nothing again; the capture loop only asks and
//! collects, so no frame waits on a tree.
use std::collections::HashSet;
use std::sync::{mpsc, Arc};
use std::thread::JoinHandle;

use telperion_core::{mesh::GrowthSession, Detail};
use telperion_render::{ForestRenderer, HeroMesh};

type Refined = (usize, Result<HeroMesh, String>);

pub struct Refiner {
    requests: Vec<mpsc::Sender<usize>>,
    results: mpsc::Receiver<Refined>,
    asked: HashSet<usize>,
    workers: Vec<JoinHandle<()>>,
}

impl Refiner {
    /// Spreads `sessions` (indexed by tree id) over `workers` threads, tree
    /// `id` on worker `id % workers`.
    pub fn spawn(sessions: Vec<(GrowthSession, f64)>, workers: usize) -> Self {
        let workers = workers.max(1);
        let mut owned: Vec<Vec<(usize, GrowthSession, f64)>> =
            (0..workers).map(|_| Vec::new()).collect();
        for (id, (session, age)) in sessions.into_iter().enumerate() {
            owned[id % workers].push((id, session, age));
        }
        let (sender, results) = mpsc::channel::<Refined>();
        let mut requests = Vec::with_capacity(workers);
        let mut handles = Vec::with_capacity(workers);
        for trees in owned {
            let (ask, asked) = mpsc::channel::<usize>();
            let sender = sender.clone();
            handles.push(std::thread::spawn(move || {
                for id in asked {
                    let Some((_, session, age)) = trees.iter().find(|(t, _, _)| *t == id) else {
                        continue;
                    };
                    let refined = session
                        .drawn_with_detail(*age, Detail::FULL)
                        .map_err(|e| e.to_string())
                        .and_then(|m| HeroMesh::packed(Arc::new(m)).map_err(|e| e.to_string()))
                        .map_err(|e| format!("tree {id} did not refine: {e}"));
                    if sender.send((id, refined)).is_err() {
                        break;
                    }
                }
            }));
            requests.push(ask);
        }
        Self {
            requests,
            results,
            asked: HashSet::new(),
            workers: handles,
        }
    }

    /// Asks for every tree in `ids` not already on its way.
    pub fn ask(&mut self, ids: impl IntoIterator<Item = usize>) {
        for id in ids {
            if self.asked.insert(id) {
                let _ = self.requests[id % self.requests.len()].send(id);
            }
        }
    }

    /// Hands every refined mesh that has arrived to `forest`, without
    /// waiting; returns how many it handed over.
    pub fn collect(&mut self, forest: &mut ForestRenderer) -> Result<usize, String> {
        let mut handed = 0;
        while let Ok(refined) = self.results.try_recv() {
            self.hand(forest, refined)?;
            handed += 1;
        }
        Ok(handed)
    }

    /// Waits until every tree asked for so far has arrived and been handed
    /// to `forest`; for keyframes and the opening frame only.
    pub fn settle(&mut self, forest: &mut ForestRenderer) -> Result<(), String> {
        while !self.asked.is_empty() {
            let refined = self
                .results
                .recv()
                .map_err(|_| "the refiners stopped".to_string())?;
            self.hand(forest, refined)?;
        }
        Ok(())
    }

    fn hand(&mut self, forest: &mut ForestRenderer, (id, refined): Refined) -> Result<(), String> {
        self.asked.remove(&id);
        forest
            .submit_hero_mesh(id, refined?)
            .map_err(|e| e.to_string())
    }
}

impl Drop for Refiner {
    fn drop(&mut self) {
        self.requests.clear();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}
