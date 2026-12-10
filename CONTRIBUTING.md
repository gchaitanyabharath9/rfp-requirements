# Contributing

Issues and pull requests are welcome. Please keep changes small and focused.

## Gates

Every pull request must pass the same checks as CI:

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

The minimum supported Rust version is 1.82 (`rust-version` in `Cargo.toml`); CI
tests it.

## Rules for changes

- Add a test for every behaviour change. Tests that check results should go
  through a helper that asserts `&input[byte_start..byte_end]` normalises to
  the reported `text` (see `check` in `tests/extract.rs`).
- Do not remove or weaken existing tests.
- New dependencies need a clear reason; the library depends only on `serde`
  and `serde_json`.
- Keep LF line endings.
- Add a line to the `Unreleased` section of `CHANGELOG.md`.
