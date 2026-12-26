# Mail filters

- `list` reads rules with `mail:filters.read`. Resolve IDs and check precedence first.
- `create` adds a rule. `update` replaces the rule at `--filter-id`. Include `name`, `conditions` and `actions`.
- `enable` and `disable` toggle a rule by `--filter-id`.
- `delete` removes a rule by `--filter-id`.
- `order` replaces the priority order. Include every rule in `filter_ids`.
- `apply` runs one rule against existing mail. Preview the conditions and effects before requesting this bulk change.

Changes require `mail:filters.write`. The `apply` subcommand chooses the operation. The `--apply` flag authorizes its execution.

```sh
ymail filters list --json
ymail filters order --data '{"filter_ids":["7","4"]}' --dry-run
ymail filters apply --filter-id 7 --dry-run
```
