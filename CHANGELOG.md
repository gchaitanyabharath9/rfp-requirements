# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[Semantic Versioning](https://semver.org/) (pre-1.0: minor versions may break
the API).

## [Unreleased]

### Security scan, 2026-12-29 (not released)

- fix(security): address the 2026-12-28 scan findings (#23)
- build(deps): bump the github_actions group with 4 updates (#24)


## [0.4.0] - 2026-12-27

### Added

- CI: CodeQL analysis of the Rust code on pull requests, pushes to main and weekly.
- "is prohibited from" and "are prohibited from" are reported as Prohibition.

### Changed

- "shall in no event" is reported as Prohibition with modal `shall in no event`;
  it was a Requirement with modal `shall`.

## [0.3.1] - 2026-12-24

Upgrade if you open the CSV output in a spreadsheet.

### Security

- CSV output prefixes a `'` to fields that a spreadsheet would run as a formula (#8). A program that reads the CSV sees the extra character on those fields.

### Changed

- README: install from crates.io (`cargo install --locked rfp-requirements`) and status badges. The README shipped with 0.3.0 still said nothing was published and installed from git.

## [0.3.0] - 2026-12-10

### Changed

- Renamed from `rfp-shall-extractor` to `rfp-requirements` (repository, package). GitHub redirects the old repository URL.

### Added
- Stable requirement ids (`id`, `requirement_id`): FNV-1a hash of section and text.
- Lettered section numbers as headings and list markers: `C.3.2`, `C.3.2.1`, `L-4`.
- Opt-in `should` / `may` classification (`--advisory`, `ExtraOptions::advisory`)
  as `Recommendation`, `Permission`, and `may not` as `Prohibition`.
- `--context N` (JSON) / `ExtraOptions::context_lines`.
- `--dedup` / `ExtraOptions::dedup`: one result per distinct sentence, other
  locations in `also_at`.
- Markdown table output (`--format markdown`, `to_markdown`) and
  `to_csv_with_ids`.
- `extract_ext` entry point; API docs with doctests; 10,000-input
  pseudo-random test; CI on Linux, Windows, macOS, MSRV 1.82 and `cargo doc`.

### Changed
- "... in the U.S. The vendor ..." now splits into two sentences.
- CLI CSV output starts with an `id` column. Library `to_csv` is unchanged.
- `Kind` has two new variants and is `#[non_exhaustive]`; `Obligation` has new
  fields (`id`, `context`, `also_at`).

## [0.2.0] - 2026-12-10

### Added
- First working implementation, replacing the 0.1.0 placeholder skeleton:
  obligation extraction (`shall`, `must`, `is/are required to`, `will` for
  configured subjects, and negated forms) with exact byte and line
  citations, nearest-heading sections, abbreviation-aware sentence
  splitting, list-item handling, CRLF and BOM support.
- CLI with JSON and CSV output; sample RFP; README with limitations.

## [0.1.0] - 2026-12-06

### Added
- Placeholder crate with a smoke test. It did not extract anything.

[Unreleased]: https://github.com/gchaitanyabharath9/rfp-requirements/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/gchaitanyabharath9/rfp-requirements/releases/tag/v0.4.0
[0.3.1]: https://github.com/gchaitanyabharath9/rfp-requirements/releases/tag/v0.3.1
[0.3.0]: https://github.com/gchaitanyabharath9/rfp-requirements/releases/tag/v0.3.0
[0.2.0]: https://github.com/gchaitanyabharath9/rfp-requirements/compare/3f6c7da...6962f4c
