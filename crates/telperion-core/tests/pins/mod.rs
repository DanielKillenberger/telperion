//! Digests held to the values written beside them.
//! `node scripts/check-pins.mjs --write` reads what this prints and writes them.

/// Every digest of `pins` (its name, the value written, the value now) is what
/// it was; all that moved are named at once.
pub fn hold(pins: impl IntoIterator<Item = (String, u64, u64)>) {
    let moved = pins.into_iter().filter(|(_, was, now)| was != now);
    let moved: Vec<_> = moved
        .map(|(name, was, now)| format!("pin {was:#018x} is now {now:#018x}: {name}"))
        .collect();
    assert!(moved.is_empty(), "moved:\n{}", moved.join("\n"));
}
