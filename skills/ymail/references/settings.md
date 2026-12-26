# Mailbox settings

- `get` reads the current configuration with `mail:settings.read`.
- `update` patches selected booleans with `mail:settings.write`. Supply only requested fields.

Check how the change affects mail clients, automatic deletion and signature handling before applying.

```sh
ymail settings get --json
ymail settings update --data '{"is_pop3_enabled":false}' --dry-run
```
