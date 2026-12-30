# rfp-requirements

[![ci](https://github.com/gchaitanyabharath9/rfp-requirements/actions/workflows/ci.yml/badge.svg)](https://github.com/gchaitanyabharath9/rfp-requirements/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/rfp-requirements.svg)](https://crates.io/crates/rfp-requirements)
[![docs.rs](https://docs.rs/rfp-requirements/badge.svg)](https://docs.rs/rfp-requirements)
[![license](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/gchaitanyabharath9/rfp-requirements/badge)](https://securityscorecards.dev/viewer/?uri=github.com/gchaitanyabharath9/rfp-requirements)

Pull every "shall / must / is required to" sentence out of a plain-text or Markdown RFP, with its section, a stable id, and exact line and byte citations.

## Install

Install from crates.io (Rust 1.82 or newer):

```
cargo install --locked rfp-requirements
```

or clone and run with `cargo run -- <file>`.

## Quick start

```
$ rfp-requirements examples/sample-sections.md --format md --dedup --advisory
| ID | Kind | Modal | Text | Section | Lines |
|---|---|---|---|---|---|
| REQ-d01695005d6f | Requirement | shall | The contractor shall answer calls within two minutes. | C.3.2 Help Desk | 3; also 10 |
| REQ-afbf78de86c4 | Requirement | must | Records must be kept in the U.S. | C.3.2 Help Desk | 4 |
| REQ-b03aaa8ed2ba | Requirement | shall | The vendor shall report monthly. | C.3.2 Help Desk | 4 |
| REQ-71403fbf9d64 | Recommendation | should | The contractor should offer chat support. | C.3.2 Help Desk | 5 |
| REQ-84f426cf3c80 | Permission | may | The offeror may submit a cover letter. | L-4 Proposal Format | 9 |
```

(Input: [`examples/sample-sections.md`](examples/sample-sections.md). The same sentence appears under C.3.2 and L-4, so `--dedup` reports it once with both lines.)

JSON is the default and carries byte offsets:

```
$ printf 'Intro.\nThe vendor shall comply.\n' | rfp-requirements - --context 1
[
  {
    "id": "REQ-ce3a77e21d25",
    "text": "The vendor shall comply.",
    "kind": "Requirement",
    "modal": "shall",
    "line_start": 2,
    "line_end": 2,
    "byte_start": 7,
    "byte_end": 31,
    "section": null,
    "context": {
      "before": [
        "Intro."
      ],
      "after": []
    }
  }
]
```

## Usage

```
rfp-requirements <file|-> [options]

  --format json|csv|markdown  Output format (default: json; 'md' = markdown)
  --will-subjects a,b,c       Subjects for which "the <subject> will" counts
                              (default: contractor,offeror,vendor)
  --advisory                  Also report should (Recommendation), may
                              (Permission) and may not (Prohibition)
  --context N                 Attach N lines before and after (JSON only)
  --dedup                     Report identical sentences once, with every
                              other location in also_at
```

Exit code 2 on usage errors, unreadable files or non-UTF-8 input.

## Features

Each result has:

| field | meaning |
|---|---|
| `id` | `REQ-` + 12 hex digits: FNV-1a hash of section heading and normalised text. Independent of position, so it survives edits elsewhere in the file; it changes if the sentence or its heading changes. |
| `text` | the sentence with whitespace runs collapsed |
| `kind` | `Requirement`, `Prohibition`; with `--advisory` also `Recommendation`, `Permission` |
| `modal` | `shall`, `shall not`, `must`, `must not`, `is/are required to`, `will`, `will not`, `shall in no event`, `is/are prohibited from`; with `--advisory` also `should`, `should not`, `may`, `may not` |
| `line_start`, `line_end` | 1-based lines of the first and last byte |
| `byte_start`, `byte_end` | `&input[byte_start..byte_end]` is the exact original span, line breaks included |
| `section` | nearest preceding heading, or `null` |
| `context` | with `--context N`: lines before and after (JSON) |
| `also_at` | with `--dedup`: the other places the same sentence appears, each with its own id, lines, bytes and section |

Matching:
- case-insensitive and whole-word ("Marshall", "mustard", "shallow" do not match);
- `will` counts only after "the contractor / offeror / vendor" (configurable);
- "are not required to" is not reported;
- with `--advisory`, a strong modal wins: "The vendor may propose options but shall meet the deadline" is a Requirement. Capitalised "May" is skipped because it is often the month; "MAY" counts.

Sentence splitting:
- keeps abbreviations together: `e.g.`, `i.e.`, `U.S.`, `a.m.`, `No. 5`, `Fig. 2`, `Inc.` and others;
- a dotted abbreviation or `Inc.`/`Ltd.`/`Co.`/`Corp.` ends a sentence when the next word is a common sentence opener (`The`, `A`, `Each`, `Offerors`, ...): "made in the U.S. The vendor shall ..." splits, "the U.S. Government" does not;
- list items are separate blocks: `1.`, `3.2.1`, `C.3.2.1`, `(a)`, `a)`, `(iv)`, `-`, `*`, `+`, `•` (the marker is not part of the span);
- sentences wrapped across lines are joined; blank lines end a paragraph.

Headings: Markdown `#`..`######`; numbered (`3.2 Security Requirements`) and lettered (`C.3.2 Help Desk`, `L-4 Proposal Format`) section numbers; `SECTION ` / `Section ` lines; short ALL-CAPS lines. A numbered line with a modal or end punctuation is a list item, not a heading.

Output formats: JSON (default), CSV (RFC 4180, CRLF; CLI adds an `id` column first and, with `--dedup`, an `also_at` column of line ranges), Markdown table (pipes and backslashes escaped).

In CSV, a field starting with `=`, `+`, `-`, `@`, a tab or a carriage return (or the full-width forms of the first four) is written with a leading `'`, so a spreadsheet shows it as text rather than running it. Use JSON if you need the text exactly as it appears in the input.

CRLF input and a leading BOM are handled; offsets stay in bytes.

### Library

```rust
use rfp_requirements::{extract, extract_ext, to_markdown, ExtraOptions, Options};

let text = "C.3.2 Help Desk\nThe contractor shall answer calls.\n";
let found = extract(text);
assert_eq!(&text[found[0].byte_start..found[0].byte_end], "The contractor shall answer calls.");

let mut extra = ExtraOptions::default();
extra.dedup = true;
let table = to_markdown(&extract_ext(text, &Options::default(), &extra));
```

API docs: `cargo doc --open`.

## Limitations

- Input must be UTF-8 plain text or Markdown. No PDF, DOCX or HTML.
- Sentence splitting is heuristic. An abbreviation at a real sentence end followed by a proper noun ("... in the U.S. Government facilities ...") is not split; uncommon abbreviations may split a sentence early.
- A lettered number followed by a capitalised word is taken as a section number, so "F-35 Aircraft shall ..." loses "F-35" from the span ("F-35 aircraft" is fine).
- Each sentence reports one modal; a sentence with "shall" and a later "must not" is one Requirement.
- Not recognised: "in no event shall", "shall neither", "is responsible for"; `will` with other subjects; "may not" and "should" unless `--advisory` is on.
- `--dedup` compares the whitespace-normalised text exactly (case and punctuation count).
- Ids are equal for identical sentences under the same heading.
- Markdown tables, code blocks, setext headings and block quotes get no special handling. Lone `\r` is not a line break.
- The CSV formula guard looks at the start of each field. A spreadsheet set to split on `;` may still make new cells from text after a semicolon.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). In short: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and a test for every behaviour change. Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## Security

Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md), which also records the latest security scan and its known open items.

## Licence

Apache-2.0. © Chaitanya Bharath Gopu.
