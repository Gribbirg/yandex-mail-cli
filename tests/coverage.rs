use assert_cmd::Command;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const NONE: &str = "";
const MAILBOX: &str = "mailbox_id";
const PAGE: &str = "limit mailbox_id offset";
const DATED: &str = "limit mailbox_id max_received_at min_received_at offset";
const DIRECTORY: &str = "iteration_key limit";
const SEARCH: &str = "body_query folder_id from_query limit max_received_at min_received_at \
    offset recipients_query search_only_with_attachments subject_query";

// Keep expectations independent of the runtime catalog so a route swap fails the test.
#[rustfmt::skip]
const ROUTES: &[(&str, &str, &str, &str)] = &[
    ("autoreply delete", "DELETE", "autoreply", NONE),
    ("autoreply disable", "POST", "autoreply/disable", NONE),
    ("autoreply enable", "POST", "autoreply/enable", NONE),
    ("autoreply get", "GET", "autoreply", NONE),
    ("autoreply set", "PUT", "autoreply", NONE),
    ("blacklist add", "PUT", "filters/blacklist/{email}", NONE),
    ("blacklist list", "GET", "filters/blacklist", NONE),
    ("blacklist remove", "DELETE", "filters/blacklist/{email}", NONE),
    ("counters get", "GET", "counters", MAILBOX),
    ("drafts create", "POST", "drafts", NONE),
    ("drafts update", "PUT", "drafts/{draft_mid}", NONE),
    ("filters apply", "POST", "filters/{filter_id}/apply", NONE),
    ("filters create", "POST", "filters", NONE),
    ("filters delete", "DELETE", "filters/{filter_id}", NONE),
    ("filters disable", "POST", "filters/{filter_id}/disable", NONE),
    ("filters enable", "POST", "filters/{filter_id}/enable", NONE),
    ("filters list", "GET", "filters", NONE),
    ("filters order", "PUT", "filters/order", NONE),
    ("filters update", "PUT", "filters/{filter_id}", NONE),
    ("folders create", "POST", "folders", MAILBOX),
    ("folders delete", "DELETE", "folders/{folder_id}", MAILBOX),
    ("folders list", "GET", "folders", MAILBOX),
    ("folders messages", "GET", "folders/{folder_id}/envelopes", DATED),
    ("folders move", "POST", "folders/{folder_id}/move", MAILBOX),
    ("folders unread", "GET", "folders/{folder_id}/envelopes/unread", PAGE),
    ("folders update", "PUT", "folders/{folder_id}", MAILBOX),
    ("labels create", "POST", "labels", MAILBOX),
    ("labels delete", "DELETE", "labels/{label_id}", MAILBOX),
    ("labels list", "GET", "labels", MAILBOX),
    ("labels messages", "GET", "labels/{label_id}/envelopes", PAGE),
    ("labels update", "PUT", "labels/{label_id}", MAILBOX),
    ("messages add-labels", "POST", "messages/add-labels", MAILBOX),
    ("messages delete", "POST", "messages/delete", MAILBOX),
    ("messages get", "GET", "messages/{message_id}/envelope", MAILBOX),
    ("messages headers", "GET", "messages/{message_id}/headers", NONE),
    ("messages mark-not-spam", "POST", "messages/mark-not-spam", MAILBOX),
    ("messages mark-read", "POST", "messages/mark-read", MAILBOX),
    ("messages mark-spam", "POST", "messages/mark-spam", MAILBOX),
    ("messages mark-unread", "POST", "messages/mark-unread", MAILBOX),
    ("messages move", "POST", "messages/move", MAILBOX),
    ("messages purge", "POST", "messages/purge", MAILBOX),
    ("messages remove-labels", "POST", "messages/remove-labels", MAILBOX),
    ("messages source", "GET", "messages/{message_id}/source", MAILBOX),
    ("messages text", "GET", "messages/{message_id}/text-parts", NONE),
    ("messages unread", "GET", "envelopes/unread", PAGE),
    ("messages with-attachments", "GET", "envelopes/with-attaches", PAGE),
    ("search", "GET", "envelopes/search", SEARCH),
    ("send", "POST", "messages/send", NONE),
    ("settings get", "GET", "settings", NONE),
    ("settings update", "PATCH", "settings", NONE),
    ("signatures list", "GET", "signatures", NONE),
    ("signatures set", "PUT", "signatures", NONE),
    ("tabs list", "GET", "tabs", MAILBOX),
    ("tabs messages", "GET", "tabs/{tab_type}/envelopes", DATED),
    ("tabs unread", "GET", "tabs/{tab_type}/envelopes/unread", PAGE),
    ("threads messages", "GET", "threads/{thread_id}/envelopes", PAGE),
    ("users mail-lists", "GET", "organizations/{org_id}/mail-lists", DIRECTORY),
    ("users me", "GET", "user-info", NONE),
    ("users shared-mailboxes", "GET", "organizations/{org_id}/shared-mailboxes", DIRECTORY),
    ("whitelist add", "PUT", "filters/whitelist/{email}", NONE),
    ("whitelist list", "GET", "filters/whitelist", NONE),
    ("whitelist remove", "DELETE", "filters/whitelist/{email}", NONE),
];

