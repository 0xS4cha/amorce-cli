# Contributing

Thanks for your interest in amorce-cli. Bug reports, ideas and pull requests are welcome.

By taking part you agree to follow the [code of conduct](CODE_OF_CONDUCT.md).

## Reporting a bug or suggesting an idea

Open an issue with the templates provided. For a bug, say what you did, what you expected and what happened, with your versions of macOS and Amorce.

Security issues are the exception: report them privately, as described in [SECURITY.md](SECURITY.md).

## Making a change

1. For anything larger than a small fix, open an issue first so we can agree on the approach.
2. Set up the project with [Getting started](docs/getting-started.md).
3. Make your change on a branch, with tests where it makes sense (they are at the end of each file in `src/`).
4. Run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`. This is what CI runs.
5. Open a pull request that explains what changes and why.

## Conventions

- Everything goes through `amorce-mcp`. The command never opens the file of the list.
- Never test on your own list by accident: see [Trying it safely](docs/getting-started.md#trying-it-safely).
- Messages say what to do next, in plain words.
- No comments in the code. A reason that the code cannot show goes in [Architecture](docs/architecture.md).
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org): `feat(scope): …`, `fix(scope): …`, `docs: …`.

## License

By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).
