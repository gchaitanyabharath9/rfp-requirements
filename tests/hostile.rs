//! Deterministic pseudo-random input tests: a fixed-seed xorshift generator
//! (written inline, no extra crate) feeds 10,000 generated or mutated inputs
//! to every public entry point and checks that nothing panics and that the
//! citation invariants hold.

use rfp_shall_extractor::{
    extract, extract_ext, extract_with, requirement_id, to_csv, to_csv_with_ids, to_json,
    to_markdown, ExtraOptions, Obligation, Options,
};
use std::io::Write;
use std::process::{Command, Stdio};

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

const TOKENS: &[&str] = &[
    "The",
    "the",
    "contractor",
    "vendor",
    "offeror",
    "Government",
    "shall",
    "SHALL",
    "shall not",
    "must",
    "must not",
    "is required to",
    "are required to",
    "will",
    "will not",
    "should",
    "may",
    "MAY",
    "May",
    "not",
    "U.S.",
    "e.g.",
    "i.e.",
    "No.",
    "5",
    "Inc.",
    "Fig.",
    "a.m.",
    "C.3.2",
    "L-4",
    "F-35",
    "3.2.1",
    "1.",
    "(a)",
    "a)",
    "(iv)",
    "-",
    "*",
    "+",
    "\u{2022}",
    "#",
    "##",
    "SECTION",
    "Section",
    "STATEMENT OF WORK",
    ".",
    "..",
    "...",
    "!",
    "?",
    ";",
    ":",
    ",",
    "\"",
    "'",
    "\u{201d}",
    "\u{2019}",
    "(",
    ")",
    "[",
    "]",
    "|",
    "\\",
    " ",
    " ",
    " ",
    "\t",
    "\n",
    "\n",
    "\r\n",
    "\r",
    "\n\n",
    "\u{feff}",
    "caf\u{e9}",
    "\u{65e5}\u{672c}",
    "\u{1F600}",
    "e\u{301}",
    "\u{0}",
    "x",
    "data",
    "report",
    "within",
    "30",
    "days",
];

fn random_input(rng: &mut XorShift) -> String {
    let n = rng.below(60);
    let mut s = String::new();
    for _ in 0..n {
        if rng.below(10) == 0 {
            // Any Unicode scalar value.
            let c = loop {
                if let Some(c) = char::from_u32(rng.next() as u32 % 0x11_0000) {
                    break c;
                }
            };
            s.push(c);
        } else {
            s.push_str(TOKENS[rng.below(TOKENS.len())]);
            if rng.below(3) != 0 {
                s.push(' ');
            }
        }
    }
    s
}

fn mutate(rng: &mut XorShift, base: &str) -> String {
    let mut chars: Vec<char> = base.chars().collect();
    for _ in 0..1 + rng.below(8) {
        let pos = if chars.is_empty() {
            0
        } else {
            rng.below(chars.len() + 1)
        };
        match rng.below(4) {
            0 if pos < chars.len() => {
                chars.remove(pos);
            }
            1 if pos < chars.len() => {
                chars[pos] = ['.', '\n', ' ', 'S', '\r', '|', '#'][rng.below(7)];
            }
            _ => {
                let tok = TOKENS[rng.below(TOKENS.len())];
                for (k, c) in tok.chars().enumerate() {
                    chars.insert(pos + k, c);
                }
            }
        }
    }
    chars.into_iter().collect()
}

