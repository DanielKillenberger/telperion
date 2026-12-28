# Friction

- **28 Dec 2026, the graphics card's lock.** Each picture job of this spec takes 10 to 80 seconds and waited 2 to 10 minutes for the card, behind other checkouts' drawing gates and merges: about 1.5 hours of waiting over the work so far. What helped: reading the sun on a tree and its steps on the CPU, by depth, in 2 seconds (`steps/tests/sun.rs`), so that the card only confirms. What would remove it: a lock that lets a job of under 30 seconds go between the parts of a long gate.
- **28 Dec 2026, a wait loop that never ended.** A script of mine ended a line with `cat > /dev/null`, which waited for input for ever; 10 minutes lost. My own slip, nothing to change in the repository.