const MID: &str = "123456789012345678";
const THREAD: &str = "987654321012345678";
const ORG: &str = "12345";
const KEY: &str = "9494877f-4e8d-4c03-9199-aee9693eab03";

fn sample(key: &str) -> &'static str {
    match key {
        "mailbox_id" => "1130000000000012",
        "org_id" => ORG,
        "message_id" => MID,
        "thread_id" => THREAD,
        "draft_mid" => "123456789012345679",
        "folder_id" => "100",
        "filter_id" => "7",
        "label_id" => "42",
        "email" => "sender+news@example.org",
        "tab_type" => "news",
        "limit" => "25",
        "offset" => "50",
        "iteration_key" => "page+2==",
        "min_received_at" => "2026-05-01T00:00:00+00:00",
        "max_received_at" => "2026-06-01T00:00:00+00:00",
        "from_query" => "sender@example.org",
        "recipients_query" => "team@example.org",
        "body_query" => "report & slides",
        "subject_query" => "Итоги мая",
        "search_only_with_attachments" => "true",
        _ => panic!("missing sample for {key}"),
    }
}

fn body(command: &str) -> Value {
    match command {
        "autoreply set" => json!({
            "autoreplies": [{"categories":["external"], "text":"Back on Monday."}],
            "started_at":"2027-01-01T00:00:00+00:00",
            "ended_at":"2027-01-04T00:00:00+00:00"
        }),
        "drafts create" | "drafts update" => json!({
            "to":["team@example.org"], "cc":["lead@example.org"], "bcc":["archive@example.org"],
            "from_mailbox":"writer@example.org", "from_name":"Alex",
            "subject":"Weekly report", "text":"<p>Draft</p>",
            "attachment_stids":["1.23.456"], "existing_attachments":[{"mid":MID,"hid":"1.2"}]
        }),
        "filters create" | "filters update" => json!({
            "name":"Reports", "apply_to":"all", "attachments":"all", "condition_logic":"and",
            "conditions":[{"field":"subject","operator":"contains","pattern":"Report"}],
            "actions":[{"type":"move","folder_id":"100"}], "is_final":true
        }),
        "filters order" => json!({"filter_ids":["7","9"]}),
        "folders create" | "folders update" => json!({"name":"Reports","parent_folder_id":"101"}),
        "folders move" => json!({"previous_folder_id":"102"}),
        "labels create" | "labels update" => json!({"name":"Review","color":"8176580"}),
        "messages add-labels" | "messages remove-labels" => {
            json!({"message_ids":[MID],"thread_ids":[THREAD],"label_ids":["42"]})
        }
        "messages mark-not-spam" => {
            json!({"message_ids":[MID],"thread_ids":[THREAD],"destination_folder_id":"1"})
        }
        "messages move" => {
            json!({"message_ids":[MID],"thread_ids":[THREAD],"destination_folder_id":"1","destination_tab_type":"news"})
        }
        "messages mark-read"
        | "messages mark-unread"
        | "messages mark-spam"
        | "messages delete"
        | "messages purge" => json!({"message_ids":[MID],"thread_ids":[THREAD]}),
        "send" => json!({
            "to":["team@example.org"], "cc":["lead@example.org"], "bcc":["archive@example.org"],
            "from_email":"writer@example.org", "from_name":"Alex",
            "subject":"Weekly report", "text":"<p>Attached.</p>",
            "draft_mid":sample("draft_mid"), "attachment_stids":["1.23.456"]
        }),
        "settings update" => json!({
            "is_cryptosign_sign_outgoing_enabled":false,
            "is_cryptosign_verify_incoming_enabled":true,
            "is_imap_autoexpunge_enabled":false,
            "is_imap_enabled":true, "is_pop3_enabled":false
        }),
        "signatures set" => json!({"items":[{
            "text":"Regards,\nAlex", "lang":"en", "is_default":true,
            "associated_emails":["writer@example.org"]
        }]}),
        _ => Value::Null,
    }
}

