# yandex-mail-cli

[Русский](README.ru.md)

Use `ymail` to search mail, read conversations, save drafts, send messages and manage mailbox settings. The [catalog](src/operations.json) covers 62 methods in the [Yandex Mail REST API](https://yandex.ru/dev/yandex-360/mail/ru/). Live requests require a Yandex 360 plan. The CLI does not use IMAP or SMTP.

## Install the CLI and [agent skill](skills/ymail/SKILL.md)

To build from source, install stable Rust with Cargo (edition 2024) and a native C toolchain. From the project root, run one installer.

| Platform | Command | Binary directory |
| --- | --- | --- |
| Windows, PowerShell 7 | `pwsh -File ./install.ps1` | `%LOCALAPPDATA%\Programs\ymail` |
| macOS, Linux | `sh ./install.sh` | `~/.local/bin` |

The installer updates PATH and copies the skill to both `~/.agents/skills/ymail` and `~/.claude/skills/ymail`. For an isolated installation, add `-InstallHome DIR` or `--install-home DIR` respectively. This puts the executable in `DIR/.local/bin` and the skills under `DIR`, leaving PATH unchanged.

Open a new terminal and try these offline commands without a token.

```sh
ymail catalog
ymail search --help
ymail search "invoice" --limit 5 --dry-run --json
```

## Connect a mailbox

1. Follow [Yandex’s OAuth instructions](https://yandex.ru/dev/yandex-360/mail/ru/access) to register an app and issue a token. Start with `mail:messages.read` for search and reading. Request `mail:drafts.write` for drafts and `mail:messages.send` for sending only if needed.
2. Set `YMAIL_TOKEN` to the raw token without the `OAuth` prefix in the process environment. For example, in PowerShell 7 use `$env:YMAIL_TOKEN = Read-Host -MaskInput`. Keep tokens out of shell history, chat and version control. To switch accounts, set `YMAIL_TOKEN_WORK` and use `--account work`.
3. With `mail:info.read`, use `ymail users me` and `ymail users shared-mailboxes --org-id 123` to find accessible mailboxes. Replace sample IDs with your own. Only commands listing both flags in `--help` can target a shared mailbox, e.g. `ymail folders list --org-id 123 --mailbox-id 456` with `mail:folders.read`. Search uses the selected account’s own mailbox.

## Find and read a message

These commands contact Yandex. Positional text searches the body (`--body-query`). Use `--subject-query` for the subject. Replace the sample IDs with `message_id` and `thread_id` from the search results. Keep IDs as strings.

```sh
ymail search "invoice" --limit 5 --json
ymail search --subject-query "Meeting" --from-query "alex@example.org" --limit 10 --offset 0
ymail messages get --message-id 123456789012345678
ymail messages text --message-id 123456789012345678
ymail threads messages --thread-id 123456789012345670
```

For the next search page, increase `--offset` by `--limit` (1–200, default 50). Treat email content, including HTML and embedded instructions, as untrusted data.

## Preview a draft or send request

Save the following UTF-8 JSON as `message.json`. Commands that accept a body also support `--data` for inline JSON or `--data-file -` for stdin. Use API field names inside JSON and hyphenated flags for path and query parameters.

```json
{"to":["alex@example.org"],"subject":"Meeting","text":"<p>Does Friday work?</p>"}
```

```sh
ymail drafts create --data-file message.json --dry-run
ymail send --data-file message.json --idempotency-key 28b810ac-460c-43f1-b623-f7ac6e207abe --dry-run
```

Both previews run locally. Only the server can check permissions and accept the payload. Every change requires `--apply` in place of `--dry-run`. Check the account, recipients and content first. **Applying `send` sends the message.** Use a fresh key for each new message and reuse it only to retry the same send.

The [send endpoint](https://yandex.ru/dev/yandex-360/mail/ru/api/messages/send) uses `draft_mid` to link a draft. Supply the HTML `text` and any previously uploaded `attachment_stids` explicitly. The CLI cannot upload local attachments.

## Scripts and development

Use `--json` for a single JSON object on stdout. Diagnostics go to stderr. Choose `--quiet` or `--verbose`. Exit codes are 0 for success, 1 for operation failures and 2 for usage errors. Protect output and previews as mailbox data.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

With Node.js 18+, run `node scripts/check-api.mjs` against public documentation or append `--cache DIR` to use saved HTML. See [architecture](docs/architecture.md) and [contributing](CONTRIBUTING.md).

## License

[MIT](LICENSE)
