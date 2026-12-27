//! One server for every agent on the computer. The first `serve` starts it and
//! each one after joins it: a client only carries its agent's lines to the
//! host's socket and back.
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// How long the host waits for another agent once the last has left.
const IDLE: Duration = Duration::from_secs(600);
/// How long a client waits for the host it started.
const PATIENCE: Duration = Duration::from_secs(30);
const NAP: Duration = Duration::from_millis(50);

/// The socket of the host `key` names: agents of one species folder and one
/// build of `tune` share it.
pub fn socket(key: &str) -> PathBuf {
    beside(&format!("{key}.sock"))
}

/// A file of the servers' own, gone with the login session.
pub fn beside(name: &str) -> PathBuf {
    let run = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let run = run.unwrap_or_else(std::env::temp_dir);
    run.join(format!("telperion-tree-maker.{name}"))
}

/// The host at `socket`, started with `arguments` where none answers.
fn joined(socket: &Path, arguments: &[String]) -> std::io::Result<UnixStream> {
    if let Ok(stream) = UnixStream::connect(socket) {
        return Ok(stream);
    }
    let log = std::fs::File::create(socket.with_extension("log"))?;
    let mut host = Command::new(std::env::current_exe()?);
    // Its own group, so the agent that started it may leave before the others.
    host.args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    host.stderr(log).process_group(0).spawn()?;
    let begun = Instant::now();
    loop {
        match UnixStream::connect(socket) {
            Err(_) if begun.elapsed() < PATIENCE => std::thread::sleep(NAP),
            answer => return answer,
        }
    }
}

/// Carries this process's lines to the host and the host's back, until the
/// agent closes its pipe.
pub fn carry(socket: &Path, arguments: &[String]) -> std::io::Result<()> {
    let stream = joined(socket, arguments)?;
    let mut up = stream.try_clone()?;
    std::thread::spawn(move || {
        let sent = std::io::copy(&mut std::io::stdin().lock(), &mut up);
        let _ = sent.and_then(|_| up.shutdown(std::net::Shutdown::Write));
    });
    let mut out = std::io::stdout();
    for line in BufReader::new(stream).lines() {
        writeln!(out, "{}", line?)?;
        out.flush()?;
    }
    Ok(())
}

/// Answers every agent that joins at `socket`, each on its own thread, until
/// none has been there for a while.
/// A second host on one socket leaves.
pub fn host(socket: &Path, answer: impl Fn(UnixStream) + Sync) -> std::io::Result<()> {
    // Two that start at once would each take the other's socket for a dead one.
    let lock = std::fs::File::create(socket.with_extension("lock"))?;
    while lock.try_lock().is_err() {
        if UnixStream::connect(socket).is_ok() {
            return Ok(());
        }
        std::thread::sleep(NAP);
    }
    let _ = std::fs::remove_file(socket);
    let listener = UnixListener::bind(socket)?;
    listener.set_nonblocking(true)?;
    let (here, mut last) = (AtomicUsize::new(0), Instant::now());
    std::thread::scope(|scope| {
        while here.load(Ordering::Relaxed) > 0 || last.elapsed() < IDLE {
            if here.load(Ordering::Relaxed) > 0 {
                last = Instant::now();
            }
            let Ok((stream, _)) = listener.accept() else {
                std::thread::sleep(NAP);
                continue;
            };
            here.fetch_add(1, Ordering::Relaxed);
            let (here, answer) = (&here, &answer);
            scope.spawn(move || {
                if stream.set_nonblocking(false).is_ok() {
                    answer(stream);
                }
                here.fetch_sub(1, Ordering::Relaxed);
            });
        }
    });
    std::fs::remove_file(socket)
}
