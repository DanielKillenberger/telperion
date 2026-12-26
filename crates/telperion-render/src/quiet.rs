//! Short exclusive GPU windows inside a `telperion-heavy --share` job.
//!
//! Spawns `telperion-heavy quiet --seconds N` with a piped stdin, waits for the
//! single `quiet` readiness line, and closes stdin on `release` (or `Drop`) so
//! paused sibling scopes thaw immediately. Outside a queued card scope, or when
//! an older `telperion-heavy` without `quiet` is installed, `acquire` returns a
//! no-op guard so callers keep working as before.
use std::fmt;
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::OnceLock;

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

struct Active {
    child: Child,
    stdin: Option<ChildStdin>,
    _stdout: Option<BufReader<ChildStdout>>,
    stderr: Option<ChildStderr>,
}

/// Guard for one quiet window. Call `release` after the timed frames finish so
/// cut-short (`124`) or disturbed (`75`) windows are surfaced; dropping the guard
/// still closes stdin and reaps the helper so siblings never stay paused.
pub struct Quiet {
    inner: Option<Active>,
}

impl Quiet {
    /// Acquires a quiet window of at most `seconds` (1..=20) when running inside
    /// a `telperion-heavy` card scope with a `quiet`-capable script installed.
    /// Otherwise returns a no-op guard.
    pub fn acquire(seconds: u32) -> std::result::Result<Self, QuietError> {
        if !in_queue_card_scope() || !queue_supports_quiet() {
            return Ok(Self { inner: None });
        }
        Self::acquire_with(QUEUE_PROGRAM, seconds)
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
        let detail = read_stderr(active.stderr.take());
        let status = active.child.wait().map_err(|error| QuietError::Failed {
            code: None,
            detail: error.to_string(),
        })?;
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
        let stdout = child.stdout.take().ok_or_else(|| QuietError::Failed {
            code: None,
            detail: "missing stdout pipe".into(),
        })?;
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let read = reader.read_line(&mut line);
        if read.is_ok() && line.trim() == "quiet" {
            return Ok(Self {
                inner: Some(Active {
                    child,
                    stdin,
                    _stdout: Some(reader),
                    stderr,
                }),
            });
        }
        drop(reader);
        drop(stdin);
        let detail = read_stderr(stderr);
        let code = child.wait().ok().and_then(|s| s.code());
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

fn cgroup_in_heavy_scope(cgroup: &str) -> bool {
    cgroup.lines().any(|line| {
        line.rsplit('/')
            .next()
            .is_some_and(|unit| unit.starts_with("telperion-heavy-") && unit.ends_with(".scope"))
    })
}

fn in_queue_card_scope() -> bool {
    if !cfg!(target_os = "linux") || std::env::var_os("TELPERION_CARD").is_none() {
        return false;
    }
    std::fs::read_to_string("/proc/self/cgroup")
        .map(|text| cgroup_in_heavy_scope(&text))
        .unwrap_or(false)
}

fn help_supports_quiet(text: &str) -> bool {
    text.contains("quiet --seconds")
}

fn queue_supports_quiet() -> bool {
    static SUPPORTED: OnceLock<bool> = OnceLock::new();
    *SUPPORTED.get_or_init(|| {
        let Ok(out) = Command::new(QUEUE_PROGRAM).arg("--help").output() else {
            return false;
        };
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        help_supports_quiet(&stdout) || help_supports_quiet(&stderr)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    mod unix {
        use super::*;
        use std::fs;
        use std::os::unix::fs::PermissionsExt;
        use std::path::PathBuf;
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
    }

    #[test]
    fn rejects_out_of_range_seconds_and_parses_cgroup_and_help() {
        assert!(matches!(
            Quiet::acquire_with("/nonexistent", 0),
            Err(QuietError::Failed { code: None, .. })
        ));
        assert!(matches!(
            Quiet::acquire_with("/nonexistent", MAX_SECONDS + 1),
            Err(QuietError::Failed { code: None, .. })
        ));
        assert!(cgroup_in_heavy_scope(
            "0::/user.slice/user-1000.slice/user@1000.service/app.slice/telperion-heavy-42.scope\n"
        ));
        assert!(!cgroup_in_heavy_scope(
            "0::/user.slice/user-1000.slice/session-2.scope\n"
        ));
        assert!(help_supports_quiet("  telperion-heavy quiet --seconds N\n"));
        assert!(!help_supports_quiet(
            "  telperion-heavy <GB> [--card [--share]] -- <command>\n"
        ));
    }
}
