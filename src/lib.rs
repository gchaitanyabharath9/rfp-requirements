//! Extract obligation statements ("shall", "must", "is required to", ...) from
//! plain-text or Markdown RFP documents, with exact line and byte citations.
//!
//! All offsets are byte offsets into the original input, so for every result
//! `&input[byte_start..byte_end]` is the exact original span of the sentence.
//!
//! ```
//! let input = "C.3.2 Help Desk\nThe contractor shall answer calls.\n";
//! for o in rfp_requirements::extract(input) {
//!     assert_eq!(&input[o.byte_start..o.byte_end], "The contractor shall answer calls.");
//!     assert_eq!(o.section.as_deref(), Some("C.3.2 Help Desk"));
//!     assert_eq!(o.line_start, 2);
//! }
//! ```
//!
//! Optional behaviour (should/may classification, context lines,
//! de-duplication) is enabled through [`ExtraOptions`] and [`extract_ext`].
//! Results can be rendered with [`to_json`], [`to_csv`], [`to_csv_with_ids`]
//! and [`to_markdown`].

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use serde::Serialize;

/// What an obligation sentence asks for.
///
/// `Recommendation` and `Permission` are only produced when
/// [`ExtraOptions::advisory`] is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub enum Kind {
    /// Something that must be done ("shall", "must", "is required to").
    Requirement,
    /// Something that must not be done ("shall not", "must not", "will not",
    /// "shall in no event", "is/are prohibited from", and "may not" when
    /// advisory classification is on).
    Prohibition,
    /// Something that is recommended ("should", "should not"). Opt-in.
    Recommendation,
    /// Something that is allowed ("may"). Opt-in.
    Permission,
}

impl Kind {
    /// The variant name as used in CSV, Markdown and JSON output.
    ///
    /// ```
    /// assert_eq!(rfp_requirements::Kind::Prohibition.as_str(), "Prohibition");
    /// ```
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Requirement => "Requirement",
            Kind::Prohibition => "Prohibition",
            Kind::Recommendation => "Recommendation",
            Kind::Permission => "Permission",
        }
    }
}

/// One obligation sentence found in the input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Obligation {
    /// Stable requirement id; see [`requirement_id`].
    pub id: String,
    /// Sentence text with whitespace runs collapsed to single spaces.
    pub text: String,
    /// Requirement, prohibition, or (opt-in) recommendation / permission.
    pub kind: Kind,
    /// The matched modal in lower case, e.g. `"shall not"`.
    pub modal: String,
    /// 1-based line of the first byte of the sentence.
    pub line_start: usize,
    /// 1-based line of the last byte of the sentence.
    pub line_end: usize,
    /// Byte offset of the sentence start in the original input.
    pub byte_start: usize,
    /// Byte offset one past the sentence end in the original input.
    pub byte_end: usize,
    /// Nearest preceding section heading, if any.
    pub section: Option<String>,
    /// Surrounding lines, when [`ExtraOptions::context_lines`] is above zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<Context>,
    /// Other places with the same sentence text, when
    /// [`ExtraOptions::dedup`] is on. Empty otherwise.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also_at: Vec<Location>,
}

/// Lines around an obligation, without their line terminators.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Context {
    /// Up to N lines before `line_start`, in document order.
    pub before: Vec<String>,
    /// Up to N lines after `line_end`, in document order.
    pub after: Vec<String>,
}

/// Another occurrence of a de-duplicated obligation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Location {
    /// Requirement id of this occurrence (differs when the section differs).
    pub id: String,
    /// 1-based line of the first byte of the occurrence.
    pub line_start: usize,
    /// 1-based line of the last byte of the occurrence.
    pub line_end: usize,
    /// Byte offset of the occurrence start in the original input.
    pub byte_start: usize,
    /// Byte offset one past the occurrence end in the original input.
    pub byte_end: usize,
    /// Nearest preceding section heading of the occurrence, if any.
    pub section: Option<String>,
}

