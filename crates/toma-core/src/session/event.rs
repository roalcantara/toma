//! Inputs, backend events, and side effects for the ask session state machine.

use super::state::Stats;

/// User inputs handled by [`super::Session`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    /// Accept the shown alternative, ask when empty, or retry on error.
    Enter,
    /// Ask, cycle to the next alternative, refine if edited, or retry on error.
    Tab,
    /// Cycle to the previous alternative.
    BackTab,
    /// Cancel any running ask and return the current request text.
    Cancel,
    /// Cycle the active role (`⌃T`).
    RoleKey,
    /// Cycle the active model (`⌃P`).
    ModelKey,
    /// The request line text was edited to the given string.
    Edited(String),
}

/// Asynchronous events arriving from the active backend stream.
#[derive(Debug, Clone, PartialEq)]
pub enum BackendEvent {
    /// The backend reported the concrete model answering the request (may differ after fallback).
    Answering {
        /// Provider/model identifier that is answering.
        model: String,
    },
    /// Incremental streamed text or reasoning chunk.
    Delta(String),
    /// Cleaned single-line command alternatives (best first, up to 5).
    Candidates(Vec<String>),
    /// Usage and timing statistics for the completed ask.
    Stats(Stats),
    /// The ask failed with a human-readable error message.
    Failed(String),
}

/// Side effect requested by [`super::Session::on_input`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// No external action required.
    None,
    /// Start a new ask (cancelling any previous ask stream).
    Ask {
        /// Monotonic generation tag used to discard stale events.
        generation: u64,
        /// Current plain-English request text.
        request: String,
        /// Previous command alternative when refining an existing answer.
        previous: Option<String>,
    },
    /// Cancel an in-flight ask without leaving `toma`.
    CancelAsk,
    /// Accept `command` onto the shell prompt line and exit `toma`.
    Seal {
        /// Selected single-line shell command.
        command: String,
    },
    /// Exit `toma`, cancel any running ask, and restore `request` to the shell line.
    Cancel {
        /// User's typed request text.
        request: String,
    },
}
