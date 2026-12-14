//! CLI argument definitions for `toma`.

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

/// Plain words to an editable shell command, inline at the prompt.
#[derive(Debug, Parser)]
#[command(name = "toma", version = crate::version::VERSION, about = toma_core::tagline())]
pub struct Cli {
    /// Subcommand to execute.
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// Supported CLI subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print the shell integration hook.
    Init {
        /// Target shell.
        shell: ShellKind,
    },
    /// Open inline ask mode and hand the result back to the shell.
    Ask {
        /// Calling shell.
        #[arg(long)]
        shell: ShellKind,
        /// Initial prompt line text.
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        line: String,
        /// Active role remembered by the shell.
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        role: String,
        /// Active model remembered by the shell.
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        model: String,
        /// File path where the hand-off payload is written.
        #[arg(long)]
        result: PathBuf,
    },
}

/// Supported interactive shells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ShellKind {
    /// Z shell.
    Zsh,
}
