# Writing a plugin

A plugin is a program SelixyYap starts and talks to over its standard input
and output. It can be written in any language. This is contract version 1
(`crates/common/plugins/src/contract`).

## Describing it

Put a file named `<program>.plugin.json` beside the program, in
`<data folder>/plugins/` or in a folder of it. `<program>` is the program's
file name, without `.exe` on Windows.

```json
{
  "contract": 1,
  "id": "my-words",
  "name": "My words",
  "description": "One sentence on what it does.",
  "capabilities": ["words", "learn"]
}
```

| Field | Rule |
| --- | --- |
| `contract` | `1`. |
| `id` | `a-z`, `0-9`, `-`; 64 at most. When two files give the same, the first found counts. |
| `name` | Not empty. Shown as written. |
| `description` | Optional. Shown as written. |
| `capabilities` | At least one of the capabilities below. |

SelixyYap knows no plugin otherwise: without this file a program is neither
listed nor started, even if an earlier version had added it. It then shows
under Settings, Plugins, Available. A ZIP holding the file and
the program side by side can be imported from the same page.

## Starting and stopping

- Arguments: `--data <folder>`. The folder is
  `<data folder>/plugins/<id>/` (`<id>.data/` when the program itself sits at
  that path); it is also the working directory. Keep everything you write
  there.
- Environment: emptied. Only `LANG`, `LC_ALL`, `LC_CTYPE`, `SystemRoot`,
  `TEMP`, `TMP` pass when set, and `LD_LIBRARY_PATH` starts with the
  program's folder.
- Standard error is discarded.
- A plugin runs only while it is added and switched on, and is started by the
  first thing that needs it.
- Exit when standard input closes. SelixyYap may also kill the process.

## Messages

One JSON object per line, in UTF-8, each way. A request has `id` and `op`.
Answer with the same `id` and `"ok": true`, or
`{"id": 7, "ok": false, "error": "why"}`. Ignore fields you don't know. An
answer carrying another `id`, or none, is not read.

### Greeting

```
→ {"id":1,"op":"hello","contract":1}
← {"id":1,"ok":true,"protocol":1,"capabilities":["words"]}
```

`protocol` is the contract version you speak. `capabilities` may be left
out; when given it must hold what SelixyYap wants from you.

### Cancelling

```
→ {"id":5,"op":"cancel","request":4}
```

SelixyYap has stopped waiting for request 4. Drop that work if you can. No
answer is read.

## What a plugin brings to the window

The capabilities in the description file are all a plugin can add. Each one
is a generic extension point: SelixyYap draws it, the plugin only exchanges
messages.

| Capability | In the window | Sent to the plugin |
| --- | --- | --- |
| `words` | Proposals over the text being written. | `suggest` |
| `learn` | Nothing. | `learn`, with each message sent. |
| `emojis` | Its emoji, drawn as pictures in text. | `emojis` |

A plugin is never sent the messages of a capability it did not declare.

## Capability `words`

Completion while typing. Positions are byte offsets in `text`.

```
→ {"id":2,"op":"suggest","text":"bonj","cursor":4,"languages":["fr"],"language":null}
← {"id":2,"ok":true,"range":[0,4],"words":["bonjour","bonne","bonsoir"]}
```

`range` is what the chosen word replaces; it is empty to propose the next
word. `language` is the one the person forced, or `null`. Answer `suggest`
quickly: SelixyYap stops waiting (250 ms, 3 s for the first).

## Capability `learn`

```
→ {"id":3,"op":"learn","text":"the message just sent"}
← {"id":3,"ok":true}
```

Declare it only if the plugin learns from what is written. Commands and edits
are not sent.

## Capability `emojis`

Emoji of its own, beside Discord's. SelixyYap asks for the whole list when it
starts and when the plugins change, then stops the program: no text is ever
sent to it.

```
→ {"id":2,"op":"emojis"}
← {"id":2,"ok":true,"emojis":[{"code":":kappa:","file":"kappa.png"}]}
```

| Field | Rule |
| --- | --- |
| `code` | The text drawn as the emoji, 2 to 64 bytes. The longest code wins. |
| `file` | A PNG inside the `--data` folder, as a relative path without `..`. |

5000 entries at most are kept. Unicode emoji and Discord's `<:name:id>` come
first: a code cannot take them over. Wherever the window writes text, the code
shows as the picture, except in monospaced text (code). The text itself is
unchanged: what is sent stays what was typed.

Inside SelixyYap the extension point is `EmojiSource`
(`crates/gpui/constants/src/emoji/source`): it names the stretches of a text
that are its emoji and what draws each. `ListedEmojis` is the one a plugin's
list fills; its tests use a stand-in source.

## What a plugin can see

A plugin is given no token, password or session: only what its capability
needs: for `words` the text being written, for `learn` the messages sent,
including those of encrypted conversations.

This is not a sandbox. A plugin is an ordinary program running with your
rights, so it can open your files and reach the network. Only add a plugin
you trust.

## A minimal example

`echo-words`, with `echo-words.plugin.json` beside it:

```python
#!/usr/bin/env python3
import json
import sys

for line in sys.stdin:
    request = json.loads(line)
    answer = {"id": request["id"], "ok": True}
    if request["op"] == "hello":
        answer["protocol"] = 1
    elif request["op"] == "suggest":
        answer["range"] = [request["cursor"], request["cursor"]]
        answer["words"] = ["hello"]
    print(json.dumps(answer), flush=True)
```

The environment is emptied, `PATH` included, so `env` looks for `python3` in
the system's default folders. Where it is elsewhere, write its full path on
the first line.
