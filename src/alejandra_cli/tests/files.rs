//! Runs the `alejandra` binary on files in a temporary directory:
//! what `cli.rs` cannot do because its cases must not change any file.

use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Output;

use pretty_assertions::assert_eq;

/// A directory in the temporary directory, removed when dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let path = std::env::temp_dir()
            .join(format!("alejandra-cli-files-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }

    fn write(&self, name: &str, content: &str) {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.join(name)).unwrap()
    }

    /// Runs alejandra with this directory as the working directory.
    fn run(&self, args: &[&str]) -> Run {
        run_in(&self.0, args)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Run {
    code:   Option<i32>,
    stdout: String,
    stderr: String,
}

fn run_in(dir: &Path, args: &[&str]) -> Run {
    let Output { status, stdout, stderr } =
        Command::new(env!("CARGO_BIN_EXE_alejandra"))
            .current_dir(dir)
            .env("ALEJANDRA_THREADS", "1")
            .args(args)
            .output()
            .expect("unable to run alejandra");

    Run {
        code:   status.code(),
        stdout: String::from_utf8(stdout).unwrap(),
        stderr: String::from_utf8(stderr).unwrap(),
    }
}

/// The lines of `text` without the lines of the (random) ads.
fn without_ads(text: &str) -> Vec<&str> {
    text.lines().filter(|line| !line.starts_with(['👏', '🤟', '⭐'])).collect()
}

#[test]
fn formats_a_file_in_place() {
    let dir = TempDir::new("in-place");
    dir.write("a.nix", "[\t1 ]");

    let run = dir.run(&["a.nix"]);

    assert_eq!(run.code, Some(0));
    assert_eq!(run.stdout, "Formatted: a.nix\n");
    assert!(run.stderr.contains("Success! 1 file was formatted."));
    assert_eq!(dir.read("a.nix"), "[1]\n");

    // Nothing left to format
    let run = dir.run(&["a.nix"]);

    assert_eq!(run.code, Some(0));
    assert_eq!(run.stdout, "");
    assert!(run.stderr.contains("Congratulations!"));
    assert_eq!(dir.read("a.nix"), "[1]\n");
}

#[test]
fn formats_many_files_of_a_directory_and_skips_other_files() {
    let dir = TempDir::new("many");
    dir.write("a.nix", "[\t1 ]");
    dir.write("nested/deep/b.nix", "{a=1;}");
    dir.write("nested/c.txt", "[\t1 ]");
    dir.write("nested/ok.nix", "[1]\n");

    let run = dir.run(&["."]);

    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("Checking style in 3 files using 1 thread."));
    assert!(run.stderr.contains("Success! 2 files were formatted."));
    assert_eq!(dir.read("a.nix"), "[1]\n");
    assert_eq!(dir.read("nested/deep/b.nix"), "{a = 1;}\n");
    // Not a Nix file: untouched
    assert_eq!(dir.read("nested/c.txt"), "[\t1 ]");
}

#[test]
fn check_does_not_write_and_exits_with_2() {
    let dir = TempDir::new("check");
    dir.write("a.nix", "[\t1 ]");
    dir.write("b.nix", "[\t2 ]");
    dir.write("ok.nix", "[3]\n");

    let run = dir.run(&["--check", "."]);

    assert_eq!(run.code, Some(2));
    let mut lines: Vec<&str> = run.stdout.lines().collect();
    lines.sort_unstable();
    assert_eq!(lines, [
        "Requires formatting: ./a.nix",
        "Requires formatting: ./b.nix"
    ]);
    assert!(run.stderr.contains("Alert! 2 files require formatting."));
    assert_eq!(dir.read("a.nix"), "[\t1 ]");
    assert_eq!(dir.read("b.nix"), "[\t2 ]");

    let run = dir.run(&["--check", "a.nix"]);

    assert_eq!(run.code, Some(2));
    assert!(run.stderr.contains("Alert! 1 file requires formatting."));
}

#[test]
fn errors_are_listed_and_exit_with_1() {
    let dir = TempDir::new("errors");
    dir.write("bad1.nix", "[");
    dir.write("bad2.nix", "{ a = 1");
    dir.write("good.nix", "[\t1 ]");

    let run = dir.run(&["."]);

    assert_eq!(run.code, Some(1));
    assert!(
        run.stderr.contains("Failed! 2 errors found at:"),
        "{}",
        run.stderr
    );
    assert!(run.stderr.contains("- ./bad1.nix: unexpected end of file"));
    assert!(run.stderr.contains("- ./bad2.nix: unexpected end of file"));
    // The good file is formatted anyway, the bad ones are not touched
    assert_eq!(dir.read("good.nix"), "[1]\n");
    assert_eq!(dir.read("bad1.nix"), "[");

    let run = dir.run(&["bad1.nix"]);

    assert_eq!(run.code, Some(1));
    assert!(run.stderr.contains("Failed! 1 error found at:"));

    // Errors can be silenced
    let run = dir.run(&["bad1.nix", "-qq"]);

    assert_eq!(run.code, Some(1));
    assert_eq!(run.stderr, "");
}

#[test]
fn quiet_hides_the_messages_but_still_formats() {
    let dir = TempDir::new("quiet");
    dir.write("a.nix", "[\t1 ]");

    let run = dir.run(&["-q", "a.nix"]);

    assert_eq!(run.code, Some(0));
    assert_eq!(run.stdout, "");
    assert_eq!(run.stderr, "");
    assert_eq!(dir.read("a.nix"), "[1]\n");
}

#[test]
fn a_missing_path_formats_nothing() {
    let dir = TempDir::new("missing");

    let run = dir.run(&["missing.nix"]);

    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("Checking style in 0 files"));
}

