mod catalog;
pub mod cli;
pub mod error;
mod output;
mod payload;
mod request;
mod transport;

use catalog::OPERATIONS;
use clap::ArgMatches;
use cli::Cli;
use error::AppError;
use request::Request;
use serde_json::json;
use std::io::Write;

pub fn run(args: Cli, matches: &ArgMatches, mut writer: impl Write) -> Result<(), AppError> {
    tracing::debug!(dry_run = args.dry_run, "running command");
    if let Some((op, params)) = cli::selection(matches) {
        let request = Request::prepare(op, params, args.dry_run)?;
        let token_var = match args.account.as_deref() {
            None => "YMAIL_TOKEN".to_string(),
            Some(name)
                if !name.is_empty()
                    && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') =>
            {
                format!("YMAIL_TOKEN_{}", name.to_ascii_uppercase())
            }
            Some(_) => {
                return Err(AppError::Usage(
                    "use only ASCII letters, digits and underscores for --account".into(),
                ));
            }
        };
        let value = if args.dry_run {
            request.preview(op, args.account.as_deref())
        } else {
            transport::send(&request, &token_var)?
        };
        output::write(writer, &value, args.json)?;
    } else if matches.subcommand_name() == Some("catalog") {
        if args.json {
            output::write(writer, &json!({"operations":&*OPERATIONS}), true)?;
        } else {
            for op in OPERATIONS.iter() {
                writeln!(
                    writer,
                    "{:<27} {:<6} {:<26} {}",
                    op.command, op.method, op.scope, op.path
                )?;
            }
        }
    } else {
        let version = env!("CARGO_PKG_VERSION");
        if args.json {
            output::write(
                writer,
                &json!({"name":"ymail","version":version,"dry_run":args.dry_run}),
                true,
            )?;
        } else {
            let prefix = if args.dry_run { "[dry-run] " } else { "" };
            writeln!(writer, "{prefix}ymail {version}")?;
        }
    }
    Ok(())
}
