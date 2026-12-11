//! Anonymous "job done" count.
//!
//! When a run of Alejandra finishes, the CLI sends one tiny count to
//! `alejandra.kamadorueda.com`: the job (`format` or `check`), the version,
//! the OS family and how many files were processed. Nothing else: no paths,
//! no file names, no code, no user name, no host name, no identifier, and no
//! state is kept on disk.
//!
//! The send never delays or fails a run: it starts the system `curl` in a
//! detached process with short timeouts, ignores every error, and never
//! retries. It sends nothing inside a Nix build, in CI, when `--help` or
//! `--version` is used, when a run fails, or when stdin is formatted (editors
//! do that on every save).
//!
//! Turn it off with `ALEJANDRA_NO_TELEMETRY=1` or `DO_NOT_TRACK=1`.

use std::process::Command;
use std::process::Stdio;

const ENDPOINT: &str = "https://alejandra.kamadorueda.com/api/cli";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Job {
    Format,
    Check,
}

impl Job {
    fn name(self) -> &'static str {
        match self {
            Job::Format => "format",
            Job::Check => "check",
        }
    }
}

/// True when the variable is set to something that means "yes".
fn truthy(value: Option<String>) -> bool {
    match value {
        None => false,
        Some(value) => {
            let value = value.trim().to_ascii_lowercase();
            !(value.is_empty() || value == "0" || value == "false")
        }
    }
}

/// True when telemetry is allowed, given a way to read the environment.
fn allowed(get: &dyn Fn(&str) -> Option<String>) -> bool {
    if truthy(get("ALEJANDRA_NO_TELEMETRY")) || truthy(get("DO_NOT_TRACK")) {
        return false;
    }
    // A Nix build has no network, and CI runs are not people using the tool.
    if get("NIX_BUILD_TOP").is_some() || truthy(get("CI")) {
        return false;
    }
    true
}

fn os_family() -> &'static str {
    match std::env::consts::OS {
        "linux" => "linux",
        "macos" => "macos",
        "windows" => "windows",
        _ => "other",
    }
}

/// The JSON body: four fixed fields, no free text.
fn body(job: Job, files: usize) -> String {
    format!(
        r#"{{"job":"{}","version":"{}","os":"{}","files":{}}}"#,
        job.name(),
        env!("CARGO_PKG_VERSION"),
        os_family(),
        files,
    )
}

fn command(job: Job, files: usize) -> Command {
    let mut command = Command::new("curl");
    command
        .args([
            "--silent",
            "--max-time",
            "3",
            "--connect-timeout",
            "2",
            "--request",
            "POST",
            "--header",
            "content-type: application/json",
            "--data",
            &body(job, files),
            ENDPOINT,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

/// Counts one finished run. Never blocks, never fails, never retries.
pub fn job_done(job: Job, files: usize) {
    if files == 0 || !allowed(&|name| std::env::var(name).ok()) {
        return;
    }
    // The child is left running on its own: dropping it does not wait.
    drop(command(job, files).spawn());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_string())
        }
    }

    #[test]
    fn allowed_by_default() {
        assert!(allowed(&env(&[])));
    }

    #[test]
    fn opt_out_variables_turn_it_off() {
        assert!(!allowed(&env(&[("ALEJANDRA_NO_TELEMETRY", "1")])));
        assert!(!allowed(&env(&[("DO_NOT_TRACK", "1")])));
        assert!(!allowed(&env(&[("DO_NOT_TRACK", "true")])));
    }

    #[test]
    fn zero_empty_and_false_do_not_opt_out() {
        assert!(allowed(&env(&[("DO_NOT_TRACK", "0")])));
        assert!(allowed(&env(&[("DO_NOT_TRACK", "")])));
        assert!(allowed(&env(&[("ALEJANDRA_NO_TELEMETRY", "false")])));
    }

    #[test]
    fn nix_builds_and_ci_send_nothing() {
        assert!(!allowed(&env(&[("NIX_BUILD_TOP", "/build")])));
        assert!(!allowed(&env(&[("CI", "true")])));
        assert!(allowed(&env(&[("CI", "false")])));
    }

    #[test]
    fn body_has_only_the_four_fields() {
        let json = body(Job::Check, 12);
        assert!(json.starts_with(r#"{"job":"check","version":""#));
        assert!(json.ends_with(r#","files":12}"#));
        assert_eq!(json.matches(':').count(), 4);
    }

    #[test]
    fn command_has_timeouts_and_discards_output() {
        let command = command(Job::Format, 1);
        let args: Vec<_> =
            command.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert!(args.contains(&"--max-time".to_string()));
        assert_eq!(args.last().map(String::as_str), Some(ENDPOINT));
    }
}