/// Extraction settings.
#[derive(Debug, Clone)]
pub struct Options {
    /// Subjects for which `"the <subject> will"` counts as an obligation.
    /// Compared case-insensitively. Default: contractor, offeror, vendor.
    pub will_subjects: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            will_subjects: vec!["contractor".into(), "offeror".into(), "vendor".into()],
        }
    }
}

/// Optional behaviour, all off by default.
///
/// ```
/// let mut extra = rfp_requirements::ExtraOptions::default();
/// extra.advisory = true;
/// extra.context_lines = 1;
/// extra.dedup = true;
/// ```
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct ExtraOptions {
    /// Also report "should" / "should not" as [`Kind::Recommendation`],
    /// "may" as [`Kind::Permission`] and "may not" as [`Kind::Prohibition`].
    /// Only used when a sentence has no shall/must/required/will modal.
    /// Capitalised "May" is skipped (it is often the month); "MAY" counts.
    pub advisory: bool,
    /// Number of lines of context to attach before and after each result.
    pub context_lines: usize,
    /// Report each distinct sentence text once; later occurrences are listed
    /// in [`Obligation::also_at`] of the first one.
    pub dedup: bool,
}

/// Extract obligations using default options.
///
/// ```
/// let found = rfp_requirements::extract("# Scope\nThe vendor shall comply.\n");
/// assert_eq!(found.len(), 1);
/// assert_eq!(found[0].modal, "shall");
/// assert_eq!(found[0].section.as_deref(), Some("Scope"));
/// assert_eq!((found[0].byte_start, found[0].byte_end), (8, 32));
/// ```
pub fn extract(input: &str) -> Vec<Obligation> {
    extract_with(input, &Options::default())
}

/// Extract obligations using the given options.
///
/// ```
/// use rfp_requirements::{extract_with, Options};
/// let opts = Options { will_subjects: vec!["agency".into()] };
/// let found = extract_with("The agency will pay invoices.", &opts);
/// assert_eq!(found[0].modal, "will");
/// ```
pub fn extract_with(input: &str, opts: &Options) -> Vec<Obligation> {
    extract_ext(input, opts, &ExtraOptions::default())
}

/// Extract obligations with options and optional behaviour.
///
/// ```
/// use rfp_requirements::{extract_ext, ExtraOptions, Kind, Options};
/// let input = "# A\nThe vendor shall log calls.\nThe vendor may use email.\n\n\
///              Section B\nThe vendor shall log calls.\n";
/// let mut extra = ExtraOptions::default();
/// extra.advisory = true;
/// extra.dedup = true;
/// let found = extract_ext(input, &Options::default(), &extra);
/// assert_eq!(found.len(), 2);
/// assert_eq!(found[0].also_at[0].section.as_deref(), Some("Section B"));
/// assert_eq!(found[1].kind, Kind::Permission);
/// ```
pub fn extract_ext(input: &str, opts: &Options, extra: &ExtraOptions) -> Vec<Obligation> {
    let lines = split_lines(input);
    let line_starts: Vec<usize> = lines.iter().map(|l| l.start).collect();
    let mut out = Vec::new();

    for block in build_blocks(input, &lines, opts) {
        let text = &input[block.start..block.end];
        for (s, e) in split_sentences(text) {
            let span = &text[s..e];
            let found = find_modal(span, opts).or_else(|| {
                if extra.advisory {
                    find_advisory(span)
                } else {
                    None
                }
            });
            if let Some((kind, modal)) = found {
                let byte_start = block.start + s;
                let byte_end = block.start + e;
                let text = normalize_ws(span);
                let line_start = line_of(&line_starts, byte_start);
                let line_end = line_of(&line_starts, byte_end - 1);
                let context = (extra.context_lines > 0)
                    .then(|| context_for(input, &lines, line_start, line_end, extra.context_lines));
                out.push(Obligation {
                    id: requirement_id(block.section.as_deref(), &text),
                    text,
                    kind,
                    modal: modal.to_string(),
                    line_start,
                    line_end,
                    byte_start,
                    byte_end,
                    section: block.section.clone(),
                    context,
                    also_at: Vec::new(),
                });
            }
        }
    }
    if extra.dedup {
        out = dedup(out);
    }
    out
}

