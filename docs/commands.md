# Commands

`amorce --help` and `amorce <command> --help` say the same in the terminal.

## Read

| Command | What it shows |
|---|---|
| `amorce`, `amorce list` | the places, the queue, and what comes back later |
| `amorce today` | the three places. Also `places` |
| `amorce queue` | what waits |
| `amorce later` | the tasks that come back later |
| `amorce done --days 30` | what was finished, 7 days back unless you say, 365 at most. Also `logbook` |
| `amorce search <text>` | titles, steps and plans with this text, finished tasks of the last year included |
| `amorce show <task>` | everything about one task |

## Change

| Command | What it does |
|---|---|
| `amorce add <title>…` | adds a task for each title, 50 at most, with `--due` or `--repeat`, and `--step` |
| `amorce add -` | the same, with one title a line from the input |
| `amorce edit <task>` | changes `--title`, `--due`, `--repeat`, `--step`, `--if` (what could get in the way), `--then` (what you will do) |
| `amorce place <task> --step "…"` | gives it one of the three places. The step is needed when it has none |
| `amorce back <task>` | sends it back to the queue |
| `amorce top <task>` | puts it first in the queue |
| `amorce check <task> --next "…"` | checks its step, and writes the next one |
| `amorce finish <task>` | finishes the whole task |
| `amorce start <task> --minutes 25` | starts a session on a task that has a place, 1 to 180 minutes |
| `amorce pause`, `amorce resume` | the session |

⌘Z in Amorce takes each change to the list back. `check` with `--next` makes two changes.

## Which task

`<task>` is one of these, for a task that is not finished:

1. its number in `amorce`. Numbers move when the list does
2. the start of its id, 4 characters or more
3. its title, or a piece of it, in any case

When several tasks match, nothing changes and the command shows them with their numbers.

## Dates and rhythms

| Date | Meaning |
|---|---|
| `today`, `tomorrow` | |
| `friday`, `fri` | the next one, never today |
| `+3` | in three days |
| `2027-01-15` | that day |
| `"friday 14:30"`, `2027-01-15T14:30` | with a time |
| `none` | takes the date away, with `edit` |

Rhythms are `daily`, `workdays`, `weekly:monday,thursday`, `monthly:15`, and `none` with `edit`.

## JSON

`--json` prints what Amorce answers. A command that reads the list prints all of it, whatever part you asked for:

| Key | What it holds |
|---|---|
| `places`, `queue`, `coming_back_later`, `done` | tasks. `done` is empty except with `amorce done` |
| `free_places` | how many places are left |
| `session` | `id`, `is_break`, `is_paused`, `minutes_left`, when there is one |
| `now` | the time of the answer |

A task has `id`, `title` and `since`, and when they exist `step`, `steps_done`, `obstacle`, `plan`, `left_at`, `due`, `repeats` and `done_at`.
`amorce show <task> --json` prints one task. `search` has no JSON.

```bash
amorce done --days 1 --json | jq -r '.done[].title'
```

## Scripts

Problems go to the error output, with exit code 1, or 2 when the command itself is wrong. Colours stop when the output is not a terminal, or when `NO_COLOR` is set.
