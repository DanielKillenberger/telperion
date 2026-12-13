//! World-space contacts on the forest: each resident detailed tree takes
//! them in its own frame, so only the trees a sphere reaches respond
//! (`interactive-limb-contact-response`).

use crate::{
    forest::{renderer::ForestRenderer, TreePlacement},
    wind::Contact,
};

impl ForestRenderer {
    /// Replaces the world-space spheres pressing on the forest. Resident
    /// detailed trees take them as the wind clock advances (`set_wind_time`),
    /// in calm too; trees drawn by the one-cantilever far wind take none.
    pub fn set_contacts(&mut self, contacts: &[Contact]) {
        self.contacts.clear();
        self.contacts.extend_from_slice(contacts);
    }
}

#[cfg(test)]
mod tests;

/// The world-space `contacts` in the frame of the tree standing at `placement`.
pub(super) fn local_contacts(placement: &TreePlacement, contacts: &[Contact]) -> Vec<Contact> {
    let frame = |c: &Contact| {
        c.in_frame(
            |p| placement.local_point(p),
            |d| placement.local_direction(d),
        )
    };
    contacts.iter().map(frame).collect()
}
