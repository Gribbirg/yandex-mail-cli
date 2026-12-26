# Conversations

`messages` lists envelopes for `--thread-id` with `mail:messages.read`. Copy `thread_id` from a search result. Page through the conversation before summarizing it. Use [messages text](messages.md) for each body needed.

```sh
ymail threads messages --thread-id 123456789012345678 --limit 50 --offset 0 --json
```