#[test]
fn exclude_skips_files_and_directories() {
    let dir = TempDir::new("exclude");
    dir.write("a.nix", "[\t1 ]");
    dir.write("vendor/b.nix", "[\t2 ]");
    dir.write("c.nix", "[\t3 ]");

    let run = dir.run(&[".", "--exclude", "./vendor", "-e", "./c.nix"]);

    assert_eq!(run.code, Some(0));
    assert_eq!(dir.read("a.nix"), "[1]\n");
    assert_eq!(dir.read("vendor/b.nix"), "[\t2 ]");
    assert_eq!(dir.read("c.nix"), "[\t3 ]");
}

#[test]
fn gitignored_files_are_skipped_unless_asked() {
    let dir = TempDir::new("gitignore");
    dir.write(".gitignore", "ignored.nix\n");
    dir.write("ignored.nix", "[\t1 ]");
    dir.write("kept.nix", "[\t2 ]");

    let run = dir.run(&["."]);

    assert_eq!(run.code, Some(0));
    assert_eq!(dir.read("ignored.nix"), "[\t1 ]");
    assert_eq!(dir.read("kept.nix"), "[2]\n");

    let run = dir.run(&[".", "--no-gitignore"]);

    assert_eq!(run.code, Some(0));
    assert_eq!(dir.read("ignored.nix"), "[1]\n");
}

#[test]
fn alejandra_toml_in_the_working_directory_is_used() {
    let dir = TempDir::new("default-config");
    dir.write("alejandra.toml", "indentation = \"FourSpaces\"\n");
    dir.write("a.nix", "{\n a=1;\n b=2;}");

    let run = dir.run(&["a.nix"]);

    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("Using config from: alejandra.toml"));
    assert_eq!(dir.read("a.nix"), "{\n    a = 1;\n    b = 2;\n}\n");

    // Messages can be hidden
    dir.write("a.nix", "{\n a=1;\n b=2;}");
    let run = dir.run(&["-q", "a.nix"]);

    assert_eq!(run.stderr, "");
    assert_eq!(dir.read("a.nix"), "{\n    a = 1;\n    b = 2;\n}\n");
}

#[test]
fn an_explicit_config_wins_over_the_default_one() {
    let dir = TempDir::new("explicit-config");
    dir.write("alejandra.toml", "indentation = \"FourSpaces\"\n");
    dir.write("tabs.toml", "indentation = \"Tabs\"\n");
    dir.write("a.nix", "{\n a=1;\n b=2;}");

    let run = dir.run(&["--config", "tabs.toml", "a.nix"]);

    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("Using config from: tabs.toml"));
    assert_eq!(dir.read("a.nix"), "{\n\ta = 1;\n\tb = 2;\n}\n");
}

#[test]
fn the_old_flag_name_still_works_and_warns() {
    let dir = TempDir::new("old-config-flag");
    dir.write("tabs.toml", "indentation = \"Tabs\"\n");
    dir.write("a.nix", "{\n a=1;\n b=2;}");

    let run = dir.run(&["--experimental-config", "tabs.toml", "a.nix"]);

    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("--experimental-config is deprecated"));
    assert_eq!(dir.read("a.nix"), "{\n\ta = 1;\n\tb = 2;\n}\n");

    // Both flags together are refused
    let run = dir.run(&[
        "--config",
        "tabs.toml",
        "--experimental-config",
        "tabs.toml",
        "a.nix",
    ]);

    assert_eq!(run.code, Some(2));
}