fn cli() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ymail"));
    cmd.env_remove("YMAIL_TOKEN")
        .env_remove("YMAIL_ORG_ID")
        .arg("--json");
    cmd
}

fn result(cmd: &mut Command) -> Value {
    let output = cmd.assert().success();
    serde_json::from_slice(&output.get_output().stdout).unwrap()
}

#[test]
fn catalog_matches_cases() {
    let catalog = result(cli().arg("catalog"));
    let operations = catalog["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 62);
    let commands = operations
        .iter()
        .map(|op| op["command"].as_str().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(commands.len(), ROUTES.len());
    assert_eq!(commands, ROUTES.iter().map(|row| row.0).collect());
}

#[test]
fn preview_every_route_and_require_apply_for_each_mutation() {
    for &(command, method, route, params) in ROUTES {
        let mut args: Vec<String> = command.split_whitespace().map(str::to_owned).collect();
        let mut path = format!("/v1/mail/{route}");
        let mut query = json!({});
        let mut headers = json!({});
        for segment in route.split('/') {
            if let Some(key) = segment.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                args.extend([format!("--{}", key.replace('_', "-")), sample(key).into()]);
                let encoded = sample(key).replace('+', "%2B").replace('@', "%40");
                path = path.replace(segment, &encoded);
            }
        }
        for key in params.split_whitespace() {
            args.extend([format!("--{}", key.replace('_', "-")), sample(key).into()]);
            query[key] = json!(sample(key));
            if key == "mailbox_id" {
                args.extend(["--org-id".into(), ORG.into()]);
                headers["X-Org-Id"] = json!(ORG);
            }
        }
        if command == "send" {
            args.extend(["--idempotency-key".into(), KEY.into()]);
            headers["Idempotency-Key"] = json!(KEY);
        }
        let payload = body(command);
        if !payload.is_null() {
            args.extend(["--data".into(), payload.to_string()]);
        }
        let preview = result(cli().arg("--dry-run").args(&args));
        assert_eq!(preview["method"], method, "{command}");
        assert_eq!(preview["path"], path, "{command}");
        assert_eq!(preview["query"], query, "{command}");
        assert_eq!(preview["headers"], headers, "{command}");
        assert_eq!(preview["body"], payload, "{command}");
        if method != "GET" {
            cli()
                .args(&args)
                .assert()
                .code(2)
                .stdout("")
                .stderr(predicates::str::contains("--apply"));
        }
    }
}