/// Stable requirement id for a sentence: `REQ-` followed by 12 lower-case
/// hex digits of a 64-bit FNV-1a hash of the section heading and the
/// whitespace-normalised sentence text.
///
/// The id does not depend on the position in the file, so it survives edits
/// elsewhere in the document. It changes when the sentence text or its
/// section heading changes. Identical sentences under the same heading get
/// the same id.
///
/// ```
/// let found = rfp_requirements::extract("# Scope\nThe vendor shall comply.\n");
/// assert_eq!(
///     found[0].id,
///     rfp_requirements::requirement_id(Some("Scope"), "The vendor shall comply.")
/// );
/// assert!(found[0].id.starts_with("REQ-") && found[0].id.len() == 16);
/// ```
pub fn requirement_id(section: Option<&str>, text: &str) -> String {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut h = OFFSET;
    let section_bytes = section.unwrap_or("").bytes();
    // 0x1f (unit separator) keeps ("ab", "c") apart from ("a", "bc").
    for b in section_bytes.chain([0x1f]).chain(text.bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(PRIME);
    }
    format!("REQ-{:012x}", h >> 16)
}

fn context_for(
    input: &str,
    lines: &[Line],
    line_start: usize,
    line_end: usize,
    n: usize,
) -> Context {
    let text = |l: &Line| {
        input[l.start..l.end]
            .strip_prefix('\u{feff}')
            .unwrap_or(&input[l.start..l.end])
            .to_string()
    };
    let first = (line_start - 1).saturating_sub(n);
    let last = (line_end + n).min(lines.len());
    Context {
        before: lines[first..line_start - 1].iter().map(text).collect(),
        after: lines[line_end.min(last)..last].iter().map(text).collect(),
    }
}

fn dedup(items: Vec<Obligation>) -> Vec<Obligation> {
    let mut out: Vec<Obligation> = Vec::with_capacity(items.len());
    let mut first: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for o in items {
        if let Some(&i) = first.get(&o.text) {
            out[i].also_at.push(Location {
                id: o.id,
                line_start: o.line_start,
                line_end: o.line_end,
                byte_start: o.byte_start,
                byte_end: o.byte_end,
                section: o.section,
            });
        } else {
            first.insert(o.text.clone(), out.len());
            out.push(o);
        }
    }
    out
}

/// Render results as pretty-printed JSON (an array of objects).
///
/// `context` and `also_at` are only present when they have content.
///
/// ```
/// let found = rfp_requirements::extract("The vendor must not resell data.");
/// let json = rfp_requirements::to_json(&found);
/// assert!(json.contains("\"kind\": \"Prohibition\""));
/// ```
pub fn to_json(items: &[Obligation]) -> String {
    serde_json::to_string_pretty(items).expect("serializing plain structs cannot fail")
}

/// Render results as RFC 4180 CSV with a header row and CRLF line endings.
///
/// Columns: `text,kind,modal,line_start,line_end,byte_start,byte_end,section`.
/// See [`to_csv_with_ids`] for the id and duplicate-location columns.
///
/// A field that a spreadsheet would read as a formula (starting `=`, `+`, `-`
/// or `@`) is written with a leading `'`. JSON output keeps the original text.
///
/// ```
/// let found = rfp_requirements::extract("The vendor shall comply.");
/// let csv = rfp_requirements::to_csv(&found);
/// assert!(csv.ends_with("The vendor shall comply.,Requirement,shall,1,1,0,24,\r\n"));
/// ```
pub fn to_csv(items: &[Obligation]) -> String {
    csv_impl(items, false, false)
}

/// Render results as CSV with an `id` column first and, if `also_at_column`
/// is true, an `also_at` column last listing duplicate locations as line
/// ranges separated by `;` (for example `12;20-21`).
///
/// ```
/// let found = rfp_requirements::extract("The vendor shall comply.");
/// let csv = rfp_requirements::to_csv_with_ids(&found, false);
/// assert!(csv.starts_with("id,text,kind,"));
/// assert!(csv.contains(&found[0].id));
/// ```
pub fn to_csv_with_ids(items: &[Obligation], also_at_column: bool) -> String {
    csv_impl(items, true, also_at_column)
}