#[test]
fn the_config_path_can_come_from_the_environment() {
    let dir = TempDir::new("config-env");
    dir.write("tabs.toml", "indentation = \"Tabs\"\n");
    dir.write("a.nix", "{\n a=1;\n b=2;}");

    let Output { status, stderr, .. } =
        Command::new(env!("CARGO_BIN_EXE_alejandra"))
            .current_dir(&dir.0)
            .env("ALEJANDRA_THREADS", "1")
            .env("ALEJANDRA_CONFIG", "tabs.toml")
            .arg("a.nix")
            .output()
            .expect("unable to run alejandra");

    assert_eq!(status.code(), Some(0));
    assert!(String::from_utf8(stderr).unwrap().contains("tabs.toml"));
    assert_eq!(dir.read("a.nix"), "{\n\ta = 1;\n\tb = 2;\n}\n");
}

#[test]
fn a_config_that_cannot_be_used_stops_everything() {
    let dir = TempDir::new("bad-config");
    dir.write("a.nix", "[\t1 ]");
    dir.write("wrong.toml", "indentation = \"Nine\"\n");

    let run = dir.run(&["--config", "missing.toml", "a.nix"]);

    assert_eq!(run.code, Some(1));
    assert!(run.stderr.contains("Unable to read config:"), "{}", run.stderr);

    let run = dir.run(&["--config", "wrong.toml", "a.nix"]);

    assert_eq!(run.code, Some(1));
    assert!(run.stderr.contains("Errors found in config:"), "{}", run.stderr);

    // The errors can be silenced, the exit code stays
    let run = dir.run(&["--config", "wrong.toml", "a.nix", "-qq"]);

    assert_eq!(run.code, Some(1));
    assert_eq!(run.stderr, "");

    // Nothing was formatted
    assert_eq!(dir.read("a.nix"), "[\t1 ]");
}

#[test]
fn threads_must_be_a_positive_number() {
    let dir = TempDir::new("threads");
    dir.write("a.nix", "[\t1 ]");

    let run = dir.run(&["--threads", "0", "a.nix"]);

    assert_eq!(run.code, Some(2));
    assert!(run.stderr.contains("--threads"), "{}", run.stderr);
    assert_eq!(dir.read("a.nix"), "[\t1 ]");

    let run = dir.run(&["--threads", "3", "a.nix"]);

    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("using 3 threads."), "{}", run.stderr);
}

#[test]
fn stdin_is_formatted_to_stdout() {
    use std::io::Write;
    use std::process::Stdio;

    let dir = TempDir::new("stdin");
    dir.write("a.nix", "[\t1 ]");

    let mut child = Command::new(env!("CARGO_BIN_EXE_alejandra"))
        .current_dir(&dir.0)
        .args(["-q", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"{a=1;}").unwrap();
    let output = child.wait_with_output().unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "{a = 1;}\n");
    // Files in the directory are not touched
    assert_eq!(dir.read("a.nix"), "[\t1 ]");
}

#[test]
fn an_ad_follows_the_messages_of_a_success() {
    let dir = TempDir::new("ad");
    dir.write("a.nix", "[1]\n");

    let run = dir.run(&["a.nix"]);

    // Lines that are not messages are the ad
    let lines = without_ads(&run.stderr);
    assert!(lines.len() < run.stderr.lines().count(), "{}", run.stderr);
}

#[test]
fn stdin_that_is_not_utf8_is_an_error_not_a_panic() {
    use std::io::Write;
    use std::process::Stdio;

    for args in [&["--quiet"][..], &["lint", "-"][..]] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_alejandra"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(b"\"\xff\"").unwrap();
        let output = child.wait_with_output().unwrap();

        assert_eq!(output.status.code(), Some(1));
        assert_eq!(output.stdout, b"");
        assert!(String::from_utf8(output.stderr)
            .unwrap()
            .contains("stream did not contain valid UTF-8"));
    }
}

#[test]
fn exclude_works_however_the_paths_are_written() {
    let dir = TempDir::new("exclude-spelling");
    let absolute = dir.0.join("sub").to_str().unwrap().to_string();

    for exclude in ["sub", "./sub", "sub/", "./sub/b.nix", &absolute] {
        for include in [".", "sub"] {
            dir.write("sub/b.nix", "[1  ]\n");

            dir.run(&[include, "--exclude", exclude]);

            assert_eq!(
                dir.read("sub/b.nix"),
                "[1  ]\n",
                "{include} --exclude {exclude}"
            );
        }
    }
}

#[test]
fn a_file_given_twice_is_linted_once() {
    let dir = TempDir::new("twice");
    dir.write("a.nix", "let b = 1; in 2\n");

    let run = dir.run(&["lint", "a.nix", "./a.nix", "."]);

    assert_eq!(run.stdout.matches("unused-binding").count(), 1);
}
