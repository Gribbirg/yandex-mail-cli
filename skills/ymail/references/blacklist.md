# Blocked senders

- `list` reads blocked addresses with `mail:senders.read`.
- `add` blocks the address specified by `--email`.
- `remove` removes that address from the blocklist.

Both changes require `mail:senders.write`. Verify the exact sender address first.

```sh
ymail blacklist add --email offers@example.com --dry-run
```
