use crate::{
    catalog::Operation,
    error::AppError::{self, Usage},
    payload,
};
use clap::ArgMatches;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, io};

const SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

pub(crate) struct Request {
    pub method: &'static str,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Value>,
}

fn validate(op: &Operation, key: &str, value: &str) -> Result<(), AppError> {
    let number = value.parse::<u64>().ok();
    let valid = match key {
        "org_id" | "offset" => number.is_some(),
        "limit" => number.is_some_and(|x| (1..=op.limit()).contains(&x)),
        _ => !value.trim().is_empty(),
    };
    if !valid || (op.path_keys().any(|k| k == key) && matches!(value, "." | "..")) {
        return Err(Usage(format!(
            "invalid --{} for {} (see --help)",
            key.replace('_', "-"),
            op.command
        )));
    }
    Ok(())
}

impl Request {
    pub fn prepare(op: &Operation, args: &ArgMatches, dry_run: bool) -> Result<Self, AppError> {
        if op.write && dry_run && args.get_flag("apply") {
            return Err(Usage("choose either --apply or --dry-run".into()));
        }
        if op.write && !dry_run && !args.get_flag("apply") {
            return Err(Usage(format!(
                "{} requires --apply to send changes or --dry-run to preview",
                op.command
            )));
        }
        let mut path = op.path.to_string();
        for key in op.path_keys() {
            let value = args.get_one::<String>(key).expect("required path argument");
            validate(op, key, value)?;
            let encoded = utf8_percent_encode(value, SEGMENT);
            path = path.replace(&format!("{{{key}}}"), &encoded.to_string());
        }
        let mut query = vec![];
        for &key in &op.query {
            let value = args.get_one::<String>(key).or_else(|| {
                if key == "body_query" {
                    args.get_one::<String>("text")
                } else {
                    None
                }
            });
            if let Some(value) = value {
                validate(op, key, value)?;
                query.push((key.to_owned(), value.clone()));
            }
        }
        let mut headers = vec![];
        if op.headers.contains(&"X-Org-Id")
            && let Some(org) = args.get_one::<String>("org_id")
        {
            headers.push(("X-Org-Id", org.clone()));
        }
        if op.headers.contains(&"Idempotency-Key") {
            let key = args
                .get_one::<String>("idempotency_key")
                .expect("required key");
            headers.push(("Idempotency-Key", key.clone()));
        }
        for (name, value) in &headers {
            if value.is_empty() || !value.bytes().all(|b| b.is_ascii_graphic()) {
                return Err(Usage(format!("invalid {name} header")));
            }
        }
        let body = if op.body.is_empty() {
            None
        } else {
            let data = read_body(args)?;
            payload::validate(op, &data)?;
            Some(data)
        };
        Ok(Self {
            method: op.method,
            path,
            query,
            headers,
            body,
        })
    }

    pub fn preview(&self, op: &Operation, account: Option<&str>) -> Value {
        let query: BTreeMap<_, _> = self.query.iter().map(|(key, value)| (key, value)).collect();
        let headers: BTreeMap<_, _> = self
            .headers
            .iter()
            .map(|(key, value)| (key, value))
            .collect();
        json!({"dry_run":true,"method":self.method,"path":self.path,"query":query,"body":self.body,
            "headers":headers,"scope":op.scope,"account":account})
    }
}

fn read_body(args: &ArgMatches) -> Result<Value, AppError> {
    let input = match args.get_one::<String>("data-file").map(String::as_str) {
        Some("-") => io::read_to_string(io::stdin().lock())?,
        Some(path) => fs::read_to_string(path)?,
        None => args
            .get_one::<String>("data")
            .expect("required JSON body")
            .clone(),
    };
    serde_json::from_str(input.trim_start_matches('\u{feff}')).map_err(|e| {
        Usage(format!(
            "invalid JSON body (line {}, column {})",
            e.line(),
            e.column()
        ))
    })
}
