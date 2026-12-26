# Labels

- `list` reads label definitions with `mail:labels.read`.
- `messages` lists envelopes with `--label-id` using `mail:messages.read`.
- `create` defines a label. `update` changes the label identified by `--label-id`.
- `delete` removes a label from the mailbox. To untag selected messages, use [messages remove-labels](messages.md).

Definition changes use `mail:labels.write`. Pass colors as decimal strings.

```sh
ymail labels messages --label-id 42 --limit 10 --json
ymail labels create --data '{"name":"Review","color":"8176580"}' --dry-run
```
