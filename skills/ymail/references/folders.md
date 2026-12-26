# Folders

- `list` reads the folder hierarchy with `mail:folders.read`. Resolve the target by name and parent first.
- `messages` lists envelopes in `--folder-id`. `unread` limits the list to unread mail. Both use `mail:messages.read`.
- `create` adds a named folder, optionally under `parent_folder_id`.
- `update` sets both `name` and `parent_folder_id` for `--folder-id`.
- `move` reorders the folder after `previous_folder_id`. To move mail, use [messages move](messages.md).
- `delete` removes the folder and all its contents. Check its contents and children before applying.

Folder changes use `mail:folders.write`.

```sh
ymail folders list --json
ymail folders unread --folder-id 100 --limit 10 --json
ymail folders create --data '{"name":"Projects","parent_folder_id":"101"}' --dry-run
```
