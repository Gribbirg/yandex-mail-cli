use crate::catalog::{OPERATIONS, Operation};
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command, CommandFactory, Parser};

#[derive(Parser)]
#[command(
    name = "ymail",
    version,
    about,
    after_help = "Use YMAIL_TOKEN for live requests. Preview offline with --dry-run.\nExamples:\n  ymail search 'meeting' --limit 5 --json\n  ymail messages text --message-id 123 --dry-run\n  ymail catalog --json"
)]
pub struct Cli {
    /// Emit one compact JSON object.
    #[arg(long, global = true)]
    pub json: bool,
    /// Include diagnostics on stderr.
    #[arg(short, long, global = true, conflicts_with = "quiet")]
    pub verbose: bool,
    /// Suppress diagnostics while keeping results and errors.
    #[arg(short, long, global = true)]
    pub quiet: bool,
    /// Validate and preview the request locally, including any mail content.
    #[arg(long, global = true)]
    pub dry_run: bool,
    /// Use YMAIL_TOKEN_NAME (uppercase ASCII letters, digits and underscores).
    #[arg(long, global = true, value_name = "NAME")]
    pub account: Option<String>,
}

const GROUPS: &[(&str, &str)] = &[
    (
        "messages",
        "Read content and headers, find unread mail or change messages",
    ),
    ("threads", "Browse a conversation"),
    ("drafts", "Create and replace drafts"),
    ("folders", "Manage folders and browse their messages"),
    ("labels", "Manage labels and browse tagged mail"),
    ("tabs", "Browse categories"),
    ("counters", "Check new and unread counts"),
    ("filters", "Manage mail rules and their order"),
    ("blacklist", "Manage blocked senders"),
    ("whitelist", "Manage allowed senders"),
    ("autoreply", "Configure automatic replies"),
    ("signatures", "Manage sender signatures"),
    ("settings", "Inspect and update mailbox preferences"),
    (
        "users",
        "Inspect accounts, shared mailboxes and mailing lists",
    ),
];

pub fn command() -> Command {
    let mut root = Cli::command()
        .subcommand(Command::new("catalog").about("List REST commands, scopes and routes offline"));
    for op in OPERATIONS.iter().filter(|o| !o.command.contains(' ')) {
        root = root.subcommand(leaf(op.command, op));
    }
    for &(name, about) in GROUPS {
        let mut group = Command::new(name)
            .about(about)
            .subcommand_required(true)
            .arg_required_else_help(true);
        for op in OPERATIONS.iter() {
            if let Some((parent, child)) = op.command.split_once(' ')
                && parent == name
            {
                group = group.subcommand(leaf(child, op));
            }
        }
        root = root.subcommand(group);
    }
    root
}

fn leaf(name: &'static str, op: &Operation) -> Command {
    let mut cmd = Command::new(name).about(op.summary);
    let mut details = format!(
        "{} {}\nOAuth: {}\n{}",
        op.method, op.path, op.scope, op.docs
    );
    for key in op.path_keys().chain(op.query.iter().copied()) {
        let mut arg = Arg::new(key)
            .long(key.replace('_', "-"))
            .required(op.path_keys().any(|k| k == key) || op.required_query.contains(&key))
            .value_name(key.to_uppercase());
        arg = match key {
            "limit" => arg.help(format!("Page size, 1 to {}", op.limit())),
            "offset" => arg.help("Skip this many results, starting at 0"),
            "iteration_key" => arg.help("Continuation key from the previous page"),
            "tab_type" => arg.value_parser(["relevant", "news", "social"]),
            "search_only_with_attachments" => arg.value_parser(["true", "false"]),
            "min_received_at" => arg.help("Inclusive timestamp, e.g. 2026-01-01T00:00:00Z"),
            "max_received_at" => arg.help("Exclusive timestamp including time zone"),
            "body_query" => arg.help("Match the message body"),
            "recipients_query" => arg.help("Match To, Cc or Bcc"),
            "from_query" => arg.visible_alias("from").help("Match the From header"),
            "subject_query" => arg.visible_alias("subject").help("Match the subject"),
            "mailbox_id" => arg
                .requires("org_id")
                .help("Shared or delegated mailbox, requires --org-id"),
            _ => arg,
        };
        cmd = cmd.arg(arg);
    }
    if op.headers.contains(&"X-Org-Id") {
        cmd = cmd.arg(
            Arg::new("org_id")
                .long("org-id")
                .requires("mailbox_id")
                .help("Organization of the specified mailbox (X-Org-Id)"),
        );
    }
    if op.command == "search" {
        cmd = cmd.arg(
            Arg::new("text")
                .value_name("TEXT")
                .conflicts_with("body_query")
                .help("Shorthand for --body-query. All search conditions must match."),
        );
    }
    if op.headers.contains(&"Idempotency-Key") {
        cmd = cmd.arg(
            Arg::new("idempotency_key")
                .long("idempotency-key")
                .required(op.required_headers.contains(&"Idempotency-Key"))
                .help("Unique send key. Reuse only when retrying the same message."),
        );
    }
    if !op.body.is_empty() {
        cmd = cmd
            .arg(
                Arg::new("data")
                    .long("data")
                    .value_name("JSON")
                    .help("JSON request body"),
            )
            .arg(
                Arg::new("data-file")
                    .long("data-file")
                    .value_name("PATH")
                    .help("Read UTF-8 JSON from a file or - for stdin"),
            )
            .group(
                ArgGroup::new("payload")
                    .args(["data", "data-file"])
                    .required(true),
            );
        details.push_str(&format!("\nJSON fields: {}", op.body.join(", ")));
        if !op.required_body.is_empty() {
            details.push_str(&format!("\nRequired: {}", op.required_body.join(", ")));
        }
        if op.body.contains(&"message_ids") {
            details
                .push_str("\nSupply message_ids or thread_ids, each a list of 1 to 100 strings.");
        }
    }
    if op.write {
        cmd = cmd.arg(
            Arg::new("apply")
                .long("apply")
                .action(ArgAction::SetTrue)
                .conflicts_with("dry_run")
                .help("Send this change (required unless using --dry-run)"),
        );
    }
    match op.command {
        "send" => details.push_str("\nInclude at least one recipient in to, cc or bcc. Supply the HTML text and attachments even when using draft_mid."),
        "messages purge" => details.push_str("\nPermanent deletion. This cannot be undone."),
        "messages delete" => details.push_str("\nMessages already in Trash are permanently deleted."),
        "settings update" => details.push_str("\nInclude at least one boolean setting."),
        _ => {}
    }
    cmd.after_help(details)
}

pub(crate) fn selection(matches: &ArgMatches) -> Option<(&'static Operation, &ArgMatches)> {
    let (parent, sub) = matches.subcommand()?;
    if parent == "catalog" {
        return None;
    }
    let (name, args) = match sub.subcommand() {
        Some((child, args)) => (format!("{parent} {child}"), args),
        None => (parent.to_string(), sub),
    };
    Some((
        OPERATIONS
            .iter()
            .find(|op| op.command == name)
            .expect("catalog and parser disagree"),
        args,
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn clap_contract() {
        super::command().debug_assert();
    }
}
