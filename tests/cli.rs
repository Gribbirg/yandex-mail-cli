use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;
use serde_json::json;

const BIN: &str = "ymail";
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[test]
fn version_uses_the_installed_command_name() {
    cargo_bin_cmd!("ymail")
        .arg("--version")
        .assert()
        .success()
        .stdout(format!("{BIN} {VERSION}\n"));
}

#[test]
fn debug_output_stays_out_of_json() {
    let result = cargo_bin_cmd!("ymail")
        .args(["--json", "--verbose"])
        .assert()
        .success()
        .stderr(predicate::str::contains("running command"));
    let value: serde_json::Value = serde_json::from_slice(&result.get_output().stdout).unwrap();
    assert_eq!(
        value,
        json!({
            "name": "ymail",
            "version": env!("CARGO_PKG_VERSION"),
            "dry_run": false
        })
    );
}

#[test]
fn quiet_preview_leaves_the_directory_empty() {
    let dir = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("ymail")
        .current_dir(dir.path())
        .args(["--quiet", "--dry-run"])
        .assert()
        .success()
        .stdout(format!("[dry-run] {BIN} {VERSION}\n"))
        .stderr("");
    assert!(dir.path().read_dir().unwrap().next().is_none());
}

#[test]
fn incompatible_flags_are_usage_errors() {
    cargo_bin_cmd!("ymail")
        .args(["--quiet", "--verbose"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains("--verbose"));
}
