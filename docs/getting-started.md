# Getting started

## What you need

- a Mac with Amorce 1.7 or later, in `/Applications` or `~/Applications`

## Install

```bash
brew install 0xs4cha/amorce/amorce-cli
```

Homebrew also installs the completions for bash, zsh and fish. The command is a universal binary, for Apple silicon and Intel.

To build it yourself, with [Rust](https://rustup.rs) 1.88 or later:

```bash
git clone https://github.com/0xS4cha/amorce-cli
cd amorce-cli
cargo install --path .
```

Then, in Amorce, turn on **Settings › AI › Connect an AI**. The command goes through the same door as the AI apps, so it is needed even without an AI.

```bash
amorce
```

## Completions

Homebrew does this by itself. Otherwise, for zsh, in a folder of your `fpath`:

```bash
amorce completions zsh > ~/.zfunc/_amorce
```

`bash`, `fish`, `elvish` and `powershell` work too.

## Everyday commands

| Command | What it does |
|---|---|
| `cargo run -- today` | builds and runs one command |
| `cargo test` | the tests. They need neither a Mac nor Amorce |
| `cargo clippy --all-targets -- -D warnings` | the lints |
| `cargo fmt` | the format |

## Trying it safely

`cargo run` acts on your real list. To try a change without touching it, set `AMORCE_MCP` to another program that speaks like `amorce-mcp`:
it reads one JSON-RPC message a line, and answers `tools/call`. The one in the tests of
[obsidian-amorce-logbook](https://github.com/0xS4cha/obsidian-amorce-logbook/blob/main/test/helper.mjs) answers with the list in `FAKE_LIST`:

```bash
export AMORCE_MCP=../obsidian-amorce-logbook/test/helper.mjs
FAKE_LIST='{"places": [], "queue": [{"id": "1", "title": "Call Zoe"}]}' cargo run
```

## Problems

| Message | What to do |
|---|---|
| `Amorce 1.7 or later is not in the Applications folder` | install or update Amorce, or set `AMORCE_MCP` |
| `Amorce is closed to other programs` | turn on Settings › AI › Connect an AI |
| `matches several tasks` | give the number it shows |
