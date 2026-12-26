//! Short exclusive GPU windows inside a `telperion-heavy --share` job.
//!
//! Spawns `telperion-heavy quiet --seconds N` with a piped stdin, waits for the
//! single `quiet` readiness line, and closes stdin on `release` (or `Drop`) so
//! paused sibling scopes thaw immediately.
//!
//! Activation modes:
//! - `TELPERION_QUIET=0`: explicitly disabled (e.g. a caller already holding
//!   the queue lock, like `scripts/gpu-row.mjs`).
//! - `TELPERION_QUIET=1`: required (set by `scripts/gate.py` when it queues the
//!   timing part with `--share`); never degrades to a no-op, so a failed helper
//!   or missing capability invalidates the timing under R5.
//! - unset: activates automatically only inside a running `telperion-heavy`
//!   `--share` ticket when the installed script advertises `quiet --seconds`;
//!   exclusive `--card` tickets, older scripts, and outside-queue runs get a
//!   no-op guard.
use std::fmt;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, ChildStderr, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

/// Longest single quiet window `telperion-heavy quiet` accepts (R1 probe limit).
pub const MAX_SECONDS: u32 = 20;

const QUEUE_PROGRAM: &str = "telperion-heavy";

/// Why a quiet window did not hold for the measurement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuietError {
    /// The window hit its `--seconds` ceiling and thawed siblings early (exit 124).
    CutShort(String),
    /// An outside GPU job, early-resumed sibling, or missing telemetry disturbed
    /// the window (exit 75).
    Disturbed(String),
    /// `telperion-heavy quiet` could not start or exited unexpectedly.
    Failed { code: Option<i32>, detail: String },
}

impl fmt::Display for QuietError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CutShort(detail) => write!(f, "quiet window cut short: {detail}"),
            Self::Disturbed(detail) => write!(f, "quiet window disturbed: {detail}"),
            Self::Failed {
                code: Some(code),
                detail,
            } => write!(f, "quiet window failed (exit {code}): {detail}"),
            Self::Failed { code: None, detail } => write!(f, "quiet window failed: {detail}"),
        }
    }
}

impl std::error::Error for QuietError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Off,
    Required,
    Auto,
}

struct Active {
    child: Child,
    stdin: Option<ChildStdin>,
    stderr_thread: Option<JoinHandle<String>>,
}

/// Guard for one quiet window. Call `release` after the timed frames finish so
/// cut-short (`124`) or disturbed (`75`) windows are surfaced; dropping the guard
/// still closes stdin, drains diagnostics, and reaps the helper cleanly.
pub struct Quiet {
    inner: Option<Active>,
}

impl Quiet {
    /// Acquires a quiet window of at most `seconds` (1..=20) according to
    /// `TELPERION_QUIET` and the current `telperion-heavy` scope.
    pub fn acquire(seconds: u32) -> std::result::Result<Self, QuietError> {
        match mode_from_env() {
            Mode::Off => Ok(Self { inner: None }),
            Mode::Required => Self::acquire_with(QUEUE_PROGRAM, seconds),
            Mode::Auto => {
                if !in_shared_queue_scope() || !queue_supports_quiet(QUEUE_PROGRAM) {
                    return Ok(Self { inner: None });
                }
                Self::acquire_with(QUEUE_PROGRAM, seconds)
            }
        }
    }

    /// Whether this guard actually holds a `telperion-heavy quiet` window.
    pub fn is_active(&self) -> bool {
        self.inner.is_some()
    }

    /// Closes stdin to thaw siblings, waits for `telperion-heavy quiet`, and
    /// fails if the window was cut short (`124`), disturbed (`75`), or errored.
    pub fn release(mut self) -> std::result::Result<(), QuietError> {
        let Some(mut active) = self.inner.take() else {
            return Ok(());
        };
        drop(active.stdin.take());
        let status = active.child.wait().map_err(|error| QuietError::Failed {
            code: None,
            detail: error.to_string(),
        })?;
        let detail = join_stderr(active.stderr_thread.take());
        classify_exit(status.code(), detail)
    }

