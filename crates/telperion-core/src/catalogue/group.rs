//! What a control does to the tree, the panel's groups (fn-284 R3): every
//! catalogue row and every engine setting sits in one, beside its meaning.
//! A row is placed by its own path first, then by the longest prefix that
//! holds it; an engine setting by its name.

/// A group of controls, in the order the panel shows them: the most
/// telling first, the engine's internals last and closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Size,
    Form,
    Branching,
    Leaves,
    Flowers,
    Bark,
    Supernatural,
    Advanced,
}

impl Group {
    pub const ALL: [Group; 8] = [
        Group::Size,
        Group::Form,
        Group::Branching,
        Group::Leaves,
        Group::Flowers,
        Group::Bark,
        Group::Supernatural,
        Group::Advanced,
    ];

    /// The group's heading on the panel.
    pub const fn title(self) -> &'static str {
        match self {
            Group::Size => "size and age",
            Group::Form => "trunk and form",
            Group::Branching => "branching",
            Group::Leaves => "leaves and fronds",
            Group::Flowers => "flowers and fruit",
            Group::Bark => "bark and colour",
            Group::Supernatural => "supernatural",
            Group::Advanced => "advanced",
        }
    }
}

use Group::{Advanced, Bark, Branching, Flowers, Form, Leaves, Size, Supernatural};

/// Catalogue rows by path or path prefix (ending in `/`).
const ROWS: &[(&str, Group)] = &[
    ("/age", Size),
    ("/skeleton/seed", Advanced),
    ("/skeleton/bias/supernatural/", Supernatural),
    ("/radii/trunkRadius", Advanced),
    ("/skeleton/twigs/twig/diameter", Advanced),
    ("/skeleton/twigs/", Leaves),
    ("/canopy/maxInstances", Advanced),
    ("/canopy/clumpNeighbours", Advanced),
    ("/canopy/clumpSystemOrder", Advanced),
    ("/canopy/leafBase", Form),
    ("/canopy/", Leaves),
    ("/element/axialSegments", Advanced),
    ("/element/crossSegments", Advanced),
    ("/element/", Leaves),
    ("/surface/radialSegments", Advanced),
    ("/surface/cambialFluting", Bark),
    ("/surface/spiralGrain", Bark),
    ("/surface/", Form),
    ("/material/fruit", Flowers),
    ("/material/bloom", Flowers),
    ("/material/", Bark),
    ("/bloom/", Flowers),
    ("/supernatural/", Supernatural),
    ("/traits/wood/", Form),
    ("/traits/form/", Branching),
    ("/traits/roots/", Form),
];

/// The group of the catalogue row at `path`.
pub fn of_row(path: &str) -> Option<Group> {
    let exact = ROWS.iter().find(|(p, _)| *p == path);
    let prefix = (ROWS.iter())
        .filter(|(p, _)| path.starts_with(p))
        .max_by_key(|(p, _)| p.len());
    exact.or(prefix).map(|&(_, g)| g)
}
