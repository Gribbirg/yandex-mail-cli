# Drafts

Both operations use `mail:drafts.write` and save server-side drafts. Keep the returned `mid` and attachment metadata for later edits.

- `create` saves a new draft.
- `update` uses `--draft-mid` to replace a draft. Include all intended recipients, text and attachments. Use `existing_attachments` with `mid` and `hid` to retain existing parts.

```sh
ymail drafts create --data '{"to":["alex@example.com"],"subject":"Agenda","text":"<p>Can we start at 10?</p>"}' --dry-run
```

Sending is a separate [send](../SKILL.md) operation. Supply the complete outgoing message even when linking a draft.
