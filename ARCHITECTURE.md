# Architecture

```
input (UTF-8 text/Markdown) -> blocks and headings -> sentences -> modal match -> Vec<Obligation>
                                                                      |
                                                  to_json | to_csv | to_markdown
```

- `src/lib.rs` holds the whole library. Entry points: `extract`, `extract_with`, `extract_ext`; ids come from `requirement_id` (FNV-1a of section heading and normalised text).
- `src/main.rs` reads a file or stdin, parses options and prints one format.

## Invariants

- Byte offsets point at the original input, so CRLF and a BOM keep correct positions.
- Ids do not depend on position in the file.
- CSV output prefixes formula-like fields with `'` so spreadsheets show them as text.

## Trust boundary

The input document is untrusted. It is only read and split, never executed. `tests/hostile.rs` and the fuzz target exercise hostile input. Sentence splitting is heuristic; see Limitations in the README.
