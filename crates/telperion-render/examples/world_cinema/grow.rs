//! Bounded-window parallel tree grower reused from G3 `forest_flythrough`.
use std::sync::{mpsc, Condvar, Mutex};

/// Physical core count on Linux sysfs SMT topology (falls back to logical).
/// One grower per physical core avoids L2/L3 cache thrashing on multi-MB trees.
pub fn physical_cores() -> usize {
    let logical = std::thread::available_parallelism().map_or(4, |n| n.get());
    #[cfg(target_os = "linux")]
    if let Ok(siblings) =
        std::fs::read_to_string("/sys/devices/system/cpu/cpu0/topology/thread_siblings_list")
    {
        let threads_per_core = siblings
            .trim()
            .split(',')
            .map(|part| match part.split_once('-') {
                Some((a, b)) => match (a.parse::<usize>(), b.parse::<usize>()) {
                    (Ok(lo), Ok(hi)) if hi >= lo => hi - lo + 1,
                    _ => 1,
                },
                None => usize::from(!part.is_empty()),
            })
            .sum::<usize>()
            .max(1);
        if threads_per_core > 1 && logical >= threads_per_core {
            return (logical / threads_per_core).max(1);
        }
    }
    logical
}

struct DispatchState {
    next: usize,
    committed: usize,
    failed: bool,
}

struct CancelOnDrop<'a>(&'a (Mutex<DispatchState>, Condvar));

impl Drop for CancelOnDrop<'_> {
    fn drop(&mut self) {
        let (lock, cvar) = self.0;
        lock.lock().unwrap_or_else(|e| e.into_inner()).failed = true;
        cvar.notify_all();
    }
}

/// Runs `produce(idx)` dynamically across `workers` threads while bounding
/// in-flight slots to `window` ahead of `committed`, delivering results in
/// deterministic `0..total` order to `commit`.
pub fn run_windowed<T, P, C>(
    total: usize,
    workers: usize,
    window: usize,
    produce: P,
    mut commit: C,
) -> Result<(), String>
where
    T: Send,
    P: Fn(usize) -> Result<T, String> + Sync,
    C: FnMut(usize, T) -> Result<(), String>,
{
    if total == 0 {
        return Ok(());
    }
    let workers = workers.min(total).max(1);
    let window = window.max(workers);
    let gate = (
        Mutex::new(DispatchState {
            next: 0,
            committed: 0,
            failed: false,
        }),
        Condvar::new(),
    );
    let (tx, rx) = mpsc::sync_channel::<Result<(usize, T), String>>(window);
    let mut pending: Vec<Option<T>> = (0..total).map(|_| None).collect();
    let mut next_commit = 0usize;
    let mut first_err: Option<String> = None;

    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        for _ in 0..workers {
            let tx = tx.clone();
            let gate = &gate;
            let produce = &produce;
            handles.push(scope.spawn(move || loop {
                let idx = {
                    let (lock, cvar) = gate;
                    let mut st = lock.lock().unwrap_or_else(|e| e.into_inner());
                    loop {
                        if st.failed || st.next >= total {
                            return;
                        }
                        if st.next < st.committed.saturating_add(window) {
                            let i = st.next;
                            st.next += 1;
                            break i;
                        }
                        st = cvar.wait(st).unwrap_or_else(|e| e.into_inner());
                    }
                };
                let cancel = CancelOnDrop(gate);
                let msg = produce(idx).map(|item| (idx, item));
                std::mem::forget(cancel);
                let is_err = msg.is_err();
                if is_err {
                    let (lock, cvar) = gate;
                    lock.lock().unwrap_or_else(|e| e.into_inner()).failed = true;
                    cvar.notify_all();
                }
                if tx.send(msg).is_err() || is_err {
                    break;
                }
            }));
        }
        drop(tx);

        {
            let _cancel = CancelOnDrop(&gate);
            for msg in rx {
                match msg {
                    Ok((idx, item)) => {
                        pending[idx] = Some(item);
                        let mut advanced = false;
                        while let Some(ready) = pending.get_mut(next_commit).and_then(Option::take)
                        {
                            match commit(next_commit, ready) {
                                Ok(()) => {
                                    next_commit += 1;
                                    advanced = true;
                                }
                                Err(e) => {
                                    first_err = Some(e);
                                    break;
                                }
                            }
                        }
                        if first_err.is_some() {
                            break;
                        }
                        if advanced {
                            let (lock, cvar) = &gate;
                            lock.lock().unwrap_or_else(|e| e.into_inner()).committed = next_commit;
                            cvar.notify_all();
                        }
                    }
                    Err(e) => {
                        first_err = Some(e);
                        break;
                    }
                }
            }
        }
        for handle in handles {
            if handle.join().is_err() && first_err.is_none() {
                first_err = Some("a valley grower panicked".to_string());
            }
        }
    });

    if let Some(err) = first_err {
        return Err(err);
    }
    Ok(())
}