fn csv_impl(items: &[Obligation], id: bool, also_at: bool) -> String {
    let mut out = String::new();
    if id {
        out.push_str("id,");
    }
    out.push_str("text,kind,modal,line_start,line_end,byte_start,byte_end,section");
    if also_at {
        out.push_str(",also_at");
    }
    out.push_str("\r\n");
    for o in items {
        let mut fields = Vec::with_capacity(10);
        if id {
            fields.push(csv_field(&o.id));
        }
        fields.extend([
            csv_field(&o.text),
            o.kind.as_str().to_string(),
            csv_field(&o.modal),
            o.line_start.to_string(),
            o.line_end.to_string(),
            o.byte_start.to_string(),
            o.byte_end.to_string(),
            csv_field(o.section.as_deref().unwrap_or("")),
        ]);
        if also_at {
            let locs: Vec<String> = o
                .also_at
                .iter()
                .map(|l| line_range(l.line_start, l.line_end))
                .collect();
            fields.push(csv_field(&locs.join(";")));
        }
        out.push_str(&fields.join(","));
        out.push_str("\r\n");
    }
    out
}

/// Render results as a Markdown (GitHub-flavoured) table with columns
/// ID, Kind, Modal, Text, Section and Lines. Pipes and backslashes in cells
/// are escaped. Duplicate locations are appended to the Lines cell.
///
/// ```
/// let found = rfp_requirements::extract("# Scope\nThe vendor shall comply.\n");
/// let md = rfp_requirements::to_markdown(&found);
/// assert!(md.starts_with("| ID | Kind | Modal | Text | Section | Lines |\n"));
/// assert!(md.contains("| Requirement | shall | The vendor shall comply. | Scope | 2 |"));
/// ```
pub fn to_markdown(items: &[Obligation]) -> String {
    let mut out =
        String::from("| ID | Kind | Modal | Text | Section | Lines |\n|---|---|---|---|---|---|\n");
    for o in items {
        let mut lines = line_range(o.line_start, o.line_end);
        if !o.also_at.is_empty() {
            let more: Vec<String> = o
                .also_at
                .iter()
                .map(|l| line_range(l.line_start, l.line_end))
                .collect();
            lines.push_str("; also ");
            lines.push_str(&more.join(", "));
        }
        let cells = [
            md_cell(&o.id),
            o.kind.as_str().to_string(),
            md_cell(&o.modal),
            md_cell(&o.text),
            md_cell(o.section.as_deref().unwrap_or("")),
            lines,
        ];
        out.push_str("| ");
        out.push_str(&cells.join(" | "));
        out.push_str(" |\n");
    }
    out
}

fn md_cell(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' | '|' => {
                out.push('\\');
                out.push(c);
            }
            '\r' | '\n' => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}

fn line_range(start: usize, end: usize) -> String {
    if start == end {
        start.to_string()
    } else {
        format!("{start}-{end}")
    }
}

