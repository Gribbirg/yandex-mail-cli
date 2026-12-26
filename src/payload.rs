use crate::{catalog::Operation, error::AppError};
use serde_json::Value;
use std::collections::HashSet;

pub(crate) fn validate(op: &Operation, value: &Value) -> Result<(), AppError> {
    let invalid = |reason: &str| AppError::Usage(format!("{} JSON body: {reason}", op.command));
    let body = value
        .as_object()
        .ok_or_else(|| invalid("expected an object"))?;
    for key in &op.required_body {
        if !body.contains_key(*key) {
            return Err(invalid(&format!("missing required field {key}")));
        }
    }
    for (key, field) in body {
        // Unknown keys can contain private data too. Only echo catalog names.
        if !op.body.contains(&key.as_str()) {
            return Err(invalid(&format!(
                "unknown field. Allowed fields: {}",
                op.body.join(", ")
            )));
        }
        if let Some(expected) = field_error(key, field) {
            return Err(invalid(&format!("{key} must be {expected}")));
        }
    }
    if op.body.contains(&"message_ids")
        && !body.contains_key("message_ids")
        && !body.contains_key("thread_ids")
    {
        return Err(invalid("provide message_ids or thread_ids"));
    }
    if op.command == "send"
        && !["to", "cc", "bcc"].iter().any(|key| {
            value[*key]
                .as_array()
                .is_some_and(|items| items.iter().any(nonblank))
        })
    {
        return Err(invalid("provide at least one recipient in to, cc or bcc"));
    }
    if op.command == "settings update" && body.is_empty() {
        return Err(invalid("provide at least one setting"));
    }
    Ok(())
}

fn nonblank(value: &Value) -> bool {
    value.as_str().is_some_and(|s| !s.trim().is_empty())
}

fn strings(value: &Value) -> bool {
    value
        .as_array()
        .is_some_and(|items| items.iter().all(Value::is_string))
}

fn action(value: &Value) -> bool {
    match value["type"].as_str() {
        Some("move") => nonblank(&value["folder_id"]),
        Some("add_label") => nonblank(&value["label_id"]),
        Some("reply") => value["text"].is_string(),
        Some("delete" | "mark_read" | "mark_unread") => true,
        _ => false,
    }
}

fn signature(value: &Value) -> bool {
    value["text"].is_string()
        && value.get("lang").is_none_or(Value::is_string)
        && value.get("is_default").is_none_or(Value::is_boolean)
        && value.get("associated_emails").is_none_or(strings)
}

fn autoreply(value: &Value) -> bool {
    value["text"]
        .as_str()
        .is_some_and(|s| (1..=40000).contains(&s.chars().count()))
        && value["categories"].as_array().is_some_and(|items| {
            (1..=2).contains(&items.len())
                && items
                    .iter()
                    .all(|v| matches!(v.as_str(), Some("internal" | "external")))
        })
}

fn field_error(key: &str, value: &Value) -> Option<&'static str> {
    let array = value.as_array();
    let (valid, expected) = match key {
        "message_ids" | "thread_ids" => (
            array.is_some_and(|a| (1..=100).contains(&a.len()) && a.iter().all(nonblank)),
            "an array of 1 to 100 string IDs",
        ),
        "label_ids" => (
            array.is_some_and(|a| a.len() <= 100 && a.iter().all(nonblank)),
            "an array of up to 100 string IDs",
        ),
        "filter_ids" => (
            array.is_some_and(|a| {
                let mut seen = HashSet::new();
                !a.is_empty()
                    && a.iter()
                        .all(|item| nonblank(item) && seen.insert(item.as_str()))
            }),
            "a nonempty array of unique string IDs",
        ),
        "to" | "cc" | "bcc" | "attachment_stids" => (strings(value), "an array of strings"),
        "existing_attachments" => (
            array.is_some_and(|a| {
                a.iter()
                    .all(|item| nonblank(&item["mid"]) && nonblank(&item["hid"]))
            }),
            "an array of objects with string mid and hid",
        ),
        "actions" => (
            array.is_some_and(|a| !a.is_empty() && a.iter().all(action)),
            "a nonempty array of filter actions with their required fields",
        ),
        "conditions" => (
            array.is_some_and(|a| {
                !a.is_empty()
                    && a.iter().all(|item| {
                        nonblank(&item["field"])
                            && nonblank(&item["operator"])
                            && item["pattern"].as_str().is_some_and(|s| !s.is_empty())
                    })
            }),
            "a nonempty array of objects with string field, operator and pattern",
        ),
        "items" => (
            array.is_some_and(|a| a.iter().all(signature)),
            "an array of signatures with text",
        ),
        "autoreplies" => (
            array.is_some_and(|a| (1..=2).contains(&a.len()) && a.iter().all(autoreply)),
            "an array of 1 or 2 objects with text and categories (internal or external)",
        ),
        _ if key.starts_with("is_") => (value.is_boolean(), "a boolean"),
        _ => (value.is_string(), "a string"),
    };
    (!valid).then_some(expected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::OPERATIONS;
    use serde_json::json;

    fn check(command: &str, value: Value) -> Result<(), AppError> {
        let op = OPERATIONS.iter().find(|op| op.command == command).unwrap();
        validate(op, &value)
    }

    #[test]
    fn validates_targets_and_limits() {
        let cmd = "messages delete";
        assert!(check(cmd, json!({})).is_err());
        assert!(check(cmd, json!({"message_ids": []})).is_err());
        assert!(check(cmd, json!({"thread_ids": [1]})).is_err());
        assert!(check(cmd, json!({"message_ids": vec!["1"; 101]})).is_err());
        check(cmd, json!({"thread_ids": ["1"], "message_ids": ["2"]})).unwrap();
        check(
            "messages remove-labels",
            json!({"label_ids": [], "thread_ids": ["1"]}),
        )
        .unwrap();
    }

    #[test]
    fn send_needs_a_recipient_but_drafts_can_clear_lists() {
        assert!(check("send", json!({"to": [], "cc": [" "]})).is_err());
        check("send", json!({"to": [], "bcc": ["a@example.org"]})).unwrap();
        check(
            "drafts update",
            json!({"to": [], "existing_attachments": []}),
        )
        .unwrap();
        assert!(
            check(
                "drafts create",
                json!({"existing_attachments": [{"hid": "1"}]})
            )
            .is_err()
        );
    }

    #[test]
    fn distinguishes_missing_values_from_false_or_empty_lists() {
        assert!(check("labels create", json!({"name": "new"})).is_err());
        assert!(check("settings update", json!({})).is_err());
        assert!(check("settings update", json!({"is_pop3_enabled": "false"})).is_err());
        check("settings update", json!({"is_pop3_enabled": false})).unwrap();
        check("signatures set", json!({"items": []})).unwrap();
        assert!(check("autoreply set", json!({"autoreplies": []})).is_err());
        assert!(check("filters order", json!({"filter_ids": ["1", "1"]})).is_err());
    }

    #[test]
    fn never_echoes_user_content_on_errors() {
        for body in [
            json!({"private": "private"}),
            json!({"to": "private"}),
            json!(["private"]),
        ] {
            let err = check("send", body).unwrap_err();
            assert!(matches!(err, AppError::Usage(_)));
            assert!(!err.to_string().contains("private"));
        }
    }
}
