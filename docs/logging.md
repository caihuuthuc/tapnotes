# App logs

App events go to `logs/app.<date>.log`, one per line. Everything after `id=<number>, ` parses as JSON when wrapped in brackets.

```text
ts=<local time>, LEVEL, tag=<tag>, id=<number>, "message", <P1 or {"key":value}>, ...
```

Find `tag=PAY, id=12` in source by searching for `PAY, 12`. A line with `target` comes from a library.

Use `applog!(level, AREA, 1, "message", P1(value), P2("key", value))`. Use uppercase letters, digits and underscores for the tag, and a positive integer for the ID. Give each call site its own tag and ID pair. Desktop and Cheatsheet check uniqueness with `applog::assert_unique_ids`.
