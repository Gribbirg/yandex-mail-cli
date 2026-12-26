# Trusted senders

- `list` reads trusted addresses with `mail:senders.read`.
- `add` trusts the address specified by `--email`.
- `remove` removes that address from the trusted list.

Both changes require `mail:senders.write`. Verify the exact sender address with the user's request before trusting it.

```sh
ymail whitelist remove --email alerts@example.org --dry-run
```
