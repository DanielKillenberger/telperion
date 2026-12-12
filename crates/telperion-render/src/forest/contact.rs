//! World-space contacts on the forest: each resident detailed tree takes
//! them in its own frame, so only the trees a sphere reaches respond
//! (`interactive-limb-contact-response`).

use telperion_core::math::Vec3;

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
    let v = |a: [f32; 3]| Vec3::new(a[0] as f64, a[1] as f64, a[2] as f64);
    let a = |v: Vec3| [v.x as f32, v.y as f32, v.z as f32];
    contacts
        .iter()
        .map(|c| Contact {
            centre: a(placement.local_point(v(c.centre))),
            radius: c.radius,
            push: a(placement.local_direction(v(c.push))),
        })
        .collect()
}
