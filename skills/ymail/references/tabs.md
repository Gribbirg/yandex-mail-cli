# Inbox tabs

- `list` reads available categories with `mail:tabs.read`.
- `messages` lists envelopes for `--tab-type`.
- `unread` lists only unread envelopes in that tab.

Both envelope operations use `mail:messages.read`. Choose `relevant`, `news` or `social`.

```sh
ymail tabs unread --tab-type news --limit 10 --json
```