    fn acquire_with(program: &str, seconds: u32) -> std::result::Result<Self, QuietError> {
        if seconds == 0 || seconds > MAX_SECONDS {
            return Err(QuietError::Failed {
                code: None,
                detail: format!("seconds {seconds} must be between 1 and {MAX_SECONDS}"),
            });
        }
        let mut child = Command::new(program)
            .args(["quiet", "--seconds", &seconds.to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| QuietError::Failed {
                code: None,
                detail: format!("could not start {program} quiet: {error}"),
            })?;
        let stdin = child.stdin.take();
        let stderr = child.stderr.take();
        let stderr_thread = thread::spawn(move || read_stderr(stderr));
        let stdout = match child.stdout.take() {
            Some(stdout) => stdout,
            None => {
                drop(stdin);
                let _ = child.wait();
                let _ = stderr_thread.join();
                return Err(QuietError::Failed {
                    code: None,
                    detail: "missing stdout pipe".into(),
                });
            }
        };
        let mut line = String::new();
        let read = BufReader::new(stdout).read_line(&mut line);
        if read.is_ok() && line.trim() == "quiet" {
            return Ok(Self {
                inner: Some(Active {
                    child,
                    stdin,
                    stderr_thread: Some(stderr_thread),
                }),
            });
        }
        drop(stdin);
        let code = child.wait().ok().and_then(|s| s.code());
        let detail = join_stderr(Some(stderr_thread));
        let fallback = match read {
            Err(error) => format!("failed reading readiness: {error}"),
            Ok(_) if line.trim().is_empty() => "exited before printing quiet".into(),
            Ok(_) => format!("unexpected readiness line {:?}", line.trim()),
        };
        let detail = if detail.is_empty() { fallback } else { detail };
        match classify_exit(code, detail.clone()) {
            Err(err) => Err(err),
            Ok(()) => Err(QuietError::Failed { code, detail }),
        }
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        if let Some(mut active) = self.inner.take() {
            drop(active.stdin.take());
            let _ = active.child.wait();
            let _ = join_stderr(active.stderr_thread.take());
        }
    }
}

fn read_stderr(stderr: Option<ChildStderr>) -> String {
    let mut text = String::new();
    if let Some(mut pipe) = stderr {
        let _ = pipe.read_to_string(&mut text);
    }
    text.trim().to_owned()
}

fn join_stderr(handle: Option<JoinHandle<String>>) -> String {
    handle.and_then(|h| h.join().ok()).unwrap_or_default()
}

fn classify_exit(code: Option<i32>, detail: String) -> std::result::Result<(), QuietError> {
    let msg = |fallback: &str| {
        if detail.is_empty() {
            fallback.to_owned()
        } else {
            detail
        }
    };
    match code {
        Some(0) => Ok(()),
        Some(124) => Err(QuietError::CutShort(msg("time limit reached"))),
        Some(75) => Err(QuietError::Disturbed(msg("outside GPU disturbance"))),
        other => Err(QuietError::Failed {
            code: other,
            detail: msg("unexpected exit"),
        }),
    }
}

fn parse_mode(value: Option<&str>) -> Mode {
    match value {
        Some("0") => Mode::Off,
        Some("1") => Mode::Required,
        _ => Mode::Auto,
    }
}

fn mode_from_env() -> Mode {
    let value = std::env::var("TELPERION_QUIET").ok();
    parse_mode(value.as_deref())
}

fn heavy_scope_pid(cgroup: &str) -> Option<&str> {
    cgroup.lines().find_map(|line| {
        let unit = line.rsplit('/').next()?;
        let pid = unit
            .strip_prefix("telperion-heavy-")?
            .strip_suffix(".scope")?;
        (!pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit())).then_some(pid)
    })
}

fn ticket_dir_from(state: Option<&str>, runtime: Option<&str>) -> PathBuf {
    if let Some(state) = state.filter(|v| !v.is_empty()) {
        return PathBuf::from(state).join("jobs");
    }
    let runtime = runtime
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    runtime.join("telperion-heavy")
}

fn ticket_dir() -> PathBuf {
    let state = std::env::var("TELPERION_HEAVY_STATE").ok();
    let runtime = std::env::var("XDG_RUNTIME_DIR").ok();
    ticket_dir_from(state.as_deref(), runtime.as_deref())
}

