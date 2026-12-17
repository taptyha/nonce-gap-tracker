use std::io::Cursor;

use nonce_gap_tracker::{load_transactions, report_for_address};

#[test]
fn missing_address_has_empty_range() {
    let data = r#"{"address":"0xabc","nonce":0}
"#;
    let records = load_transactions(Cursor::new(data.as_bytes())).unwrap();
    let report = report_for_address(&records, "0xdef");
    assert_eq!(report.first, None);
    assert_eq!(report.last, None);
    assert_eq!(report.observed, 0);
    assert!(report.is_clean());
}

#[test]
fn single_nonce_is_clean() {
    let data = r#"{"address":"0xabc","nonce":9}
"#;
    let records = load_transactions(Cursor::new(data.as_bytes())).unwrap();
    let report = report_for_address(&records, "0xabc");
    assert_eq!(report.first, Some(9));
    assert_eq!(report.last, Some(9));
    assert!(report.is_clean());
}

#[test]
fn duplicate_at_edge_is_reported() {
    let data = r#"{"address":"0xabc","nonce":2}
{"address":"0xabc","nonce":2}
{"address":"0xabc","nonce":3}
"#;
    let records = load_transactions(Cursor::new(data.as_bytes())).unwrap();
    let report = report_for_address(&records, "0xabc");
    assert_eq!(report.duplicates, vec![2]);
    assert!(report.missing.is_empty());
}
