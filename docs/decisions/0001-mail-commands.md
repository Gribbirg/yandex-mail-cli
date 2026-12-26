# Generate one CLI command per documented Mail operation

Accepted on 2026-12-26.

The [Yandex Mail REST reference](https://yandex.ru/dev/yandex-360/mail/ru/) describes 62 operations with overlapping flags and distinct OAuth permissions. We want agents to inspect requests without a token and to distinguish reads from changes.

A separate hand-written parser for each operation duplicates parameter definitions. A generic HTTP command would make it hard to discover permissions and guard changes consistently. Instead we embed a [catalog](../../src/operations.json) in the executable and derive help, parameters and request routing from it. Commands take nested JSON through one input source. For each change callers choose an offline preview or explicit execution. Sending requires a caller-owned idempotency key so the same key survives a process restart.

Maintainers compare the catalog with the public reference and test the command-to-route mapping independently. Changes to nested schemas also need a review of payload validation and the skill. Only a live authorized call can verify mailbox permissions.
