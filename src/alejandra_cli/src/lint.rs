//! `alejandra lint`

use futures::future::RemoteHandle;
use futures::stream::FuturesUnordered;
use futures::task::SpawnExt;

use crate::args::LintArgs;
use crate::report;
use crate::report::FileResult;
use crate::report::Problem;
use crate::verbosity::Verbosity;

fn lint_source(source: &str) -> Result<Vec<Problem>, String> {
    Ok(alejandra_lint::lint(source)?
        .into_iter()
        .map(|diagnostic| {
            let (line, column) = diagnostic.line_and_column(source);
            Problem {
                rule: diagnostic.rule,
                message: diagnostic.message.clone(),
                line,
                column,
                fixable: diagnostic.fix.is_some(),
            }
        })
        .collect())
}

fn lint_file(path: String, fix: bool) -> FileResult {
    let result = (|| -> Result<(Vec<Problem>, usize), String> {
        let source = std::fs::read_to_string(&path)
            .map_err(|error| format!("Unable to read: {error}"))?;
        if !fix {
            return Ok((lint_source(&source)?, 0));
        }
        let (fixed_source, fixed) = alejandra_lint::fix(&source)?;
        if fixed_source != source {
            std::fs::write(&path, &fixed_source)
                .map_err(|error| format!("Unable to write: {error}"))?;
        }
        Ok((lint_source(&fixed_source)?, fixed))
    })();

    match result {
        Ok((problems, fixed)) => {
            FileResult { path, problems, fixed, error: None }
        }
        Err(error) => FileResult {
            path,
            problems: Vec::new(),
            fixed: 0,
            error: Some(error),
        },
    }
}

/// Lints the files on `threads` threads, sorted by path.
pub(crate) fn lint_paths(
    paths: Vec<String>,
    fix: bool,
    threads: usize,
) -> Vec<FileResult> {
    let pool = futures::executor::ThreadPoolBuilder::new()
        .pool_size(threads)
        .create()
        .expect("Unable to instantiate a new thread pool.");
    let futures: FuturesUnordered<RemoteHandle<FileResult>> = paths
        .into_iter()
        .map(|path| {
            pool.spawn_with_handle(async move { lint_file(path, fix) })
                .expect("Unable to spawn linting task.")
        })
        .collect();
    let mut results: Vec<FileResult> =
        futures::executor::block_on_stream(futures).collect();
    results.sort_by(|a, b| a.path.cmp(&b.path));
    results
}

/// Lists on stderr the files that failed.
/// Returns how many failed, and how many problems there are.
pub(crate) fn report_errors(
    results: &[FileResult],
    verbosity: Verbosity,
) -> (usize, usize) {
    let errors: Vec<(&String, &String)> = results
        .iter()
        .filter_map(|result| {
            result.error.as_ref().map(|error| (&result.path, error))
        })
        .collect();
    if !errors.is_empty() && verbosity.allows_errors() {
        eprintln!();
        eprintln!(
            "Failed! {} error{} found at:",
            errors.len(),
            if errors.len() == 1 { "" } else { "s" },
        );
        for (path, error) in &errors {
            eprintln!("- {path}: {error}");
        }
    }
    let problems = results.iter().map(|result| result.problems.len()).sum();
    (errors.len(), problems)
}

pub(crate) fn main(args: LintArgs) -> ! {
    if args.list_rules {
        for rule in alejandra_lint::RULES {
            println!("{rule}");
        }
        std::process::exit(0);
    }

    let verbosity = match args.quiet {
        0 => Verbosity::Everything,
        1 => Verbosity::NoInfo,
        _ => Verbosity::NoErrors,
    };
    let threads =
        args.threads.map_or_else(num_cpus::get_physical, Into::<usize>::into);

    let include: Vec<&str> = args.include.iter().map(String::as_str).collect();
    let mut results: Vec<FileResult> = match &include[..] {
        &[] | &["-"] => {
            let mut source = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut source)
                .expect("Unable to read stdin.");
            let path = "<stdin>".to_string();
            vec![match lint_source(&source) {
                Ok(problems) => {
                    FileResult { path, problems, fixed: 0, error: None }
                }
                Err(error) => FileResult {
                    path,
                    problems: Vec::new(),
                    fixed: 0,
                    error: Some(error),
                },
            }]
        }
        include => {
            let paths = crate::find::nix_files(
                include,
                &args.exclude,
                !args.no_gitignore,
            );
            lint_paths(paths, args.fix, threads)
        }
    };
    results.sort_by(|a, b| a.path.cmp(&b.path));

    print!("{}", report::render(args.format, alejandra_lint::RULES, &results));
    let (errors, problem_count) = report_errors(&results, verbosity);
    let fixed_count: usize = results.iter().map(|result| result.fixed).sum();

    if verbosity.allows_info() {
        if args.fix && fixed_count > 0 {
            eprintln!(
                "Fixed {fixed_count} problem{}.",
                if fixed_count == 1 { "" } else { "s" },
            );
        }
        if errors == 0 {
            if problem_count == 0 {
                eprintln!("No problems found in {} file(s).", results.len());
            } else {
                eprintln!(
                    "Found {problem_count} problem{}.",
                    if problem_count == 1 { "" } else { "s" },
                );
            }
        }
    }

    std::process::exit(if errors > 0 {
        1
    } else if problem_count > 0 {
        2
    } else {
        0
    });
}
