use std::fs::read_to_string;
use std::io::Read;

use alejandra::config::Config;
use clap::value_parser;
use clap::ArgAction;
use clap::Parser;
use futures::future::RemoteHandle;
use futures::stream::FuturesUnordered;
use futures::task::SpawnExt;

use crate::ads::random_ad;
use crate::telemetry;
use crate::verbosity::Verbosity;

/// The Uncompromising Nix Code Formatter.
#[derive(Debug, Parser)]
#[clap(
    name="Alejandra",

    after_help = concat!(
        "Alejandra will exit with status code:\n",
        "  1, if any error occurs.\n",
        "  2, if --check was used and any file requires formatting.\n",
        "  0, otherwise.\n",
        "\n",
        "Anonymous usage count:\n",
        "Alejandra sends one anonymous count when a run finishes: the job\n",
        "(format or check), the Alejandra version, your OS family, and how\n",
        "many files were processed. It never sends file names, paths, code,\n",
        "your user name, hostname or any identifier, and it stores no IP\n",
        "address. It sends nothing inside a Nix build, in CI, or when the\n",
        "network is down, and it never slows or fails a run. Turn it off with\n",
        "ALEJANDRA_NO_TELEMETRY=1 or DO_NOT_TRACK=1.",
    ),
    term_width = 80,
    version,
)]
struct CLIArgs {
    /// Files or directories, or a single "-" (or leave empty) to format stdin.
    #[clap(multiple_values = true)]
    include: Vec<String>,

    /// Files or directories to exclude from formatting.
    #[clap(long, short, multiple_occurrences = true)]
    exclude: Vec<String>,

    /// Also format the files that .gitignore files ignore. By default they
    /// are skipped, unless named directly.
    #[clap(long)]
    no_gitignore: bool,

    /// Check if the input is already formatted and disable writing in-place
    /// the modified content.
    #[clap(long, short)]
    check: bool,

    /// Path to a config file. If not provided, it'll default to
    /// `alejandra.toml` in the current directory. If not found, it'll use the
    /// default style.
    #[clap(long, env = "ALEJANDRA_CONFIG")]
    config: Option<String>,

    /// Deprecated alias of --config.
    #[clap(long, hide = true, conflicts_with = "config")]
    experimental_config: Option<String>,

    /// Number of formatting threads to spawn. Defaults to the number of
    /// physical CPUs.
    #[clap(
        long, short,
        env = "ALEJANDRA_THREADS",
        value_parser = value_parser!(u8).range(1..),
    )]
    threads: Option<u8>,

    /// Use once to hide informational messages,
    /// twice to hide error messages.
    #[clap(long, short, action = ArgAction::Count)]
    quiet: u8,
}

#[derive(Clone)]
struct FormattedPath {
    pub path:   String,
    pub status: alejandra::format::Status,
}

fn format_stdin(config: Config, verbosity: Verbosity) -> FormattedPath {
    let mut before = String::new();
    let path = "<anonymous file on stdin>".to_string();

    if verbosity.allows_info() {
        eprintln!("Formatting stdin.");
        eprintln!("Use --help to see all command line options.");
        eprintln!("use --quiet to suppress this and other messages.");
    }

    std::io::stdin()
        .read_to_string(&mut before)
        .expect("Unable to read stdin.");

    let (status, data) =
        alejandra::format::in_memory(path.clone(), before.clone(), config);

    print!("{data}");

    FormattedPath { path, status }
}

fn format_paths(
    paths: Vec<String>,
    config: Config,
    in_place: bool,
    threads: usize,
    verbosity: Verbosity,
) -> Vec<FormattedPath> {
    let paths_len = paths.len();

    if verbosity.allows_info() {
        eprintln!(
            "Checking style in {paths_len} file{} using {threads} thread{}.",
            if paths_len == 1 { "" } else { "s" },
            if threads == 1 { "" } else { "s" },
        );
        eprintln!();
    }

    let pool = futures::executor::ThreadPoolBuilder::new()
        .pool_size(threads)
        .create()
        .expect("Unable to instantiate a new thread pool.");

    let futures: FuturesUnordered<RemoteHandle<FormattedPath>> = paths
        .into_iter()
        .map(|path| {
            pool.spawn_with_handle(async move {
                let status =
                    alejandra::format::in_fs(path.clone(), config, in_place);

                if let alejandra::format::Status::Changed(changed) = status {
                    if changed && verbosity.allows_info() {
                        println!(
                            "{}: {path}",
                            if in_place {
                                "Formatted"
                            } else {
                                "Requires formatting"
                            },
                        );
                    }
                }

                FormattedPath { path: path.clone(), status }
            })
            .expect("Unable to spawn formatting task.")
        })
        .collect();

    futures::executor::block_on_stream(futures).collect()
}

