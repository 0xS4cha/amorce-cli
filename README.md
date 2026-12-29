# amorce-cli

Your [Amorce](https://amorce.sacha-dev.me) list, from the terminal. Written in Rust.

```console
$ amorce
Places
   1  Finish the slides  10 min left
      → Open the file

Queue
   2  Call Lea  due 2027-01-01 14:30
   3  Bins  due 2027-01-05 · weekly:tuesday
```

## Install

It needs a Mac, Amorce 1.7 or later in the Applications folder, and [Rust](https://rustup.rs) to build it.

```bash
cargo install --path .
```

Then, once, in Amorce: **Settings › AI › Connect an AI**. This command goes through the same door as the AI apps.

## Use

| Command | What it does |
|---|---|
| `amorce` | the places, the queue, and what comes back later |
| `today`, `queue`, `later`, `done --days 30` | one part of the list |
| `search <text>`, `show <task>` | find a task, see everything about it |
| `add <title>…` | add tasks, with `--due`, `--repeat`, `--step`. `add -` reads one a line |
| `edit <task>` | change `--title`, `--due`, `--repeat`, `--step`, `--if`, `--then` |
| `place <task> --step "…"` | give it one of the three places |
| `back <task>`, `top <task>` | back to the queue, or first in it |
| `check <task> --next "…"` | check its step, and write the next one |
| `finish <task>` | finish the whole task |
| `start <task> --minutes 25`, `pause`, `resume` | a session |
| `completions zsh` | the completions of your shell |

- **`<task>`** is its number in the list, a piece of its title, or the start of its id. When several tasks match, nothing happens and it says which.
- **Dates:** `today`, `tomorrow`, `friday`, `+3`, `2027-01-15`, with a time if you want one: `"friday 14:30"`. `none` takes the date away.
- **Rhythms:** `daily`, `workdays`, `weekly:monday,thursday`, `monthly:15`, `none`.
- **`--json`** prints what Amorce answers, for scripts.

```bash
amorce add "Call Lea" --due "friday 14:30"
pbpaste | amorce add -
amorce done --days 1 --json | jq -r '.done[].title'
```

## What it cannot do

Delete a task, take a fourth place, or read what you wrote when closing the day. ⌘Z in Amorce takes each change to the list back.

## How it works

It starts `amorce-mcp`, the small program inside the app, and Amorce does the work. It never opens the file of the list, so nothing can be damaged,
and it needs no access to your disk. If Amorce is closed, it opens in the background. Nothing goes on the internet.
`AMORCE_MCP` gives another path to `amorce-mcp`.

An AI agent with a terminal can read [skills/amorce/SKILL.md](skills/amorce/SKILL.md). One that accepts MCP servers does not need this command.

```bash
cargo test
```

Inspired by [things3-cli](https://github.com/ossianhempel/things3-cli), without any of its code. [MIT](LICENSE).
