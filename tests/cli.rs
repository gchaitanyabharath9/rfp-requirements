use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rfp-shall-extractor"))
}

fn temp_file(name: &str, contents: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rfp-shall-extractor-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(name);
    std::fs::write(&p, contents).unwrap();
    p
}

#[test]
fn cli_csv_and_json() {
    let p = temp_file("a.md", "# Scope\nThe vendor shall comply.\n");
    let out = bin().arg(&p).args(["--format", "csv"]).output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(
        s.ends_with("The vendor shall comply.,Requirement,shall,2,2,8,32,Scope\r\n"),
        "{s}"
    );

    let out = bin().arg(&p).output().unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v[0]["section"], "Scope");
}

#[test]
fn cli_errors_exit_2() {
    let p = temp_file("b.txt", "x");
    let bad_format = bin().arg(&p).args(["--format", "xml"]).output().unwrap();
    assert_eq!(bad_format.status.code(), Some(2));
    let missing = bin()
        .arg(p.with_file_name("does-not-exist.txt"))
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(2));
    let no_args = bin().output().unwrap();
    assert_eq!(no_args.status.code(), Some(2));

    let bad_utf8 = p.with_file_name("bad.txt");
    std::fs::write(&bad_utf8, [0xff, 0xfe, b's', 0x80]).unwrap();
    let out = bin().arg(&bad_utf8).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn cli_markdown_dedup_advisory() {
    let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/sample-sections.md");
    let out = bin()
        .arg(sample)
        .args(["--format", "md", "--dedup", "--advisory"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    let rows: Vec<&str> = s.lines().collect();
    assert_eq!(rows[0], "| ID | Kind | Modal | Text | Section | Lines |");
    assert_eq!(rows.len(), 2 + 5, "{s}");
    assert!(rows[2].ends_with("| C.3.2 Help Desk | 3; also 10 |"), "{s}");
    assert!(
        rows[4].contains("| The vendor shall report monthly. |"),
        "{s}"
    );
    assert!(rows[5].contains("| Recommendation | should |"), "{s}");
    assert!(rows[6].contains("| Permission | may |") && rows[6].contains("L-4 Proposal Format"));

    let out = bin()
        .arg(sample)
        .args(["--format", "csv", "--dedup"])
        .output()
        .unwrap();
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.starts_with("id,text,"));
    assert!(s.lines().next().unwrap().ends_with(",section,also_at"));
    assert!(
        s.lines().nth(1).unwrap().ends_with(",C.3.2 Help Desk,10"),
        "{s}"
    );
}

#[test]
fn cli_context_json_and_flag_errors() {
    let p = temp_file("c.txt", "Intro.\nThe vendor shall comply.\nOutro.\n");
    let out = bin().arg(&p).args(["--context", "1"]).output().unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v[0]["context"]["before"][0], "Intro.");
    assert_eq!(v[0]["context"]["after"][0], "Outro.");
    assert!(v[0]["id"].as_str().unwrap().starts_with("REQ-"));

    for bad in [
        vec!["--context", "x"],
        vec!["--context", "-1"],
        vec!["--context", "5000"],
        vec!["--context"],
        vec!["--context", "2", "--format", "csv"],
    ] {
        let out = bin().arg(&p).args(&bad).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{bad:?}");
        assert!(!out.stderr.is_empty());
    }
    // --context 0 is allowed with any format.
    let out = bin()
        .arg(&p)
        .args(["--context", "0", "--format", "markdown"])
        .output()
        .unwrap();
    assert!(out.status.success());
}
