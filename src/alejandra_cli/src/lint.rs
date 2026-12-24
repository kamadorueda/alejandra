//! `alejandra lint`

use futures::future::RemoteHandle;
use futures::stream::FuturesUnordered;
use futures::task::SpawnExt;

use crate::args::LintArgs;
use crate::args::LintFormat;
use crate::verbosity::Verbosity;

struct Problem {
    rule:    &'static str,
    message: String,
    line:    usize,
    column:  usize,
    fixable: bool,
}

struct FileResult {
    path:     String,
    problems: Vec<Problem>,
    fixed:    usize,
    error:    Option<String>,
}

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

fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            character if (character as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", character as u32))
            }
            character => out.push(character),
        }
    }
    out.push('"');
    out
}

/// GitHub Actions workflow commands escape these characters.
fn github_escape(text: &str, property: bool) -> String {
    let mut out =
        text.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A");
    if property {
        out = out.replace(':', "%3A").replace(',', "%2C");
    }
    out
}

/// The path as the URI that SARIF wants.
fn sarif_uri(path: &str) -> String {
    let mut out = String::new();
    for character in path.replace('\\', "/").chars() {
        match character {
            ' ' => out.push_str("%20"),
            '%' => out.push_str("%25"),
            '#' => out.push_str("%23"),
            '?' => out.push_str("%3F"),
            character => out.push(character),
        }
    }
    out
}

fn sarif_document(results: &[String]) -> String {
    let rules: Vec<String> = alejandra_lint::RULES
        .iter()
        .map(|rule| format!("{{\"id\":{}}}", json_string(rule)))
        .collect();
    format!(
        "{{\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\
         \"version\":\"2.1.0\",\"runs\":[{{\"tool\":{{\"driver\":{{\
         \"name\":\"alejandra\",\"version\":{},\"informationUri\":\
         \"https://github.com/kamadorueda/alejandra\",\"rules\":[{}]}}}},\
         \"results\":[{}]}}]}}",
        json_string(env!("CARGO_PKG_VERSION")),
        rules.join(","),
        results.join(","),
    )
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
            let problems = std::io::Read::read_to_string(
                &mut std::io::stdin(),
                &mut source,
            )
            .map_err(|error| format!("Unable to read: {error}"))
            .and_then(|_| lint_source(&source));
            let path = "<stdin>".to_string();
            vec![match problems {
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
            let pool = futures::executor::ThreadPoolBuilder::new()
                .pool_size(threads)
                .create()
                .expect("Unable to instantiate a new thread pool.");
            let fix = args.fix;
            let futures: FuturesUnordered<RemoteHandle<FileResult>> = paths
                .into_iter()
                .map(|path| {
                    pool.spawn_with_handle(async move { lint_file(path, fix) })
                        .expect("Unable to spawn linting task.")
                })
                .collect();
            futures::executor::block_on_stream(futures).collect()
        }
    };
    results.sort_by(|a, b| a.path.cmp(&b.path));

    let mut problem_count = 0;
    let mut fixed_count = 0;
    let mut errors = Vec::new();
    let mut json_items = Vec::new();
    let mut sarif_items = Vec::new();

    for result in &results {
        fixed_count += result.fixed;
        if let Some(error) = &result.error {
            errors.push((&result.path, error));
        }
        for problem in &result.problems {
            problem_count += 1;
            match args.format {
                LintFormat::Text => println!(
                    "{}:{}:{}: {}: {}{}",
                    result.path,
                    problem.line,
                    problem.column,
                    problem.rule,
                    problem.message,
                    if problem.fixable { " (fixable)" } else { "" },
                ),
                LintFormat::Github => println!(
                    "::warning file={},line={},col={},title={}::{}",
                    github_escape(&result.path, true),
                    problem.line,
                    problem.column,
                    github_escape(problem.rule, true),
                    github_escape(&problem.message, false),
                ),
                LintFormat::Sarif => sarif_items.push(format!(
                    "{{\"ruleId\":{},\"level\":\"warning\",\"message\":{{\"\
                     text\":{}}},\"locations\":[{{\"physicalLocation\":{{\"\
                     artifactLocation\":{{\"uri\":{}}},\"region\":{{\"\
                     startLine\":{},\"startColumn\":{}}}}}}}]}}",
                    json_string(problem.rule),
                    json_string(&problem.message),
                    json_string(&sarif_uri(&result.path)),
                    problem.line,
                    problem.column,
                )),
                LintFormat::Json => json_items.push(format!(
                    "{{\"path\":{},\"line\":{},\"column\":{},\"rule\":{},\"\
                     message\":{},\"fixable\":{}}}",
                    json_string(&result.path),
                    problem.line,
                    problem.column,
                    json_string(problem.rule),
                    json_string(&problem.message),
                    problem.fixable,
                )),
            }
        }
    }
    if matches!(args.format, LintFormat::Json) {
        println!("[{}]", json_items.join(","));
    }
    if matches!(args.format, LintFormat::Sarif) {
        println!("{}", sarif_document(&sarif_items));
    }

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

    if verbosity.allows_info() {
        if args.fix && fixed_count > 0 {
            eprintln!(
                "Fixed {fixed_count} problem{}.",
                if fixed_count == 1 { "" } else { "s" },
            );
        }
        if errors.is_empty() {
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

    std::process::exit(if !errors.is_empty() {
        1
    } else if problem_count > 0 {
        2
    } else {
        0
    });
}
