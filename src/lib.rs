pub fn is_mandatory(line: &str) -> bool { let l = line.to_lowercase(); l.contains("shall") || l.contains("must") }
#[cfg(test)] mod tests { use super::*; #[test] fn t() { assert!(is_mandatory("Vendor shall comply")); } }
