use rfp_requirements::{
    extract, extract_ext, extract_with, requirement_id, to_csv_with_ids, to_json, to_markdown,
    ExtraOptions, Kind, Obligation, Options,
};

/// Every result and every duplicate location must cite an exact span of the
/// input whose normalized text is the reported text.
fn check(input: &str, extra: &ExtraOptions) -> Vec<Obligation> {
    let found = extract_ext(input, &Options::default(), extra);
    for o in &found {
        let span = &input[o.byte_start..o.byte_end];
        assert_eq!(normalize(span), o.text, "span/text mismatch for {o:?}");
        assert_eq!(span.trim(), span);
        for l in &o.also_at {
            assert_eq!(normalize(&input[l.byte_start..l.byte_end]), o.text);
            assert!(l.byte_start > o.byte_start);
            assert_eq!(l.id, requirement_id(l.section.as_deref(), &o.text));
        }
        assert_eq!(o.id, requirement_id(o.section.as_deref(), &o.text));
    }
    found
}

fn normalize(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn on(f: impl FnOnce(&mut ExtraOptions)) -> ExtraOptions {
    let mut e = ExtraOptions::default();
    f(&mut e);
    e
}

#[test]
fn ids_are_stable_across_unrelated_edits() {
    let a = "# Scope\nThe vendor shall comply.\n";
    let b = "Preamble text.\n\nMore preamble.\n# Scope\nIntro.\nThe vendor   shall\ncomply.\n";
    let ra = check(a, &ExtraOptions::default());
    let rb = check(b, &ExtraOptions::default());
    assert_eq!(
        ra[0].id, rb[0].id,
        "position and wrapping must not change the id"
    );
    assert_ne!(ra[0].byte_start, rb[0].byte_start);
    // Pinned value (cross-checked with an independent FNV-1a in Python): the
    // hash must not change between versions.
    assert_eq!(
        ra[0].id,
        requirement_id(Some("Scope"), "The vendor shall comply.")
    );
    assert_eq!(ra[0].id, "REQ-fd76a51a7112");

    let c = check(
        "# Other\nThe vendor shall comply.\n",
        &ExtraOptions::default(),
    );
    assert_ne!(c[0].id, ra[0].id, "section is part of the id");
    let d = check(
        "# Scope\nThe vendor shall comply fully.\n",
        &ExtraOptions::default(),
    );
    assert_ne!(d[0].id, ra[0].id, "text is part of the id");
    // The separator keeps section/text boundaries apart.
    assert_ne!(
        requirement_id(Some("ab"), "c"),
        requirement_id(Some("a"), "bc")
    );
    assert_ne!(requirement_id(None, "x"), requirement_id(Some(""), "y"));
}

#[test]
fn ids_appear_in_json() {
    let r = extract("The vendor must not resell data.");
    let v: serde_json::Value = serde_json::from_str(&to_json(&r)).unwrap();
    assert_eq!(v[0]["id"], r[0].id.as_str());
    // Off-by-default fields are omitted.
    assert!(v[0].get("context").is_none());
    assert!(v[0].get("also_at").is_none());
}

#[test]
fn advisory_classification_is_off_by_default() {
    let input = "The vendor should use TLS. The vendor may use email. \
                 The vendor should not reuse keys. The vendor may not resell data. \
                 In May the offeror can visit. Offerors MAY attend. \
                 The vendor may propose options but shall meet the deadline.";
    assert!(
        extract(input).len() == 1,
        "only the shall sentence by default"
    );

    let r = check(input, &on(|e| e.advisory = true));
    let got: Vec<(&str, Kind)> = r.iter().map(|o| (o.modal.as_str(), o.kind)).collect();
    assert_eq!(
        got,
        vec![
            ("should", Kind::Recommendation),
            ("may", Kind::Permission),
            ("should not", Kind::Recommendation),
            ("may not", Kind::Prohibition),
            // "In May ..." is skipped: capitalised May is taken as the month.
            ("may", Kind::Permission),
            // A strong modal wins over an earlier "may".
            ("shall", Kind::Requirement),
        ]
    );
    assert_eq!(r[4].text, "Offerors MAY attend.");
    assert_eq!(Kind::Recommendation.as_str(), "Recommendation");
    assert_eq!(Kind::Permission.as_str(), "Permission");
}

#[test]
fn advisory_does_not_turn_headings_into_items() {
    let input = "3.1 What Offerors Should Know\nThe vendor may ask questions.\n";
    let r = check(input, &on(|e| e.advisory = true));
    assert_eq!(r.len(), 1);
    assert_eq!(
        r[0].section.as_deref(),
        Some("3.1 What Offerors Should Know")
    );
}

#[test]
fn context_lines_around_result() {
    let input =
        "\u{feff}Line one.\r\nLine two.\r\nThe vendor shall\r\ncomply.\r\nLine five.\r\nLine six.\r\n";
    let r = check(input, &on(|e| e.context_lines = 1));
    let c = r[0].context.as_ref().unwrap();
    assert_eq!((r[0].line_start, r[0].line_end), (3, 4));
    assert_eq!(c.before, vec!["Line two."]);
    assert_eq!(c.after, vec!["Line five."]);

    let r = check(input, &on(|e| e.context_lines = 10));
    let c = r[0].context.as_ref().unwrap();
    assert_eq!(
        c.before,
        vec!["Line one.", "Line two."],
        "BOM and CR are stripped"
    );
    assert_eq!(c.after, vec!["Line five.", "Line six."]);

    // First and last line of the input: no lines to show, no panic.
    let r = check("The vendor shall comply.", &on(|e| e.context_lines = 3));
    let c = r[0].context.as_ref().unwrap();
    assert!(c.before.is_empty() && c.after.is_empty());

    let v: serde_json::Value = serde_json::from_str(&to_json(&r)).unwrap();
    assert!(v[0]["context"]["before"].as_array().unwrap().is_empty());
}

#[test]
fn dedup_reports_every_location() {
    let input = "# Section A\n\
                 The vendor shall log calls.\n\
                 The vendor shall  log\ncalls.\n\
                 \n\
                 # Section B\n\
                 The vendor must sign.\n\
                 1. The vendor shall log calls.\n";
    let all = check(input, &ExtraOptions::default());
    assert_eq!(all.len(), 4);

    let r = check(input, &on(|e| e.dedup = true));
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].text, "The vendor shall log calls.");
    let locs: Vec<(usize, usize, Option<&str>)> = r[0]
        .also_at
        .iter()
        .map(|l| (l.line_start, l.line_end, l.section.as_deref()))
        .collect();
    assert_eq!(
        locs,
        vec![(3, 4, Some("Section A")), (8, 8, Some("Section B"))]
    );
    // Same text and section => same id; different section => different id.
    assert_eq!(r[0].also_at[0].id, r[0].id);
    assert_ne!(r[0].also_at[1].id, r[0].id);
    assert!(r[1].also_at.is_empty());

    let v: serde_json::Value = serde_json::from_str(&to_json(&r)).unwrap();
    assert_eq!(v[0]["also_at"][1]["section"], "Section B");
    assert!(v[1].get("also_at").is_none());

    let csv = to_csv_with_ids(&r, true);
    let mut rows = csv.split("\r\n");
    assert_eq!(
        rows.next().unwrap(),
        "id,text,kind,modal,line_start,line_end,byte_start,byte_end,section,also_at"
    );
    assert!(rows.next().unwrap().ends_with(",Section A,3-4;8"));
    assert!(rows.next().unwrap().ends_with(",Section B,"));
}

