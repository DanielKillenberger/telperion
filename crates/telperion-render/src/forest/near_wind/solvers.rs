//! The other side: the solvers of the trees a page sent away.

use std::collections::HashMap;

use super::wire::{read_request, refused, serial_of, write_sway};
use crate::{device::Result, forest::wire::Writer, wind::WindSolver};

/// Steps the near trees one renderer sent away. It needs no device, and
/// holds a tree only as long as each request names it.
#[derive(Default)]
pub struct NearWindSolvers {
    /// By generation: the solver, and the clock it stands at.
    trees: HashMap<u32, (WindSolver, f32)>,
}

impl NearWindSolvers {
    /// Steps every tree `request` names (`ForestRenderer::near_wind_request`)
    /// to its clock, and answers with their poses.
    pub fn answer(&mut self, request: &[u8]) -> Result<Vec<u8>> {
        let mut before = std::mem::take(&mut self.trees);
        let mut answer = Writer::new(64 * 1024);
        answer.u32(serial_of(request)?);
        read_request(request, |order| {
            let now = order.now;
            let (mut solver, since) = if order.limbs.is_empty() {
                let known = before.remove(&order.generation);
                known.ok_or_else(|| refused("a tree whose limbs were never sent"))?
            } else {
                (WindSolver::from_rig(&order.limbs)?, now.seconds)
            };
            solver.catch_up(since, now);
            write_sway(&mut answer, order.generation, &now, &solver)?;
            self.trees.insert(order.generation, (solver, now.seconds));
            Ok(())
        })?;
        Ok(answer.out)
    }

    /// Trees it holds a solver for.
    pub fn len(&self) -> usize {
        self.trees.len()
    }

    pub fn is_empty(&self) -> bool {
        self.trees.is_empty()
    }
}
