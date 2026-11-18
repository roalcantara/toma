//! Session phases and completion statistics.

/// Usage and latency metadata reported when an ask completes.
#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    /// Concrete `provider/model` that answered.
    pub model: String,
    /// Total tokens consumed, if reported by the backend.
    pub tokens: Option<u64>,
    /// Total USD cost, if reported by the backend.
    pub cost: Option<f64>,
    /// Elapsed wall-clock seconds.
    pub seconds: f64,
}

/// Current phase of an interactive ask session.
#[derive(Debug, Clone, PartialEq)]
pub enum Phase {
    /// User is typing a request; no ask has been sent yet.
    Editing,
    /// An ask is currently running for `asked`.
    Asking {
        /// Request text that was sent.
        asked: String,
    },
    /// An ask returned one or more command alternatives.
    Answered {
        /// Request text that produced these candidates.
        asked: String,
        /// Cleaned single-line alternatives (non-empty).
        candidates: Vec<String>,
        /// Index of the currently visible alternative.
        index: usize,
        /// Optional stats once reported by the backend.
        stats: Option<Stats>,
    },
    /// The last ask failed with a message shown on the answer line.
    Failed {
        /// Request text that failed.
        asked: String,
        /// Human-readable error message.
        message: String,
    },
}
