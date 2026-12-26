# Automatic replies

- `get` reads the template and schedule with `mail:autoreply.read`.
- `set` saves `autoreplies` and optional `started_at` and `ended_at` timestamps. Check audience and time zone.
- `enable` activates replies. Confirm the text is appropriate for external recipients.
- `disable` stops replies while retaining the template.
- `delete` removes the template.

Changes require `mail:autoreply.write`.

```sh
ymail autoreply get --json
ymail autoreply set --data '{"autoreplies":[{"text":"I am away until Monday.","categories":["external"]}]}' --dry-run
```
