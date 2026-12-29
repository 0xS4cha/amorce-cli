# amorce-cli

Your [Amorce](https://amorce.sacha-dev.me) list, from the terminal.

<p align="center"><img src="docs/screenshots/list.png" width="620" alt="The amorce command shows two tasks in place with their next step, three in the queue and one that comes back later"></p>

Amorce is a to-do list for Mac and iPhone with only three tasks in progress. This command reads the list, adds tasks and moves them.
The app does the work, so its rules hold and ⌘Z takes changes back.

> Amorce is not in the shop yet. Its [website](https://amorce.sacha-dev.me) can tell you when it is out.

## Features

- **See the list:** the places, the queue, what comes back, what is done, and a search.
- **Add fast:** several tasks at once, or one a line from another command.
- **Dates as you say them:** `friday 14:30`, `tomorrow`, `+3`.
- **Name a task by a piece of its title.** When several match, nothing changes.
- **Scripts:** `--json`, exit codes, completions for your shell.
- **Private:** it talks to the app on your Mac, and nothing goes on the internet.

It cannot delete a task, take a fourth place, or read what you wrote when closing the day.

## Quick start

It needs a Mac and Amorce 1.7 or later.

```bash
brew install 0xs4cha/amorce/amorce-cli
```

Turn on **Settings › AI › Connect an AI** in Amorce, once. Then:

```bash
amorce
amorce add "Call Zoe" --due "friday 14:30"
amorce place zoe --step "Find the number"
amorce check zoe --next "Call"
pbpaste | amorce add -
```

## Documentation

- [Getting started](docs/getting-started.md): install, completions, trying it safely
- [Commands](docs/commands.md): all of them, with dates, rhythms and JSON
- [Architecture](docs/architecture.md): how it talks to Amorce
- [Releasing](docs/releasing.md): publishing a version

An AI agent with a terminal can read [skills/amorce/SKILL.md](skills/amorce/SKILL.md). One that accepts MCP servers does not need this command.

## Built with

Rust, [clap](https://github.com/clap-rs/clap), [serde](https://serde.rs) and [chrono](https://github.com/chronotope/chrono).
Inspired by [things3-cli](https://github.com/ossianhempel/things3-cli), without any of its code.

## Contributing

Bug reports, ideas and pull requests are welcome: read [CONTRIBUTING](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
Report a security problem privately, as described in [SECURITY](SECURITY.md).

## License

[MIT](LICENSE)
