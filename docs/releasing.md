# Releasing

1. Change the version in `Cargo.toml`, run `cargo test`, and commit both `Cargo.toml` and `Cargo.lock`.
2. Push a tag with the same version:

   ```bash
   git tag v0.2.0
   git push origin v0.2.0
   ```

3. CI runs the tests, builds the command for Apple silicon and Intel, and makes a draft release with the archive. Read it, and publish it.

The [Homebrew tap](https://github.com/0xS4cha/homebrew-amorce) follows the published releases once a day.