/// A spreadsheet reads a cell starting with one of these as a formula, so
/// such a field gets a leading single quote (OWASP "CSV Injection").
fn csv_field(s: &str) -> String {
    const FORMULA_STARTS: [char; 10] = [
        '=', '+', '-', '@', '\t', '\r', '\u{FF1D}', '\u{FF0B}', '\u{FF0D}', '\u{FF20}',
    ];
    let guarded;
    let s = if s.starts_with(FORMULA_STARTS) {
        guarded = format!("'{s}");
        guarded.as_str()
    } else {
        s
    };
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn line_of(line_starts: &[usize], byte: usize) -> usize {
    // Number of lines starting at or before `byte` == 1-based line number.
    line_starts.partition_point(|&s| s <= byte)
}

// ---------------------------------------------------------------- lines

#[derive(Debug, Clone, Copy)]
struct Line {
    /// Byte offset of the first byte of the line.
    start: usize,
    /// Byte offset of the end of line content (before `\r\n` or `\n`).
    end: usize,
}

fn split_lines(input: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut start = 0;
    for (i, b) in input.bytes().enumerate() {
        if b == b'\n' {
            let end = if i > start && input.as_bytes()[i - 1] == b'\r' {
                i - 1
            } else {
                i
            };
            lines.push(Line { start, end });
            start = i + 1;
        }
    }
    if start < input.len() {
        lines.push(Line {
            start,
            end: input.len(),
        });
    }
    lines
}

enum LineClass {
    Blank,
    Heading(String),
    /// Starts a new block; content begins at the given byte offset.
    Item(usize),
    /// Continues the current block (or starts one); content begins at offset.
    Text(usize),
}

fn classify(input: &str, line: Line, opts: &Options) -> LineClass {
    let mut start = line.start;
    if start == 0 && input.starts_with('\u{feff}') {
        start = '\u{feff}'.len_utf8().min(line.end);
    }
    let raw = &input[start..line.end];
    let trimmed = raw.trim_start();
    let content_start = start + (raw.len() - trimmed.len());
    let trimmed = trimmed.trim_end();
    if trimmed.is_empty() {
        return LineClass::Blank;
    }

    // Markdown ATX heading: "# Title", "## Title ##"
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) {
        let rest = &trimmed[hashes..];
        if rest.is_empty() || rest.starts_with([' ', '\t']) {
            let title = rest.trim().trim_end_matches('#').trim_end();
            return LineClass::Heading(title.to_string());
        }
    }

    let has_modal = find_modal(trimmed, opts).is_some();
    let ends_like_sentence = trimmed.ends_with(['.', '!', '?', ';', ':', ',']);

    // "SECTION C - ..." / "Section 3: Scope"
    if (trimmed.starts_with("SECTION ") || trimmed.starts_with("Section "))
        && !has_modal
        && !trimmed.ends_with(['.', '!', '?', ';', ','])
        && trimmed.len() <= 120
    {
        return LineClass::Heading(trimmed.to_string());
    }

    // ALL-CAPS line such as "STATEMENT OF WORK".
    let letters = trimmed.chars().filter(|c| c.is_alphabetic()).count();
    if letters >= 2
        && !trimmed.chars().any(|c| c.is_lowercase())
        && !has_modal
        && !ends_like_sentence
        && trimmed.len() <= 100
    {
        return LineClass::Heading(trimmed.to_string());
    }

    if let Some(marker_len) = list_marker_len(trimmed) {
        let after = &trimmed[marker_len..];
        let body = after.trim_start();
        let body_start = content_start + marker_len + (after.len() - body.len());

        // Numbered heading: "3.2 Security Requirements", "4. Scope"
        if is_section_number(&trimmed[..marker_len])
            && !has_modal
            && !ends_like_sentence
            && body.chars().next().is_some_and(|c| c.is_uppercase())
            && body.split_whitespace().count() <= 12
        {
            return LineClass::Heading(trimmed.to_string());
        }
        return LineClass::Item(body_start);
    }

    LineClass::Text(content_start)
}

/// Length in bytes of a list / numbering marker at the start of `s`
/// (the marker must be followed by whitespace or end of line).
fn list_marker_len(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let followed_by_space = |n: usize| n == b.len() || b[n] == b' ' || b[n] == b'\t';

    // Bullets
    for bullet in ["-", "*", "+", "\u{2022}"] {
        if s.starts_with(bullet) && followed_by_space(bullet.len()) {
            return Some(bullet.len());
        }
    }

    // "(a)", "(iv)", "(12)"
    if b.first() == Some(&b'(') {
        if let Some(close) = s[1..].find(')') {
            let inner = &s[1..1 + close];
            if is_enumerator(inner) && followed_by_space(close + 2) {
                return Some(close + 2);
            }
        }
        return None;
    }

    // "a)", "iv)", "12)"
    if let Some(close) = s.find(')') {
        let inner = &s[..close];
        if is_enumerator(inner) && followed_by_space(close + 1) {
            return Some(close + 1);
        }
    }

    // "1.", "3.2", "3.2.1", "3.2.", "a." -- a bare integer ("30 days") is not a marker.
    let digits_and_dots = b
        .iter()
        .take_while(|c| c.is_ascii_digit() || **c == b'.')
        .count();
    if digits_and_dots > 0 {
        let m = &s[..digits_and_dots];
        let valid = m.as_bytes()[0].is_ascii_digit()
            && m.contains('.')
            && !m.contains("..")
            && m.split('.').filter(|p| !p.is_empty()).all(|p| p.len() <= 3);
        if valid && followed_by_space(digits_and_dots) {
            return Some(digits_and_dots);
        }
        return None;
    }
    if let Some(n) = alpha_section_len(s) {
        return Some(n);
    }
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b'.' && followed_by_space(2) {
        return Some(2);
    }
    None
}