fn normalize(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn check_span(input: &str, start: usize, end: usize, text: &str) {
    let span = input
        .get(start..end)
        .unwrap_or_else(|| panic!("bad span {start}..{end} in {input:?}"));
    assert!(start < end);
    assert_eq!(normalize(span), text, "input {input:?}");
    assert_eq!(span.trim(), span);
}

fn check_all(input: &str, found: &[Obligation], extra: &ExtraOptions) {
    let line_count = input.split('\n').count();
    let mut prev_end = 0;
    for o in found {
        check_span(input, o.byte_start, o.byte_end, &o.text);
        assert!(
            o.byte_start >= prev_end,
            "results overlap or are out of order"
        );
        prev_end = o.byte_end;
        assert!(1 <= o.line_start && o.line_start <= o.line_end && o.line_end <= line_count);
        assert_eq!(o.id, requirement_id(o.section.as_deref(), &o.text));
        assert!(o.text.contains(|c: char| c.is_alphabetic()));
        match &o.context {
            Some(c) => {
                assert!(extra.context_lines > 0);
                assert!(c.before.len() <= extra.context_lines);
                assert!(c.after.len() <= extra.context_lines);
                assert_eq!(c.before.len(), (o.line_start - 1).min(extra.context_lines));
            }
            None => assert_eq!(extra.context_lines, 0),
        }
        for l in &o.also_at {
            assert!(extra.dedup);
            check_span(input, l.byte_start, l.byte_end, &o.text);
            assert_eq!(l.id, requirement_id(l.section.as_deref(), &o.text));
        }
    }
}

#[test]
fn ten_thousand_pseudo_random_inputs() {
    let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
    let seeds = [
        include_str!("../examples/sample-rfp.md"),
        include_str!("../examples/sample-sections.md"),
    ];
    let mut all_on = ExtraOptions::default();
    all_on.advisory = true;
    all_on.dedup = true;
    all_on.context_lines = 2;
    let mut total = 0;

    for i in 0..10_000 {
        let input = if i % 2 == 0 {
            random_input(&mut rng)
        } else {
            let seed = seeds[rng.below(seeds.len())];
            mutate(&mut rng, seed)
        };

        let plain = extract(&input);
        assert_eq!(plain, extract_with(&input, &Options::default()));
        check_all(&input, &plain, &ExtraOptions::default());

        let rich = extract_ext(&input, &Options::default(), &all_on);
        check_all(&input, &rich, &all_on);

        // Dedup keeps every occurrence: as a result or as an also_at entry.
        let mut advisory_only = ExtraOptions::default();
        advisory_only.advisory = true;
        let undeduped = extract_ext(&input, &Options::default(), &advisory_only);
        let kept: usize = rich.iter().map(|o| 1 + o.also_at.len()).sum();
        assert_eq!(kept, undeduped.len());
        let mut texts: Vec<&str> = rich.iter().map(|o| o.text.as_str()).collect();
        texts.sort_unstable();
        texts.dedup();
        assert_eq!(texts.len(), rich.len(), "dedup left duplicate texts");
        // Advisory only adds results; it never removes strong ones.
        assert!(undeduped.len() >= plain.len());

        // Renderers never panic and keep one row per result.
        let json: serde_json::Value = serde_json::from_str(&to_json(&rich)).unwrap();
        assert_eq!(json.as_array().unwrap().len(), rich.len());
        assert!(to_csv(&plain).starts_with("text,kind,"));
        assert!(to_csv_with_ids(&rich, true).starts_with("id,"));
        let md = to_markdown(&rich);
        assert_eq!(md.lines().count(), 2 + rich.len());
        for row in md.lines() {
            assert_eq!(
                row.replace("\\\\", "")
                    .replace("\\|", "")
                    .matches('|')
                    .count(),
                7
            );
        }
        total += plain.len();
    }
    // The generator does hit obligations, so the invariants were exercised.
    assert!(total > 1_000, "only {total} results");
}

#[test]
fn cli_survives_pseudo_random_stdin() {
    let mut rng = XorShift(0xD1B5_4A32_D192_ED03);
    for _ in 0..40 {
        let input = random_input(&mut rng);
        for args in [
            &["-", "--advisory", "--dedup", "--context", "2"][..],
            &["-", "--format", "csv", "--dedup"][..],
            &["-", "--format", "markdown"][..],
        ] {
            let mut child = Command::new(env!("CARGO_BIN_EXE_rfp-shall-extractor"))
                .args(args)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(input.as_bytes())
                .unwrap();
            let out = child.wait_with_output().unwrap();
            assert!(out.status.success(), "{args:?} on {input:?}");
            if args.len() == 5 {
                let _: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            }
        }
    }
}