fn ticket_is_running_shared(text: &str) -> bool {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(text) else {
        return false;
    };
    val.get("state").and_then(|v| v.as_str()) == Some("running")
        && val.get("card").and_then(|v| v.as_bool()) == Some(true)
        && val.get("share").and_then(|v| v.as_bool()) == Some(true)
}

fn in_shared_queue_scope() -> bool {
    if !cfg!(target_os = "linux") || std::env::var_os("TELPERION_CARD").is_none() {
        return false;
    }
    let Ok(cgroup) = std::fs::read_to_string("/proc/self/cgroup") else {
        return false;
    };
    let Some(pid) = heavy_scope_pid(&cgroup) else {
        return false;
    };
    let Ok(ticket) = std::fs::read_to_string(ticket_dir().join(format!("{pid}.json"))) else {
        return false;
    };
    ticket_is_running_shared(&ticket)
}

fn help_supports_quiet(text: &str) -> bool {
    text.contains("quiet --seconds")
}

fn queue_supports_quiet(program: &str) -> bool {
    static SUPPORTED: AtomicBool = AtomicBool::new(false);
    if program == QUEUE_PROGRAM && SUPPORTED.load(Ordering::Relaxed) {
        return true;
    }
    let Ok(out) = Command::new(program).arg("--help").output() else {
        return false;
    };
    let ok = help_supports_quiet(&String::from_utf8_lossy(&out.stdout))
        || help_supports_quiet(&String::from_utf8_lossy(&out.stderr));
    if ok && program == QUEUE_PROGRAM {
        SUPPORTED.store(true, Ordering::Relaxed);
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    mod unix {
        use super::*;
        use std::fs;
        use std::os::unix::fs::PermissionsExt;
        use std::sync::atomic::{AtomicU64, Ordering};

        struct TempScript {
            dir: PathBuf,
            path: PathBuf,
        }

        impl TempScript {
            fn new(body: &str) -> Self {
                static COUNTER: AtomicU64 = AtomicU64::new(0);
                let n = COUNTER.fetch_add(1, Ordering::Relaxed);
                let dir = std::env::temp_dir().join(format!(
                    "telperion-quiet-rust-test-{}-{n}",
                    std::process::id()
                ));
                fs::create_dir_all(&dir).expect("temp dir");
                let path = dir.join("fake-heavy");
                fs::write(&path, body).expect("write script");
                fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod");
                Self { dir, path }
            }
        }

        impl Drop for TempScript {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.dir);
            }
        }

        #[test]
        fn acquires_and_releases_cleanly_on_exit_zero() {
            let script = TempScript::new("#!/bin/sh\necho quiet\ncat >/dev/null\nexit 0\n");
            let quiet = Quiet::acquire_with(script.path.to_str().unwrap(), 5).expect("quiet");
            assert!(quiet.is_active());
            quiet.release().expect("release ok");
        }

        #[test]
        fn reports_cut_short_and_disturbed_on_release_and_before_ready() {
            let cut = TempScript::new(
                "#!/bin/sh\necho quiet\ncat >/dev/null\necho 'window hit 5 s' >&2\nexit 124\n",
            );
            let q = Quiet::acquire_with(cut.path.to_str().unwrap(), 5).expect("ready");
            assert_eq!(
                q.release(),
                Err(QuietError::CutShort("window hit 5 s".into()))
            );

            let disturbed = TempScript::new(
                "#!/bin/sh\necho quiet\ncat >/dev/null\necho 'outside GPU pid 99' >&2\nexit 75\n",
            );
            let q = Quiet::acquire_with(disturbed.path.to_str().unwrap(), 5).expect("ready");
            assert_eq!(
                q.release(),
                Err(QuietError::Disturbed("outside GPU pid 99".into()))
            );

            let early_disturbed =
                TempScript::new("#!/bin/sh\necho 'pmon unavailable' >&2\nexit 75\n");
            assert_eq!(
                Quiet::acquire_with(early_disturbed.path.to_str().unwrap(), 5).err(),
                Some(QuietError::Disturbed("pmon unavailable".into()))
            );

            let bad_exit = TempScript::new("#!/bin/sh\necho 'not in card scope' >&2\nexit 2\n");
            assert_eq!(
                Quiet::acquire_with(bad_exit.path.to_str().unwrap(), 5).err(),
                Some(QuietError::Failed {
                    code: Some(2),
                    detail: "not in card scope".into()
                })
            );
        }

        #[test]
        fn drop_closes_stdin_and_thaws_without_explicit_release() {
            let marker = std::env::temp_dir().join(format!(
                "telperion-quiet-drop-marker-{}",
                std::process::id()
            ));
            let _ = fs::remove_file(&marker);
            let body = format!(
                "#!/bin/sh\necho quiet\ncat >/dev/null\necho thawed > '{}'\nexit 0\n",
                marker.display()
            );
            let script = TempScript::new(&body);
            {
                let _quiet = Quiet::acquire_with(script.path.to_str().unwrap(), 5).expect("ready");
            }
            assert!(marker.exists(), "Drop must close stdin and wait for thaw");
            let _ = fs::remove_file(&marker);
        }

        #[test]
        fn large_stderr_before_ready_and_on_cleanup_never_deadlocks() {
            // Exceeds Linux's 64 KiB pipe buffer both before readiness and on exit.
            let noisy = TempScript::new(
                "#!/bin/sh\n\
                 python3 -c 'import sys; sys.stderr.write(\"a\" * 150000); sys.stderr.flush()'\n\
                 echo quiet\n\
                 cat >/dev/null\n\
                 python3 -c 'import sys; sys.stderr.write(\"b\" * 150000); sys.stderr.flush()'\n\
                 exit 0\n",
            );
            let q = Quiet::acquire_with(noisy.path.to_str().unwrap(), 5).expect("ready");
            q.release().expect("release ok");
            {
                let _q = Quiet::acquire_with(noisy.path.to_str().unwrap(), 5).expect("ready drop");
            }
        }

        #[test]
        fn required_mode_fails_instead_of_silently_becoming_noop() {
            let err = Quiet::acquire_with("/nonexistent/telperion-heavy-missing", 5).err();
            assert!(matches!(err, Some(QuietError::Failed { code: None, .. })));
        }
    }

    #[test]
    fn parses_mode_ticket_cgroup_help_and_bounds() {
        assert_eq!(parse_mode(Some("0")), Mode::Off);
        assert_eq!(parse_mode(Some("1")), Mode::Required);
        assert_eq!(parse_mode(None), Mode::Auto);
        assert!(matches!(
            Quiet::acquire_with("/nonexistent", 0),
            Err(QuietError::Failed { code: None, .. })
        ));
        assert!(matches!(
            Quiet::acquire_with("/nonexistent", MAX_SECONDS + 1),
            Err(QuietError::Failed { code: None, .. })
        ));
        assert_eq!(
            heavy_scope_pid(
                "0::/user.slice/user-1000.slice/user@1000.service/app.slice/telperion-heavy-42.scope\n"
            ),
            Some("42")
        );
        assert_eq!(
            heavy_scope_pid("0::/user.slice/user-1000.slice/session-2.scope\n"),
            None
        );
        assert_eq!(
            ticket_dir_from(Some("/tmp/isolated"), Some("/run/user/1000")),
            PathBuf::from("/tmp/isolated/jobs")
        );
        assert_eq!(
            ticket_dir_from(None, Some("/run/user/1000")),
            PathBuf::from("/run/user/1000/telperion-heavy")
        );
        assert_eq!(
            ticket_dir_from(Some(""), None),
            PathBuf::from("/tmp/telperion-heavy")
        );
        assert!(ticket_is_running_shared(
            r#"{"state":"running","card":true,"share":true}"#
        ));
        assert!(!ticket_is_running_shared(
            r#"{"state":"running","card":true,"share":false}"#
        ));
        assert!(!ticket_is_running_shared(
            r#"{"state":"waiting","card":true,"share":true}"#
        ));
        assert!(help_supports_quiet("  telperion-heavy quiet --seconds N\n"));
        assert!(!help_supports_quiet(
            "  telperion-heavy <GB> [--card [--share]] -- <command>\n"
        ));
    }
}
