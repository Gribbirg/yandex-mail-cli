# Account and organization

All three commands use `mail:info.read`.

- `me` returns email addresses, `domain_org_id` and `org_ids` for the selected account.
- `shared-mailboxes` lists accessible mailboxes for `--org-id`.
- `mail-lists` lists accessible distribution lists for `--org-id`.

For both lists, pass each returned `iteration_key` as `--iteration-key` until absent or empty. Page size is 1–100. Resolve the mailbox by `resource.email` and use `resource.id` with the same organization on compatible commands.

```sh
ymail --account work users me --json
ymail --account work users shared-mailboxes --org-id 12345 --limit 20 --json
ymail --account work folders list --org-id 12345 --mailbox-id 67890 --json
```
