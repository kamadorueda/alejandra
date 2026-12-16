use std::path::Path;
use std::path::PathBuf;

use alejandra::config::Config;
use alejandra::format::Status;
use pretty_assertions::assert_eq;

/// A directory in the temporary directory, removed when dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let path = std::env::temp_dir()
            .join(format!("alejandra-in-fs-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }

    fn file(&self, name: &str, content: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, content).unwrap();
        path.to_str().unwrap().to_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn changed(status: Status) -> bool {
    match status {
        Status::Changed(changed) => changed,
        Status::Error(error) => panic!("unexpected error: {error}"),
    }
}

fn error(status: Status) -> String {
    match status {
        Status::Error(error) => error,
        Status::Changed(changed) => {
            panic!("unexpected success (changed: {changed})")
        }
    }
}

#[test]
fn check_reports_but_does_not_write() {
    let dir = TempDir::new("check");
    let path = dir.file("a.nix", "[\t1 ]");

    assert!(changed(alejandra::format::in_fs(
        path.clone(),
        Config::default(),
        false
    )));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "[\t1 ]");
}

#[test]
fn check_of_formatted_code_changes_nothing() {
    let dir = TempDir::new("check-formatted");
    let path = dir.file("a.nix", "[1]\n");

    assert!(!changed(alejandra::format::in_fs(
        path.clone(),
        Config::default(),
        false
    )));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "[1]\n");
}

#[test]
fn in_place_writes_the_formatted_code() {
    let dir = TempDir::new("in-place");
    let path = dir.file("a.nix", "{a=1;\tb=2;}");

    assert!(changed(alejandra::format::in_fs(
        path.clone(),
        Config::default(),
        true
    )));
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "{\n  a = 1;\n  b = 2;\n}\n"
    );

    // The second time there is nothing left to do
    assert!(!changed(alejandra::format::in_fs(
        path.clone(),
        Config::default(),
        true
    )));
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "{\n  a = 1;\n  b = 2;\n}\n"
    );
}

#[test]
fn in_place_uses_the_config() {
    let dir = TempDir::new("config");
    let path = dir.file("a.nix", "{a = 1;}\n");

    let mut config = Config::default();
    config.space_around_brackets = true;
    assert!(changed(alejandra::format::in_fs(path.clone(), config, true)));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ a = 1; }\n");

    let config = Config::default();
    assert!(changed(alejandra::format::in_fs(path.clone(), config, true)));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{a = 1;}\n");
}

#[test]
fn in_place_does_not_touch_a_file_with_syntax_errors() {
    let dir = TempDir::new("syntax-error");
    let path = dir.file("a.nix", "{ a = 1");

    let message =
        error(alejandra::format::in_fs(path.clone(), Config::default(), true));

    assert!(message.contains("end of file"), "{message}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ a = 1");
}

#[test]
fn a_missing_file_is_an_error() {
    let dir = TempDir::new("missing");
    let path = dir.0.join("missing.nix").to_str().unwrap().to_owned();

    for in_place in [false, true] {
        let message = error(alejandra::format::in_fs(
            path.clone(),
            Config::default(),
            in_place,
        ));

        assert!(message.contains("No such file"), "{message}");
    }
}

#[test]
fn a_directory_is_an_error() {
    let dir = TempDir::new("directory");
    let path = dir.0.to_str().unwrap().to_owned();

    let message =
        error(alejandra::format::in_fs(path, Config::default(), true));

    assert!(message.contains("directory"), "{message}");
}

#[test]
fn a_file_that_is_not_utf8_is_an_error() {
    let dir = TempDir::new("not-utf8");
    let path = dir.0.join("a.nix");
    std::fs::write(&path, [b'[', 0xff, 0xfe, b']']).unwrap();

    let message = error(alejandra::format::in_fs(
        path.to_str().unwrap().to_owned(),
        Config::default(),
        true,
    ));

    assert!(message.contains("UTF-8"), "{message}");
}

#[test]
fn a_file_that_cannot_be_written_is_an_error() {
    let dir = TempDir::new("read-only");
    let path = dir.file("a.nix", "[\t1 ]");

    let mut permissions = std::fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&path, permissions).unwrap();

    // Some users (root) can write to read-only files: nothing to test there
    if std::fs::OpenOptions::new().write(true).open(&path).is_ok() {
        return;
    }

    let message =
        error(alejandra::format::in_fs(path.clone(), Config::default(), true));

    assert!(message.contains("Permission denied"), "{message}");
    assert_eq!(std::fs::read_to_string(Path::new(&path)).unwrap(), "[\t1 ]");
}
