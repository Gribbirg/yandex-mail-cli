# How ymail builds a request

[The operation catalog](../src/operations.json) ships inside the binary. Each entry connects
a command to an HTTP method, route, parameters and a Yandex reference page.
This lets `ymail catalog`, help and previews work offline.

1. [The CLI](../src/cli.rs) builds a clap command tree from the catalog. Path and query
   parameters use kebab-case flags. JSON bodies retain Yandex field names so nested
   objects can follow the API examples directly.
2. [Request preparation](../src/request.rs) maps the arguments and optional JSON input
   to one operation. Dry runs stop before authentication and network I/O.
   A live mutation requires `--apply`. Sending also requires a caller-supplied key
   so a retry can reuse the same value.
3. For live calls, the selected account determines the OAuth environment variable.
   The organization and mailbox IDs identify the target of delegated access.
   The blocking reqwest client uses rustls for HTTPS.
4. Results go to stdout and diagnostics to stderr. Callers handle pagination,
   retries and decisions about whether to apply a change.

## Maintaining coverage

Compare the catalog with the [API reference](https://yandex.ru/dev/yandex-360/mail/ru/)
using [the checker](../scripts/check-api.mjs). Update the catalog and add tests for
any special validation, headers or response handling. Review the [skill](../skills/ymail/SKILL.md)
and [usage examples](../README.md) when commands change. Keep live credentials and
mail out of test fixtures. Offline checks cannot establish access to a mailbox.

Record design trade-offs in the [decision log](decisions/README.md).
