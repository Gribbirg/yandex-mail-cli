use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Operation {
    pub command: &'static str,
    pub summary: &'static str,
    pub method: &'static str,
    pub path: &'static str,
    pub docs: &'static str,
    #[serde(default)]
    pub query: Vec<&'static str>,
    #[serde(default)]
    pub required_query: Vec<&'static str>,
    #[serde(default)]
    pub headers: Vec<&'static str>,
    #[serde(default)]
    pub required_headers: Vec<&'static str>,
    #[serde(default)]
    pub body: Vec<&'static str>,
    #[serde(default)]
    pub required_body: Vec<&'static str>,
    #[serde(default)]
    pub write: bool,
    pub scope: &'static str,
}

pub(crate) static OPERATIONS: LazyLock<Vec<Operation>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("operations.json"))
        .expect("invalid embedded operation catalog")
});

impl Operation {
    pub fn path_keys(&self) -> impl Iterator<Item = &'static str> {
        self.path
            .split('/')
            .filter_map(|s| s.strip_prefix('{')?.strip_suffix('}'))
    }

    pub fn limit(&self) -> u64 {
        if self.command.starts_with("users ") {
            100
        } else {
            200
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_get_skips_apply() {
        for op in OPERATIONS.iter() {
            assert_eq!(op.write, op.method != "GET", "{}", op.command);
        }
    }

    #[test]
    fn deletion_targets_match_the_command() {
        for (command, path) in [
            ("filters delete", "/v1/mail/filters/{filter_id}"),
            ("blacklist remove", "/v1/mail/filters/blacklist/{email}"),
            ("whitelist remove", "/v1/mail/filters/whitelist/{email}"),
        ] {
            let op = OPERATIONS.iter().find(|o| o.command == command).unwrap();
            assert_eq!((op.method, op.path), ("DELETE", path));
        }
    }
}