/// Length of a lettered section number such as `C.3.2`, `C.3.2.`, `L-4` or
/// `AB-12.1` at the start of `s`. It must be followed by end of line or by
/// whitespace and an upper-case letter, so "F-35 aircraft" is not a marker.
fn alpha_section_len(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let letters = b.iter().take_while(|c| c.is_ascii_uppercase()).count();
    if !(1..=2).contains(&letters) || !matches!(b.get(letters), Some(b'.' | b'-')) {
        return None;
    }
    let mut i = letters;
    let mut groups = 0;
    // One or more separator+digits groups; the first separator may be '-' or '.',
    // later ones must be '.'.
    while i < b.len() && (b[i] == b'.' || (b[i] == b'-' && groups == 0)) {
        let digits = b[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 || digits > 3 {
            break;
        }
        i += 1 + digits;
        groups += 1;
    }
    if groups == 0 {
        return None;
    }
    if b.get(i) == Some(&b'.') {
        i += 1; // trailing period: "C.3."
    }
    let rest = &s[i..];
    if rest.is_empty() {
        return Some(i);
    }
    let body = rest.trim_start_matches([' ', '\t']);
    if body.len() == rest.len() {
        return None; // not followed by whitespace
    }
    match body.chars().next() {
        None => Some(i),
        Some(c) if c.is_uppercase() => Some(i),
        Some(_) => None,
    }
}

/// Whether a list marker is a section number ("3.2", "C.3.2", "L-4") that can
/// introduce a heading.
fn is_section_number(m: &str) -> bool {
    m.bytes().all(|c| c.is_ascii_digit() || c == b'.') || alpha_section_len(m) == Some(m.len())
}

fn is_enumerator(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let all_digits = s.len() <= 3 && s.bytes().all(|c| c.is_ascii_digit());
    let single_letter = s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic();
    let roman = s.len() <= 5 && s.bytes().all(|c| b"ivxlcIVXLC".contains(&c));
    all_digits || single_letter || roman
}

// ---------------------------------------------------------------- blocks

struct Block {
    start: usize,
    end: usize,
    section: Option<String>,
}

fn build_blocks(input: &str, lines: &[Line], opts: &Options) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut section: Option<String> = None;
    let mut current: Option<Block> = None;

    for &line in lines {
        match classify(input, line, opts) {
            LineClass::Blank => blocks.extend(current.take()),
            LineClass::Heading(h) => {
                blocks.extend(current.take());
                section = if h.is_empty() { None } else { Some(h) };
            }
            LineClass::Item(start) => {
                blocks.extend(current.take());
                current = Some(Block {
                    start,
                    end: line.end.max(start),
                    section: section.clone(),
                });
            }
            LineClass::Text(start) => match current.as_mut() {
                Some(b) => b.end = line.end,
                None => {
                    current = Some(Block {
                        start,
                        end: line.end,
                        section: section.clone(),
                    })
                }
            },
        }
    }
    blocks.extend(current);
    blocks
}

// ---------------------------------------------------------------- sentences

const ABBREVIATIONS: &[&str] = &[
    "mr", "mrs", "ms", "dr", "st", "vs", "inc", "ltd", "co", "corp", "jr", "sr", "sec", "art",
    "para", "fig", "approx", "dept", "govt", "ref", "vol", "pp", "pg", "ch", "cf", "al", "min",
    "max", "est", "attn",
];

