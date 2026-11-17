//! CLI entry point for `toma`.

use clap::Parser;

/// Plain words to an editable shell command, inline at the prompt.
#[derive(Debug, Parser)]
#[command(name = "toma", version, about = toma_core::tagline())]
struct Cli {}

fn main() {
    let _cli = Cli::parse();
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    #[test]
    fn cli_command_is_valid() {
        Cli::command().debug_assert();
    }
}
