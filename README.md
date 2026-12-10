# rfp-shall-extractor

Extract shall/must obligation sentences from plain-text or Markdown RFPs, with exact line and byte citations.

## What it does

Given a UTF-8 text or Markdown file, it finds sentences that contain an obligation modal and reports, for each one:

| field | meaning |
|---|---|
| `text` | the sentence with whitespace runs collapsed to single spaces |
| `kind` | `Requirement` or `Prohibition` (negated forms) |
| `modal` | `shall`, `shall not`, `must`, `must not`, `is required to`, `are required to`, `will`, `will not` |
| `line_start`, `line_end` | 1-based lines of the first and last byte of the sentence |
| `byte_start`, `byte_end` | byte offsets into the original input; `&input[byte_start..byte_end]` is the exact original span (line breaks included) |
| `section` | nearest preceding heading, or empty/`null` |

Matching is case-insensitive and whole-word ("Marshall", "mustard", "shallow" do not match). `will` / `will not` only count when the subject is "the contractor", "the offeror" or "the vendor"; the subject list is configurable. "are not required to" is not reported.

Sentence splitting:
- keeps abbreviations together: `e.g.`, `i.e.`, `U.S.`, `a.m.`, `No. 5`, `Fig. 2`, `Inc.` and a short list of others; a period followed by a lower-case word is not a sentence end;
- treats each list item as its own block: `1.`, `3.2.1`, `(a)`, `a)`, `(iv)`, and `-`, `*`, `+`, `•` bullets (the marker is not part of the cited span);
- joins sentences that wrap across lines; blank lines end a paragraph.

Headings recognised: Markdown `#`..`######`, numbered headings such as `3.2 Security Requirements`, lines starting `SECTION ` / `Section `, and short ALL-CAPS lines without terminal punctuation. A numbered line that contains a modal or ends with sentence punctuation is treated as a list item, not a heading.

CRLF input and a leading UTF-8 BOM are handled; offsets stay in bytes.

## Usage

```
rfp-shall-extractor <file|-> [--format json|csv] [--will-subjects a,b,c]
```

JSON is the default. CSV follows RFC 4180 quoting, with a header row and CRLF line endings. Exit code 2 on usage errors, unreadable files or non-UTF-8 input.

Example with [`examples/sample-rfp.md`](examples/sample-rfp.md):

```
$ cargo run -q -- examples/sample-rfp.md --format csv
text,kind,modal,line_start,line_end,byte_start,byte_end,section
The Contractor shall provide help desk support from 8 a.m. to 6 p.m. on business days.,Requirement,shall,3,4,21,107,Statement of Work
"The contractor must encrypt data at rest, e.g. with AES-256.",Requirement,must,8,8,189,249,3.2 Security Requirements
The vendor shall not store data outside the U.S. without approval.,Prohibition,shall not,9,9,253,319,3.2 Security Requirements
Offerors are required to describe their incident process.,Requirement,are required to,10,10,324,381,3.2 Security Requirements
The offeror will submit one electronic copy per Clause No. 5 of the RFP.,Requirement,will,14,14,421,493,SECTION L - INSTRUCTIONS TO OFFERORS
```

"The Government will review staffing quarterly." is not reported because "Government" is not in the `will` subject list.

As a library:

```rust
let found = rfp_shall_extractor::extract(&text);
let csv = rfp_shall_extractor::to_csv(&found);
```

## Limitations

- Input must be UTF-8 plain text or Markdown. No PDF, DOCX or HTML parsing.
- Sentence splitting is heuristic. A dotted abbreviation at a real sentence end followed by a capitalised word (for example "... in the U.S. The vendor ...") is not split; uncommon abbreviations not in the built-in list may split a sentence early.
- Each sentence reports only the first modal it contains; a sentence with "shall" and a later "must not" is reported once, as a Requirement.
- Not recognised: "shall in no event", "may not", "is prohibited from", "shall neither", "should", "is responsible for", and `will` with subjects other than the configured ones (including "the successful offeror").
- Markdown tables, code blocks, setext (`===`) headings and block quotes get no special handling. Old Mac line endings (lone `\r`) are not treated as line breaks.
- Numbered heading detection is heuristic: a short, capitalised numbered line without a modal or end punctuation (e.g. `1. Scope`) is taken as a heading, even if it was meant as a list item.
- CSV fields are not escaped against spreadsheet formula injection.
- No benchmarks are published.

License: Apache-2.0. © Chaitanya Bharath Gopu.
