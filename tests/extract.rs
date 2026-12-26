use rfp_requirements::{extract, extract_with, to_csv, to_json, Kind, Obligation, Options};

/// Every result must cite an exact span of the input whose normalized text is `text`.
fn check(input: &str) -> Vec<Obligation> {
    let found = extract(input);
    for o in &found {
        let span = &input[o.byte_start..o.byte_end];
        let normalized: Vec<&str> = span.split_whitespace().collect();
        assert_eq!(normalized.join(" "), o.text, "span/text mismatch for {o:?}");
        assert_eq!(span.trim(), span, "span has surrounding whitespace: {o:?}");
        assert!(o.line_start >= 1 && o.line_start <= o.line_end);
    }
    found
}

#[test]
fn shall_requirement_with_exact_span() {
    let input = "Intro text. The Contractor shall deliver monthly reports. Thanks.";
    let r = check(input);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].kind, Kind::Requirement);
    assert_eq!(r[0].modal, "shall");
    assert_eq!(
        &input[r[0].byte_start..r[0].byte_end],
        "The Contractor shall deliver monthly reports."
    );
    assert_eq!((r[0].byte_start, r[0].byte_end), (12, 57));
    assert_eq!((r[0].line_start, r[0].line_end), (1, 1));
    assert_eq!(r[0].section, None);
}

#[test]
fn negated_forms_are_prohibitions() {
    let input = "The vendor shall not subcontract. Staff must not share keys. \
                 The offeror must sign. The contractor will not disclose data.";
    let r = check(input);
    let got: Vec<(&str, Kind)> = r.iter().map(|o| (o.modal.as_str(), o.kind)).collect();
    assert_eq!(
        got,
        vec![
            ("shall not", Kind::Prohibition),
            ("must not", Kind::Prohibition),
            ("must", Kind::Requirement),
            ("will not", Kind::Prohibition),
        ]
    );
}

#[test]
fn required_to_forms() {
    let input = "The awardee is required to attend. Offerors are required to submit two copies. \
                 Offerors are not required to submit samples.";
    let r = check(input);
    let modals: Vec<&str> = r.iter().map(|o| o.modal.as_str()).collect();
    assert_eq!(modals, vec!["is required to", "are required to"]);
}

#[test]
fn will_only_counts_for_configured_subjects() {
    let input = "The Government will evaluate proposals. The Contractor will provide training. \
                 The offeror will submit a plan. The vendor will host the system. \
                 The agency will pay invoices.";
    let r = check(input);
    assert_eq!(r.len(), 3);
    assert!(r
        .iter()
        .all(|o| o.modal == "will" && o.kind == Kind::Requirement));

    let opts = Options {
        will_subjects: vec!["agency".into()],
    };
    let r = extract_with(input, &opts);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].text, "The agency will pay invoices.");
}

#[test]
fn whole_word_and_case_insensitive() {
    let input = "The Marshall Plan applies. Mustard is served. A shallow pool exists. \
                 Musts and shalls are nouns here. Willing vendors apply. \
                 THE CONTRACTOR SHALL COMPLY. Bidders MUST register.";
    let r = check(input);
    let texts: Vec<&str> = r.iter().map(|o| o.text.as_str()).collect();
    assert_eq!(
        texts,
        vec!["THE CONTRACTOR SHALL COMPLY.", "Bidders MUST register."]
    );
}

#[test]
fn abbreviations_do_not_split_sentences() {
    let input = "The contractor shall use approved media, e.g. encrypted drives, i.e. FIPS \
                 validated ones. Goods shall be made in the U.S. Government facilities may \
                 inspect. Work shall follow Spec No. 5 and Fig. 2 exactly.";
    let r = check(input);
    let texts: Vec<&str> = r.iter().map(|o| o.text.as_str()).collect();
    assert_eq!(
        texts,
        vec![
            "The contractor shall use approved media, e.g. encrypted drives, i.e. FIPS validated ones.",
            // Known limitation: "U.S." followed by a capitalized word is not treated as a sentence end.
            "Goods shall be made in the U.S. Government facilities may inspect.",
            "Work shall follow Spec No. 5 and Fig. 2 exactly.",
        ]
    );
}