/// Split `text` into sentence spans (byte ranges into `text`), trimmed of
/// surrounding whitespace. Empty spans are dropped.
fn split_sentences(text: &str) -> Vec<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut raw = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if matches!(b, b'.' | b'!' | b'?') {
            // `i` is a char boundary: ASCII bytes never occur inside multibyte chars.
            let mut j = i + 1;
            while let Some(c) = text[j..].chars().next() {
                if matches!(
                    c,
                    '.' | '!' | '?' | ')' | ']' | '"' | '\'' | '\u{201d}' | '\u{2019}'
                ) {
                    j += c.len_utf8();
                } else {
                    break;
                }
            }
            let boundary = match text[j..].chars().next() {
                None => true,
                Some(c) => c.is_whitespace(),
            };
            if boundary && !(b == b'.' && period_is_not_terminal(text, i, j)) {
                raw.push((start, j));
                start = j;
            }
            i = j;
            continue;
        }
        i += 1;
    }
    if start < bytes.len() {
        raw.push((start, bytes.len()));
    }

    raw.into_iter()
        .filter_map(|(s, e)| {
            let seg = &text[s..e];
            let lead = seg.len() - seg.trim_start().len();
            let trail = seg.len() - seg.trim_end().len();
            let (s, e) = (s + lead, e - trail);
            (s < e).then_some((s, e))
        })
        .collect()
}

/// Decide whether the period at byte `dot` (with trailing punctuation ending
/// at `after`) is part of an abbreviation rather than a sentence end.
fn period_is_not_terminal(text: &str, dot: usize, after: usize) -> bool {
    let next = text[after..].trim_start().chars().next();
    let Some(next) = next else {
        return false; // end of block
    };
    if next.is_lowercase() {
        return true;
    }

    let before = &text[..dot];
    let word_start = before
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_whitespace())
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    let word = before[word_start..].trim_start_matches(['(', '[', '"', '\'', '\u{201c}']);
    if word.is_empty() {
        return false;
    }
    let lower = word.to_ascii_lowercase();
    let next_opens_sentence = opens_sentence(&text[after..]);
    if ABBREVIATIONS.contains(&lower.as_str()) {
        // "Acme Inc. The vendor ..." -- a company suffix can end a sentence.
        return !(COMPANY_SUFFIXES.contains(&lower.as_str()) && next_opens_sentence);
    }
    if (lower == "no" || lower == "nos") && next.is_ascii_digit() {
        return true;
    }
    // Dotted abbreviations: "e.g", "i.e", "U.S", "Ph.D"
    if word.contains('.')
        && word
            .split('.')
            .all(|p| (1..=3).contains(&p.len()) && p.chars().all(|c| c.is_alphabetic()))
    {
        // "... in the U.S. The vendor ..." -- a dotted abbreviation ends the
        // sentence when the next word is a common sentence opener. "e.g." and
        // "i.e." never end a sentence.
        return !(next_opens_sentence && lower != "e.g" && lower != "i.e");
    }
    false
}

/// Abbreviations that often end a sentence ("... supplied by Acme Inc.").
const COMPANY_SUFFIXES: &[&str] = &["inc", "ltd", "co", "corp"];

/// Capitalised words that usually start a new sentence rather than continue a
/// proper noun after an abbreviation ("U.S. The" splits, "U.S. Government" does not).
const SENTENCE_OPENERS: &[&str] = &[
    "The",
    "A",
    "An",
    "This",
    "These",
    "That",
    "Those",
    "Each",
    "Every",
    "All",
    "Any",
    "If",
    "In",
    "It",
    "Its",
    "Our",
    "Their",
    "They",
    "We",
    "You",
    "Such",
    "Offerors",
    "Contractors",
    "Vendors",
    "Bidders",
];

/// Whether `rest` (the text after a period) starts with a sentence-opening word.
fn opens_sentence(rest: &str) -> bool {
    let rest = rest.trim_start();
    let word_len = rest
        .find(|c: char| !c.is_alphabetic())
        .unwrap_or(rest.len());
    SENTENCE_OPENERS.contains(&&rest[..word_len])
}

// ---------------------------------------------------------------- modals

