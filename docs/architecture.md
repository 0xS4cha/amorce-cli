# Architecture

```
amorce ──starts──▶ amorce-mcp ──asks──▶ Amorce ──▶ the list
        JSON, one message a line         (opened in the background if closed)
```

`amorce-mcp` is a small program inside `Amorce.app/Contents/Helpers`. It speaks the [Model Context Protocol](https://modelcontextprotocol.io) on its input and output,
so that AI apps can use the list. This command is one more client.

## Why not read the file

- The App Store version of Amorce keeps its list in a folder that macOS closes to other programs.
- Two programs writing the same file would lose changes.
- Amorce applies its own rules: three places, a first step before a place, one undo for each change, sync with the iPhone.

## Files

| File | What it does |
|---|---|
| `src/main.rs` | the commands, and what each one asks Amorce |
| `src/door.rs` | finds and starts `amorce-mcp`, sends one call, reads the answer |
| `src/list.rs` | the list as Amorce describes it, how to find a task, how it looks |
| `src/due.rs` | turns `friday 14:30` into `2027-01-01T14:30` |
| `skills/amorce/SKILL.md` | tells an AI agent with a terminal how to use the command |

## One command

1. `door::call` starts `amorce-mcp` and sends three messages: `initialize`, `notifications/initialized` and `tools/call`.
2. It closes the input, which tells the helper that nothing else comes, then reads until the answer to the call.
3. A command that names a task reads the list first, to turn the name into an id.

| Tool of Amorce | Used by |
|---|---|
| `read_list` | every command that shows or names a task |
| `add_tasks` | `add` |
| `edit_task` | `edit`, `check --next` |
| `move_task` | `place`, `back`, `top` |
| `finish` | `check`, `finish` |
| `focus` | `start`, `pause`, `resume` |

## Good to know

- **Titles are not trusted.** They can come from anywhere, so control codes are removed before printing: they could drive the terminal.
- **`add` stops at 50 tasks.** Amorce takes 50 in one call, and more calls would need more than one ⌘Z.
- **Amorce writes its messages for an AI.** `door.rs` rewrites the ones that name a tool argument.
- **`edit` sends only what you gave.** Amorce leaves the rest as it is.
