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
