//! Structured hand-off payload between `toma ask` and the calling shell hook.
//!
//! Uses NUL-delimited `key=value` records so zsh can parse the file with builtins only
//! (`IFS= read -r -d ''`), preserving quotes, `$`, backticks, leading hyphens, and newlines
//! byte-for-byte without shell evaluation.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Final outcome of a `toma ask` session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// User accepted the command onto the shell line.
    Sealed,
    /// User cancelled and requested their typed text back.
    Cancelled,
}

impl Outcome {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Sealed => "sealed",
            Self::Cancelled => "cancelled",
        }
    }

    fn parse(value: &str) -> io::Result<Self> {
        match value {
            "sealed" => Ok(Self::Sealed),
            "cancelled" => Ok(Self::Cancelled),
            other => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unknown hand-off outcome: {other:?}"),
            )),
        }
    }
}

/// Payload written by `toma ask` and read by the shell hook with builtins only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandOff {
    /// Whether the session ended with a seal or cancel.
    pub outcome: Outcome,
    /// Resulting buffer text for the shell line.
    pub buffer: String,
    /// Selected role to remember in the shell session.
    pub role: String,
    /// Selected model to remember in the shell session.
    pub model: String,
}

impl HandOff {
    /// Write the hand-off payload to `path` as NUL-delimited `key=value` records.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if any field contains a NUL byte or writing fails.
    pub fn write_to(&self, path: &Path) -> io::Result<()> {
        self.write_to_with_scrollback(path, false)
    }

    /// Write the hand-off payload and indicate whether a scrollback line was printed before exit.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if any field contains a NUL byte or writing fails.
    pub fn write_to_with_scrollback(&self, path: &Path, scrollback: bool) -> io::Result<()> {
        for (name, val) in [("buffer", &self.buffer), ("role", &self.role), ("model", &self.model)] {
            if val.as_bytes().contains(&0) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("hand-off field `{name}` contains NUL byte"),
                ));
            }
        }

        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(path)?;

        write_record(&mut file, "outcome", self.outcome.as_str())?;
        write_record(&mut file, "role", &self.role)?;
        write_record(&mut file, "model", &self.model)?;
        write_record(&mut file, "buffer", &self.buffer)?;
        if scrollback {
            write_record(&mut file, "scrollback", "1")?;
        }
        file.flush()
    }

    /// Read a hand-off payload from `path`.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if reading fails or required fields are missing or malformed.
    pub fn read_from(path: &Path) -> io::Result<Self> {
        let bytes = fs::read(path)?;
        let mut outcome: Option<Outcome> = None;
        let mut buffer: Option<String> = None;
        let mut role = String::new();
        let mut model = String::new();

        for record in bytes.split(|&b| b == 0) {
            if record.is_empty() {
                continue;
            }
            let text = std::str::from_utf8(record)
                .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, format!("invalid utf-8: {err}")))?;
            let (key, val) = text.split_once('=').ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("malformed hand-off record: {text:?}"),
                )
            })?;
            match key {
                "outcome" => outcome = Some(Outcome::parse(val)?),
                "buffer" => buffer = Some(val.to_owned()),
                "role" => val.clone_into(&mut role),
                "model" => val.clone_into(&mut model),
                _ => {}
            }
        }

        Ok(Self {
            outcome: outcome.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing outcome"))?,
            buffer: buffer.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing buffer"))?,
            role,
            model,
        })
    }
}

fn write_record(file: &mut fs::File, key: &str, value: &str) -> io::Result<()> {
    file.write_all(key.as_bytes())?;
    file.write_all(b"=")?;
    file.write_all(value.as_bytes())?;
    file.write_all(b"\0")
}