/// Find the first obligation modal in `s`. Whole-word, case-insensitive.
fn find_modal(s: &str, opts: &Options) -> Option<(Kind, &'static str)> {
    let words: Vec<&str> = s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let eq = |i: usize, w: &str| words.get(i).is_some_and(|x| x.eq_ignore_ascii_case(w));

    for i in 0..words.len() {
        if eq(i, "shall") {
            return Some(if eq(i + 1, "not") {
                (Kind::Prohibition, "shall not")
            } else if eq(i + 1, "in") && eq(i + 2, "no") && eq(i + 3, "event") {
                (Kind::Prohibition, "shall in no event")
            } else {
                (Kind::Requirement, "shall")
            });
        }
        if eq(i, "must") {
            return Some(if eq(i + 1, "not") {
                (Kind::Prohibition, "must not")
            } else {
                (Kind::Requirement, "must")
            });
        }
        if eq(i + 1, "required") && eq(i + 2, "to") {
            if eq(i, "is") {
                return Some((Kind::Requirement, "is required to"));
            }
            if eq(i, "are") {
                return Some((Kind::Requirement, "are required to"));
            }
        }
        if eq(i + 1, "prohibited") && eq(i + 2, "from") {
            if eq(i, "is") {
                return Some((Kind::Prohibition, "is prohibited from"));
            }
            if eq(i, "are") {
                return Some((Kind::Prohibition, "are prohibited from"));
            }
        }
        if eq(i, "will")
            && i >= 2
            && eq(i - 2, "the")
            && opts
                .will_subjects
                .iter()
                .any(|subj| words[i - 1].eq_ignore_ascii_case(subj))
        {
            return Some(if eq(i + 1, "not") {
                (Kind::Prohibition, "will not")
            } else {
                (Kind::Requirement, "will")
            });
        }
    }
    None
}

/// Find the first "should" / "may" modal in `s` (opt-in advisory forms).
fn find_advisory(s: &str) -> Option<(Kind, &'static str)> {
    let words: Vec<&str> = s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let not_at = |i: usize| words.get(i).is_some_and(|x| x.eq_ignore_ascii_case("not"));
    for (i, w) in words.iter().enumerate() {
        if w.eq_ignore_ascii_case("should") {
            return Some(if not_at(i + 1) {
                (Kind::Recommendation, "should not")
            } else {
                (Kind::Recommendation, "should")
            });
        }
        // "May" is skipped: it is often the month.
        if *w == "may" || *w == "MAY" {
            return Some(if not_at(i + 1) {
                (Kind::Prohibition, "may not")
            } else {
                (Kind::Permission, "may")
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_markers() {
        assert_eq!(list_marker_len("1. The"), Some(2));
        assert_eq!(list_marker_len("(a) The"), Some(3));
        assert_eq!(list_marker_len("a) The"), Some(2));
        assert_eq!(list_marker_len("3.2.1 The"), Some(5));
        assert_eq!(list_marker_len("- item"), Some(1));
        assert_eq!(list_marker_len("30 days"), None);
        assert_eq!(list_marker_len("(see attached) x"), None);
        assert_eq!(list_marker_len("-5 degrees"), None);
        assert_eq!(list_marker_len("C.3.2 Scope"), Some(5));
        assert_eq!(list_marker_len("C.3.2. Scope"), Some(6));
        assert_eq!(list_marker_len("L-4 Format"), Some(3));
        assert_eq!(list_marker_len("AB-12.1 Title"), Some(7));
        assert_eq!(list_marker_len("F-35 aircraft"), None);
        assert_eq!(list_marker_len("U.S. law"), None);
        assert_eq!(list_marker_len("C.3.2x Scope"), None);
    }

    #[test]
    fn sentence_split_abbreviations() {
        let t = "Use e.g. a pen. Then No. 5 applies. Done";
        let spans: Vec<&str> = split_sentences(t).iter().map(|&(s, e)| &t[s..e]).collect();
        assert_eq!(
            spans,
            vec!["Use e.g. a pen.", "Then No. 5 applies.", "Done"]
        );
    }
}
