#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let items = rfp_requirements::extract(s);
        let _ = rfp_requirements::to_json(&items);
        let _ = rfp_requirements::to_csv(&items);
        let _ = rfp_requirements::to_markdown(&items);
    }
});
