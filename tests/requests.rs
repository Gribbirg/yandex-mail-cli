use assert_cmd::{Command, cargo::cargo_bin_cmd};
use predicates::prelude::*;
use serde_json::{Value, json};

fn offline() -> Command {
    let mut cmd = cargo_bin_cmd!("ymail");
    cmd.env_remove("YMAIL_TOKEN").args(["--dry-run", "--json"]);
    cmd
}

fn result(cmd: &mut Command) -> Value {
    let out = cmd.assert().success().stderr("");
    serde_json::from_slice(&out.get_output().stdout).unwrap()
}

#[test]
fn search_shortcuts_and_account() {
    let value = result(offline().args([
        "search",
        "Новое письмо",
        "--from",
        "a@example.org",
        "--account",
        "work",
    ]));
    assert_eq!(
        value["query"],
        json!({"body_query":"Новое письмо","from_query":"a@example.org"})
    );
    assert_eq!(value["account"], "work");
    assert_eq!(value["scope"], "mail:messages.read");
    assert_eq!(value["headers"], json!({}));
}

#[test]
fn malformed_or_ambiguous_requests_fail_offline() {
    for args in [
        &["search", "text", "--body-query", "other"][..],
        &["search", "--limit", "201"],
        &["search", "--offset", "-1"],
        &[
            "users",
            "shared-mailboxes",
            "--org-id",
            "2",
            "--limit",
            "101",
        ],
        &["folders", "list", "--mailbox-id", "1"],
        &["folders", "list", "--org-id", "1"],
        &["messages", "get", "--message-id", ".."],
        &["users", "me", "--account", "."],
        &["send", "--data", r#"{"to":["team@example.org"]}"#],
        &[
            "send",
            "--idempotency-key",
            "bad\nheader",
            "--data",
            r#"{"to":["team@example.org"]}"#,
        ],
        &["drafts", "create", "--data", "{}", "--apply"],
        &["drafts", "create", "--data", "{}", "--data-file", "-"],
        &["drafts", "create", "--data", "[]"],
        &["messages", "purge", "--data", r#"{"message_ids":[]}"#],
    ] {
        offline().args(args).assert().code(2).stdout("");
    }
}

#[test]
fn account_never_falls_back_to_the_default_token() {
    cargo_bin_cmd!("ymail")
        .env_remove("YMAIL_TOKEN")
        .env_remove("YMAIL_TOKEN_TEST")
        .args(["users", "me", "--account", "test"])
        .assert()
        .code(1)
        .stdout("")
        .stderr(predicate::str::contains("YMAIL_TOKEN_TEST"));
}

#[test]
fn file_and_stdin_accept_utf8_without_writing_anything() {
    let dir = tempfile::tempdir().unwrap();
    let data = r#"{"subject":"Проверка","text":"<p>Привет</p>"}"#;
    let path = dir.path().join("draft.json");
    std::fs::write(&path, format!("\u{feff}{data}")).unwrap();
    let args = ["drafts", "create", "--data-file"];
    let file = result(
        offline()
            .current_dir(dir.path())
            .args(args)
            .arg("draft.json"),
    );
    let stdin = result(
        offline()
            .current_dir(dir.path())
            .args(args)
            .arg("-")
            .write_stdin(data),
    );
    assert_eq!(file, stdin);
    assert_eq!(file["body"]["subject"], "Проверка");
    assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    offline()
        .current_dir(dir.path())
        .args(args)
        .arg("-")
        .write_stdin("private")
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains("private").not());
}

#[test]
fn preview_does_not_log_credentials_or_mail() {
    let out = offline()
        .env("YMAIL_TOKEN", "private-token")
        .args(["--verbose", "search", "private-search"])
        .assert()
        .success();
    let err = String::from_utf8_lossy(&out.get_output().stderr);
    assert!(!err.contains("private"));
    assert!(!String::from_utf8_lossy(&out.get_output().stdout).contains("private-token"));
}
