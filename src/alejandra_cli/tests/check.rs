use std::process::Command;
use std::process::Stdio;

fn check(args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_alejandra"))
        .arg("check")
        .args(args)
        .env("ALEJANDRA_NO_TELEMETRY", "1")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stderr).unwrap()
            + &String::from_utf8(output.stdout).unwrap(),
    )
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("alejandra-check-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn clean_exit_0() {
    let dir = temp_dir("clean");
    std::fs::write(dir.join("a.nix"), "{a}: a\n").unwrap();
    let (code, _) = check(&["--no-gitignore", dir.to_str().unwrap()]);
    assert_eq!(code, 0);
}

#[test]
fn needs_format_exit_2() {
    let dir = temp_dir("format");
    std::fs::write(dir.join("a.nix"), "{a}:  a").unwrap();
    let (code, output) = check(&["--no-gitignore", dir.to_str().unwrap()]);
    assert_eq!(code, 2);
    assert!(output.contains("require"), "{output}");
}

#[test]
fn lint_problem_exit_2() {
    let dir = temp_dir("lint");
    std::fs::write(dir.join("a.nix"), "let a = 1; in 2\n").unwrap();
    let (code, output) = check(&["--no-gitignore", dir.to_str().unwrap()]);
    assert_eq!(code, 2);
    assert!(output.contains("unused-binding"), "{output}");
}

#[test]
fn parse_error_exit_1() {
    let dir = temp_dir("error");
    std::fs::write(dir.join("a.nix"), "{ a = ;").unwrap();
    let (code, _) = check(&["--no-gitignore", dir.to_str().unwrap()]);
    assert_eq!(code, 1);
}

#[test]
fn bad_options() {
    assert_eq!(check(&["--wat"]).0, 1);
    assert_eq!(check(&["-"]).0, 1);
    assert_eq!(check(&["--help"]).0, 0);
}
