# AGENTS.md

`rfp-requirements` extracts obligation sentences from plain-text or Markdown RFPs, with line and byte citations. Rust library and CLI; minimum Rust 1.82.

## Build, test, lint

```
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked
cargo deny --locked check advisories
cargo fuzz run extract -- -max_total_time=60 -max_len=65536   # nightly + cargo-fuzz
```

CI (`ci.yml`) also checks the minimum Rust version, coverage and, on pull requests, semver compatibility. `fuzz.yml`, `codeql.yml` and `scorecard.yml` run as well.

## Scan

Tools recorded in [SECURITY.md](SECURITY.md): Gitleaks and TruffleHog (secrets, full history), Trivy and OSV-Scanner (dependencies and configuration) and Semgrep `p/default` (static analysis), plus `cargo audit`, `cargo deny` and `cargo clippy`.
A scan finds known patterns; it does not show that the code has no flaws.

## Layout

- `src/lib.rs`: extraction, ids and output formats. `src/main.rs`: CLI.
- `tests/`: `extract.rs`, `features.rs`, `hostile.rs`, `cli.rs`.
- `fuzz/`: cargo-fuzz target `extract`, outside the main package.
- `examples/`: sample inputs.

## Rules for AI agents

- Work on a branch. Do not push, merge, tag, release or publish without the maintainer's approval.
- Add a test for every behaviour change. Do not remove or weaken tests to get a pass.
- Report a check you did not run as "not run". Do not claim the code is secure or free of alerts.
- Say "mapped to" a standard, never "compliant with".
- No secrets, real personal data, or employer or client names in code, tests or docs; use made-up data.
- The library depends only on `serde` and `serde_json`; a new dependency needs a clear reason.
- `&input[byte_start..byte_end]` must remain the exact source span of each result.