#[test]
fn markdown_table() {
    let input = "## Terms | Rates\nThe vendor shall bill a|b \\ c.\n\n# X\nThe vendor shall bill a|b \\ c.\n";
    let r = check(input, &on(|e| e.dedup = true));
    let md = to_markdown(&r);
    let lines: Vec<&str> = md.lines().collect();
    assert_eq!(lines[0], "| ID | Kind | Modal | Text | Section | Lines |");
    assert_eq!(lines[1], "|---|---|---|---|---|---|");
    assert_eq!(
        lines[2],
        format!(
            "| {} | Requirement | shall | The vendor shall bill a\\|b \\\\ c. | Terms \\| Rates | 2; also 5 |",
            r[0].id
        )
    );
    assert_eq!(lines.len(), 3);
    assert_eq!(to_markdown(&[]).lines().count(), 2);
    // Every row has the same number of unescaped cell separators.
    let seps = |l: &str| l.replace("\\|", "").matches('|').count();
    assert!(lines.iter().all(|l| seps(l) == 7));
}

#[test]
fn extract_with_matches_extract_ext_defaults() {
    let input = "The vendor shall comply. The vendor should log.";
    assert_eq!(
        extract_with(input, &Options::default()),
        extract_ext(input, &Options::default(), &ExtraOptions::default())
    );
}

#[test]
fn csv_guards_formula_like_fields() {
    let input = "# =Scope\n=HYPERLINK(\"x\") shall be shown.\n\n@SUM(A1) must be filed.\n\nThe vendor shall add =1.\n";
    let found = check(input, &ExtraOptions::default());
    let csv = to_csv_with_ids(&found, false);
    assert!(
        csv.contains("\"'=HYPERLINK(\"\"x\"\") shall be shown.\""),
        "{csv}"
    );
    assert!(csv.contains(",'@SUM(A1) must be filed.,"), "{csv}");
    assert!(csv.contains(",The vendor shall add =1.,"), "{csv}");
    assert!(csv.contains(",'=Scope\r\n"), "{csv}");
    assert!(to_json(&found).contains("\"@SUM(A1) must be filed.\""));
}
