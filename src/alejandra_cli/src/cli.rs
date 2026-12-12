//! The entry point: parse the command line and run the command.

use clap::CommandFactory;
use clap::Parser;

use crate::args::Cli;
use crate::args::Command;

pub fn main() -> ! {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => usage_error(error),
    };

    match cli.command {
        None => crate::fmt::main(cli.format),
        Some(Command::Fmt(args)) => crate::fmt::main(args),
        Some(Command::Lint(args)) => crate::lint::main(args),
        Some(Command::Check(args)) => crate::check::main(args),
        Some(Command::Lsp) => crate::lsp::main(),
    }
}

/// Prints a usage error (or the help) and exits.
///
/// A usage error of `alejandra check` exits with 1, because the code 2
/// means "problems found" there. For the other commands it is clap's 2.
fn usage_error(error: clap::Error) -> ! {
    let _ = error.print();
    if !error.use_stderr() {
        std::process::exit(0);
    }
    let is_check =
        Cli::command().ignore_errors(true).get_matches().subcommand_name()
            == Some("check");
    std::process::exit(if is_check { 1 } else { 2 });
}
