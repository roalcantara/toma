//! CLI entry point for `toma`.

use std::io::{self, Write};
use std::process::ExitCode;

use clap::Parser;

use toma::app::{self, AskParams};
use toma::cli::{Cli, Command, ShellKind};
use toma::shell;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let _ = writeln!(io::stderr(), "toma: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> io::Result<()> {
    match cli.command {
        None => Ok(()),
        Some(Command::Init { shell: ShellKind::Zsh }) => {
            let mut out = io::stdout().lock();
            out.write_all(shell::zsh_hook().as_bytes())?;
            out.flush()
        }
        Some(Command::Ask {
            shell: ShellKind::Zsh,
            line,
            role,
            model,
            result,
        }) => {
            let rt = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
            rt.block_on(app::run_ask(AskParams {
                initial_line: line,
                role,
                model,
                result_path: result,
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;
    use toma::cli::Cli;

    #[test]
    fn cli_command_is_valid() {
        Cli::command().debug_assert();
    }
}
