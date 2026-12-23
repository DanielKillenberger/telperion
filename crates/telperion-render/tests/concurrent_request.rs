//! Devices asked for at the same instant. libtest runs a binary's tests as
//! threads of one process, so every device-backed binary does this by accident;
//! here it is done on purpose, and the process has to live through it.
//!
//! Each thread closes its device and ends as soon as it has it, which is what
//! NVIDIA's driver 620.85.02 locked up on in every run: the devices closed at
//! once, from an instance each. `device::instance` and `device::Closing` keep
//! a process clear of it.
use std::io::Write;
use std::sync::{mpsc, Arc, Barrier};
use std::thread;
use std::time::Duration;

use telperion_render::{Gpu, RenderError};

const THREADS: usize = 8;
const ROUNDS: usize = 8;
/// Eight rounds take 5 to 9 s on the RTX 3080; a locked driver never ends.
const PATIENCE: Duration = Duration::from_secs(60);

/// One request, reduced to what the round needs to know: a refusal about the
/// hardware is a skip reason, any other refusal fails the test.
fn request() -> Option<String> {
    match pollster::block_on(Gpu::request(None)) {
        Ok(_) => None,
        Err(error @ (RenderError::WebGpuUnavailable(_) | RenderError::FallbackOnly { .. })) => {
            Some(error.to_string())
        }
        Err(error) => panic!("the device was there and still refused: {error}"),
    }
}

/// Every thread leaves the barrier together and asks for a device; the skip
/// reasons, if any, come back.
fn round() -> Vec<String> {
    let barrier = Arc::new(Barrier::new(THREADS));
    let asking: Vec<_> = (0..THREADS)
        .map(|_| {
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                request()
            })
        })
        .collect();
    asking
        .into_iter()
        .filter_map(|thread| thread.join().expect("a requesting thread panicked"))
        .collect()
}

/// The rounds, or the reason this machine skips them. A refusal is the whole
/// machine's, so it reaches every thread of the first round and no later one.
fn rounds() -> Option<String> {
    for nth in 0..ROUNDS {
        let refused = round();
        if let Some(reason) = refused.first() {
            assert!(
                nth == 0 && refused.len() == THREADS,
                "round {nth}: {} of {THREADS} requests were refused: {reason}",
                refused.len()
            );
            return Some(reason.clone());
        }
    }
    None
}

#[test]
fn devices_asked_for_at_once_all_arrive() {
    let (send, receive) = mpsc::channel();
    let asking = thread::spawn(move || send.send(rounds()));
    match receive.recv_timeout(PATIENCE) {
        Ok(Some(reason)) => println!("skipped: {reason}"),
        Ok(None) => {}
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            std::panic::resume_unwind(asking.join().expect_err("a round failed"));
        }
        // A panic would hang too: the driver's own exit handlers wait on the
        // same locks. `eprintln!` would be captured and lost with the process.
        Err(mpsc::RecvTimeoutError::Timeout) => {
            let _ = writeln!(
                std::io::stderr(),
                "the graphics driver locked up: {THREADS} devices opened and closed at once are not done after {PATIENCE:?}"
            );
            std::process::abort();
        }
    }
}
