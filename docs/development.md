# Development

Requires macOS, the Xcode Command Line Tools and Rust through rustup. `rust-toolchain.toml` selects stable with rustfmt and clippy.

```sh
cargo run -- --windowed
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all
```

## Conventions

- Logic that can be tested without a window goes in `luma-core`, with tests.
- macOS calls and `unsafe` go in `luma-platform`; each `unsafe` block states why it is sound.
- Views emit actions; they do not change state they are iterating.
- File operation tests use temporary folders, never real user folders.
- Commit messages are a single conventional line.