pub fn main() -> ! {
    // `alejandra lint ...`. To format a file or directory named `lint`,
    // write `./lint`.
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.first().map(String::as_str) == Some("lint") {
        crate::lint::main(arguments[1..].to_vec());
    }
    // `alejandra check`: `--check` and `lint` together.
    if arguments.first().map(String::as_str) == Some("check") {
        crate::check::main(arguments[1..].to_vec());
    }
    // `alejandra lsp`: a language server over stdio.
    if arguments.first().map(String::as_str) == Some("lsp") {
        crate::lsp::main();
    }

    let args = CLIArgs::parse();

    let in_place = !args.check;

    let include: Vec<&str> =
        args.include.iter().map(String::as_str).collect::<Vec<&str>>();

    let threads =
        args.threads.map_or_else(num_cpus::get_physical, Into::<usize>::into);

    let verbosity = match args.quiet {
        0 => Verbosity::Everything,
        1 => Verbosity::NoInfo,
        _ => Verbosity::NoErrors,
    };

    if args.experimental_config.is_some() && verbosity.allows_info() {
        eprintln!(
            "Warning: --experimental-config is deprecated, use --config."
        );
    }

    let config_path =
        args.config.as_deref().or(args.experimental_config.as_deref());

    let config = resolve_config(config_path, verbosity);

    let formatted_paths = match &include[..] {
        &[] | &["-"] => {
            vec![crate::cli::format_stdin(config, verbosity)]
        }
        include => {
            let paths = crate::find::nix_files(
                include,
                &args.exclude,
                !args.no_gitignore,
            );

            crate::cli::format_paths(
                paths, config, in_place, threads, verbosity,
            )
        }
    };

    let errors = formatted_paths
        .iter()
        .filter(|formatted_path| {
            matches!(formatted_path.status, alejandra::format::Status::Error(_))
        })
        .count();

    if errors > 0 {
        if verbosity.allows_errors() {
            eprintln!();
            eprintln!(
                "Failed! {errors} error{} found at:",
                if errors == 1 { "" } else { "s" }
            );
            for formatted_path in formatted_paths {
                if let alejandra::format::Status::Error(error) =
                    formatted_path.status
                {
                    eprintln!("- {}: {error}", formatted_path.path);
                }
            }
        }

        std::process::exit(1);
    }

    // One anonymous count per finished run; stdin runs (editors) send none.
    if !matches!(&include[..], &[] | &["-"]) {
        telemetry::job_done(
            if in_place {
                telemetry::Job::Format
            } else {
                telemetry::Job::Check
            },
            formatted_paths.len(),
        );
    }

    let changed = formatted_paths
        .iter()
        .filter(|formatted_path| match formatted_path.status {
            alejandra::format::Status::Changed(changed) => changed,
            _ => false,
        })
        .count();

    if changed > 0 {
        if verbosity.allows_info() {
            eprintln!();
            eprintln!(
                "{}! {changed} file{} {}.",
                if in_place { "Success" } else { "Alert" },
                if changed == 1 { "" } else { "s" },
                match (changed == 1, in_place) {
                    (false, true) => "were formatted",
                    (false, false) => "require formatting",
                    (true, true) => "was formatted",
                    (true, false) => "requires formatting",
                }
            );

            if in_place {
                eprintln!();
                eprint!("{}", random_ad());
            }
        }

        std::process::exit(if in_place { 0 } else { 2 });
    }

    if verbosity.allows_info() {
        eprintln!();
        eprintln!(
            "Congratulations! Your code complies with the Alejandra style."
        );
        eprintln!();
        eprint!("{}", random_ad());
    }

    std::process::exit(0);
}

fn try_resolve_config(path: Option<&str>) -> Result<Config, String> {
    if let Some(path) = path {
        let contents = read_to_string(path)
            .map_err(|error| format!("Unable to read config: {}", error))?;

        toml::from_str::<Config>(&contents)
            .map_err(|error| format!("Errors found in config: {}", error))
    } else {
        Ok(Config::default())
    }
}

fn resolve_config(path: Option<&str>, verbosity: Verbosity) -> Config {
    let default_config_path = "alejandra.toml";

    // If no path was provided and the default config path exists, use it
    let path = path.or_else(|| {
        std::fs::exists(default_config_path)
            .unwrap_or(false)
            .then_some(default_config_path)
    });

    if let Some(path) = path {
        if verbosity.allows_info() {
            eprintln!("Using config from: {}", path);
        }
    }

    match try_resolve_config(path) {
        Ok(config) => config,
        Err(error) => {
            if verbosity.allows_errors() {
                eprintln!("{}", error);
            }
            std::process::exit(1);
        }
    }
}
