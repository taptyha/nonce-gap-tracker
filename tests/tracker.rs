use std::io::Cursor;

use nonce_gap_tracker::{load_transactions, parse_line, report_for_address};

#[test]
fn parses_one_record() {
    let record = parse_line(r#"{"address":"0xABC","nonce":7}"#).unwrap().unwrap();
    assert_eq!(record.address, "0xabc");
    assert_eq!(record.nonce, 7);
}

#[test]
fn finds_gaps_and_duplicates() {
    let data = r#"{"address":"0xabc","nonce":0}
{"address":"0xabc","nonce":1}
{"address":"0xabc","nonce":1}
{"address":"0xabc","nonce":4}
{"address":"0xdef","nonce":2}
"#;
    let records = load_transactions(Cursor::new(data.as_bytes())).unwrap();
    let report = report_for_address(&records, "0xABC");
    assert_eq!(report.first, Some(0));
    assert_eq!(report.last, Some(4));
    assert_eq!(report.observed, 4);
    assert_eq!(report.duplicates, vec![1]);
    assert_eq!(report.missing, vec![2, 3]);
    assert!(!report.is_clean());
}

#[test]
fn clean_sequence_has_no_gaps() {
    let data = r#"{"address":"0xabc","nonce":3}
{"address":"0xabc","nonce":4}
{"address":"0xabc","nonce":5}
"#;
    let records = load_transactions(Cursor::new(data.as_bytes())).unwrap();
    let report = report_for_address(&records, "0xabc");
    assert!(report.is_clean());
    assert_eq!(report.missing, Vec::<u64>::new());
}
