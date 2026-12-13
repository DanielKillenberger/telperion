//! How many devices one process may ask this driver for, and how.
//!
//! A probe, not part of the workspace. Build it alone: a new cargo package
//! with this file as `src/main.rs`, an empty `[workspace]` table, `pollster =
//! "1"` and `wgpu` at the revision the root `Cargo.toml` patches in, with the
//! root `Cargo.lock` copied beside it. Then `vkprobe hold 4`, `vkprobe drop 4`
//! or `vkprobe threads 8`; a third argument is a pause in milliseconds.
use std::sync::{Arc, Barrier};

type Held = (wgpu::Instance, wgpu::Device, wgpu::Queue);

fn request() -> Result<Held, String> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))
    .map_err(|e| format!("adapter: {e}"))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
        .map_err(|e| format!("device: {e}"))?;
    Ok((instance, device, queue))
}

fn show(results: &[Result<Held, String>]) -> String {
    results
        .iter()
        .map(|r| match r {
            Ok(_) => "ok".to_string(),
            Err(e) => format!("REFUSED({e})"),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("hold");
    let count: usize = args.get(2).and_then(|n| n.parse().ok()).unwrap_or(4);
    let pause: u64 = args.get(3).and_then(|n| n.parse().ok()).unwrap_or(0);
    let wait = || std::thread::sleep(std::time::Duration::from_millis(pause));
    match mode {
        // Each device asked for while every earlier one is still alive.
        "hold" => {
            let mut held = Vec::new();
            for _ in 0..count {
                held.push(request());
                wait();
            }
            println!("hold {count} pause={pause}ms: {}", show(&held));
        }
        // Each device let go before the next is asked for.
        "drop" => {
            let mut seen = Vec::new();
            for _ in 0..count {
                let one = request();
                seen.push(one.as_ref().map(|_| ()).map_err(Clone::clone));
                drop(one);
                wait();
            }
            let text: Vec<_> = seen
                .iter()
                .map(|r| r.as_ref().map_or_else(|e| format!("REFUSED({e})"), |_| "ok".into()))
                .collect();
            println!("drop {count} pause={pause}ms: {}", text.join(" "));
        }
        // All asked for at the same instant, from as many threads.
        "threads" => {
            let barrier = Arc::new(Barrier::new(count));
            let asking: Vec<_> = (0..count)
                .map(|_| {
                    let barrier = Arc::clone(&barrier);
                    std::thread::spawn(move || {
                        barrier.wait();
                        request()
                    })
                })
                .collect();
            let held: Vec<_> = asking.into_iter().map(|t| t.join().unwrap()).collect();
            println!("threads {count}: {}", show(&held));
        }
        other => panic!("unknown mode {other}"),
    }
}