#[test]
fn numbered_and_lettered_items_and_bullets() {
    let input = "Deliverables:\n\
                 1. The contractor shall submit a plan\n\
                 2. The contractor must submit a schedule\n\
                 (a) Reports shall be weekly\n\
                 b) Reports must not exceed ten pages\n\
                 - The vendor shall provide support\n\
                 * The vendor is required to log calls\n\
                 \u{2022} The vendor must not reuse passwords\n";
    let r = check(input);
    let texts: Vec<&str> = r.iter().map(|o| o.text.as_str()).collect();
    assert_eq!(
        texts,
        vec![
            "The contractor shall submit a plan",
            "The contractor must submit a schedule",
            "Reports shall be weekly",
            "Reports must not exceed ten pages",
            "The vendor shall provide support",
            "The vendor is required to log calls",
            "The vendor must not reuse passwords",
        ]
    );
    let lines: Vec<usize> = r.iter().map(|o| o.line_start).collect();
    assert_eq!(lines, vec![2, 3, 4, 5, 6, 7, 8]);
    // Markers are excluded from the cited span.
    assert_eq!(&input[r[2].byte_start..r[2].byte_start + 7], "Reports");
}

#[test]
fn sentence_spanning_lines() {
    let input = "Background paragraph.\n\nThe contractor shall maintain\n  records for\n30 days after award. Next sentence.\n";
    let r = check(input);
    assert_eq!(r.len(), 1);
    assert_eq!(
        r[0].text,
        "The contractor shall maintain records for 30 days after award."
    );
    assert_eq!((r[0].line_start, r[0].line_end), (3, 5));
    assert_eq!(
        &input[r[0].byte_start..r[0].byte_end],
        "The contractor shall maintain\n  records for\n30 days after award."
    );
}

#[test]
fn crlf_input() {
    let input =
        "# Scope\r\n\r\nThe contractor shall\r\nprovide staff.\r\nThe vendor must not delay.\r\n";
    let r = check(input);
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].text, "The contractor shall provide staff.");
    assert_eq!((r[0].line_start, r[0].line_end), (3, 4));
    assert_eq!(
        &input[r[0].byte_start..r[0].byte_end],
        "The contractor shall\r\nprovide staff."
    );
    assert_eq!(r[1].line_start, 5);
    assert!(!r[1].text.contains('\r'));
    assert_eq!(r[1].section.as_deref(), Some("Scope"));
}

#[test]
fn multibyte_utf8_before_match_keeps_byte_offsets() {
    let input = "Café naïve résumé — “quoted” 日本語.\nLes données: the contractor shall encrypt data at rest.";
    let r = check(input);
    assert_eq!(r.len(), 1);
    let expected = "Les données: the contractor shall encrypt data at rest.";
    assert_eq!(&input[r[0].byte_start..r[0].byte_end], expected);
    assert_eq!(r[0].byte_start, input.find("Les").unwrap());
    // Byte offset differs from char offset because of the multibyte text.
    assert!(r[0].byte_start > input[..r[0].byte_start].chars().count());
    assert_eq!(r[0].line_start, 2);
}

#[test]
fn empty_and_blank_input() {
    assert!(check("").is_empty());
    assert!(check("   \n\r\n\t\n").is_empty());
    assert!(check("No obligations here. None at all.").is_empty());
    assert_eq!(to_json(&[]), "[]");
    assert_eq!(
        to_csv(&[]),
        "text,kind,modal,line_start,line_end,byte_start,byte_end,section\r\n"
    );
}

#[test]
fn nearest_preceding_heading() {
    let input = "The vendor shall register first.\n\
                 \n\
                 # Statement of Work ##\n\
                 The contractor shall staff a help desk.\n\
                 \n\
                 3.2 Security Requirements\n\
                 The contractor must use MFA.\n\
                 \n\
                 SECTION C - DESCRIPTION\n\
                 Offerors are required to attend.\n\
                 \n\
                 ## Evaluation\n\
                 Plain text without obligations.\n\
                 The offeror will provide references.\n";
    let r = check(input);
    let sections: Vec<Option<&str>> = r.iter().map(|o| o.section.as_deref()).collect();
    assert_eq!(
        sections,
        vec![
            None,
            Some("Statement of Work"),
            Some("3.2 Security Requirements"),
            Some("SECTION C - DESCRIPTION"),
            Some("Evaluation"),
        ]
    );
}

#[test]
fn numbered_obligation_line_is_not_a_heading() {
    let input = "3.2.1 The contractor shall patch within 30 days.\nThe vendor must report.\n";
    let r = check(input);
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].text, "The contractor shall patch within 30 days.");
    assert_eq!(r[0].section, None);
}

#[test]
fn csv_quoting() {
    let input = "## Terms, \"Special\"\nThe contractor shall say \"yes\", always.\n";
    let r = check(input);
    let csv = to_csv(&r);
    assert_eq!(
        csv,
        "text,kind,modal,line_start,line_end,byte_start,byte_end,section\r\n\
         \"The contractor shall say \"\"yes\"\", always.\",Requirement,shall,2,2,20,59,\"Terms, \"\"Special\"\"\"\r\n"
    );
}

