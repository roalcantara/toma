//! Opt-in interaction trace: when `TOMA_LOG` names a file, every step of an ask is appended to it.
//!
//! The trace holds requests, answers and the shell buffer, so it is off unless asked for and never
//! leaves the machine. The zsh hook appends its own `zsh` lines to the same file.

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

struct Sink {
    file: Mutex<File>,
    started: Instant,
}

static SINK: OnceLock<Option<Sink>> = OnceLock::new();

/// Open the trace file named by `TOMA_LOG`, if any. Later calls are no-ops.
pub fn init() {
    SINK.get_or_init(|| {
        let path = std::env::var_os("TOMA_LOG").filter(|p| !p.is_empty())?;
        let file = OpenOptions::new().create(true).append(true).open(path).ok()?;
        Some(Sink {
            file: Mutex::new(file),
            started: Instant::now(),
        })
    });
}

/// Whether a trace file is open.
#[must_use]
pub fn enabled() -> bool {
    SINK.get().is_some_and(Option::is_some)
}

/// Append one line: wall-clock seconds, milliseconds since start, pid, then the message.
pub fn log(args: fmt::Arguments<'_>) {
    let Some(Some(sink)) = SINK.get() else {
        return;
    };
    let wall = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let since = sink.started.elapsed().as_millis();
    let line = format!("{wall:.3} +{since}ms toma[{}] {args}\n", std::process::id());
    if let Ok(mut file) = sink.file.lock() {
        // A failed trace write must never disturb the ask itself.
        let _ = file.write_all(line.as_bytes());
    }
}

/// Append a formatted line to the `TOMA_LOG` trace, when one is open.
#[macro_export]
macro_rules! trace {
    ($($arg:tt)*) => {
        if $crate::trace::enabled() {
            $crate::trace::log(format_args!($($arg)*));
        }
    };
}
