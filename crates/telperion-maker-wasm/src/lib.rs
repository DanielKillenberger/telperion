//! The tree maker as a page runs it. One worker holds the making and waits;
//! others grow and measure trees or draw them, each with its own memory, so
//! the page answers meanwhile and all of it is given back when they end.
#[cfg(target_arch = "wasm32")]
mod crew;
#[cfg(target_arch = "wasm32")]
mod maker;