#[test]
fn json_output_shape() {
    let r = check("The vendor must not resell data.");
    let v: serde_json::Value = serde_json::from_str(&to_json(&r)).unwrap();
    let o = &v[0];
    assert_eq!(o["kind"], "Prohibition");
    assert_eq!(o["modal"], "must not");
    assert_eq!(o["byte_start"], 0);
    assert_eq!(o["byte_end"], 32);
    assert_eq!(o["line_start"], 1);
    assert!(o["section"].is_null());
}

#[test]
fn hostile_input_does_not_panic() {
    let dots = ".".repeat(100_000);
    let mut big = String::from("The contractor shall ");
    big.push_str(&"x ".repeat(50_000));
    let inputs = [
        dots.as_str(),
        big.as_str(),
        "\u{feff}The vendor shall comply.",
        "shall",
        "(((((((((( ))))))) shall.",
        "\r\r\r shall \r",
        "#\n##\n###### \n- \n(a)\n1.\n",
        "e.g. i.e. U.S. No. 5. ...",
    ];
    for input in inputs {
        let _ = check(input);
    }
    let r = check("\u{feff}The vendor shall comply.");
    assert_eq!(
        &"\u{feff}The vendor shall comply."[r[0].byte_start..r[0].byte_end],
        "The vendor shall comply."
    );
    assert_eq!(r[0].byte_start, 3);
}

#[test]
fn dotted_abbreviation_before_sentence_opener_splits() {
    let input = "Goods shall be made in the U.S. The vendor shall certify origin. \
                 Parts must ship from Acme Inc. The offeror must list suppliers. \
                 Use approved media, e.g. The Standard Kit, as the contractor must.";
    let r = check(input);
    let texts: Vec<&str> = r.iter().map(|o| o.text.as_str()).collect();
    assert_eq!(
        texts,
        vec![
            "Goods shall be made in the U.S.",
            "The vendor shall certify origin.",
            "Parts must ship from Acme Inc.",
            "The offeror must list suppliers.",
            "Use approved media, e.g. The Standard Kit, as the contractor must.",
        ]
    );
}

#[test]
fn lettered_section_numbers() {
    let input = "C.3.2 Performance Requirements\n\
                 The contractor shall staff the help desk.\n\
                 C.3.2.1 The contractor must log every call.\n\
                 \n\
                 L-4 Proposal Format\n\
                 Offerors are required to use 12-point type.\n\
                 L-4.1 The offeror shall number every page.\n\
                 F-35 aircraft shall be serviced on site.\n";
    let r = check(input);
    let got: Vec<(&str, Option<&str>)> = r
        .iter()
        .map(|o| (o.text.as_str(), o.section.as_deref()))
        .collect();
    assert_eq!(
        got,
        vec![
            (
                "The contractor shall staff the help desk.",
                Some("C.3.2 Performance Requirements")
            ),
            // The section number is a list marker and is left out of the span.
            (
                "The contractor must log every call.",
                Some("C.3.2 Performance Requirements")
            ),
            (
                "Offerors are required to use 12-point type.",
                Some("L-4 Proposal Format")
            ),
            (
                "The offeror shall number every page.",
                Some("L-4 Proposal Format")
            ),
            // "F-35 aircraft" is not a section number: lower-case word follows.
            (
                "F-35 aircraft shall be serviced on site.",
                Some("L-4 Proposal Format")
            ),
        ]
    );
}

#[test]
fn prohibited_from_and_shall_in_no_event_are_prohibitions() {
    let input = "The vendor is prohibited from reselling data.\n\
                 Subcontractors ARE PROHIBITED FROM storing logs.\n\
                 The vendor shall in no event\ndisclose the key.\n\
                 The vendor is not prohibited from using email.\n";
    let found = rfp_requirements::extract(input);
    let got: Vec<_> = found
        .iter()
        .map(|o| (o.kind, o.modal.as_str(), o.line_start, o.line_end))
        .collect();
    use rfp_requirements::Kind::Prohibition;
    assert_eq!(
        got,
        vec![
            (Prohibition, "is prohibited from", 1, 1),
            (Prohibition, "are prohibited from", 2, 2),
            (Prohibition, "shall in no event", 3, 4),
        ]
    );
    assert_eq!(
        &input[found[2].byte_start..found[2].byte_end],
        "The vendor shall in no event\ndisclose the key."
    );
}
