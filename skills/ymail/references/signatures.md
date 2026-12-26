# Sender signatures

- `list` reads all signatures with `mail:signatures.read`.
- `set` replaces the complete `items` array with `mail:signatures.write`.

Start with the existing list. Preserve unrelated signatures, associated addresses, languages and default selections.

```sh
ymail signatures list --json
ymail signatures set --data '{"items":[{"text":"Regards, Alex","lang":"en","associated_emails":[],"is_default":true}]}' --dry-run
```
