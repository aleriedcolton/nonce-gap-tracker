use nonce_tracker::{analyze, parse_json_line, ParseError, TxRecord};

fn record(address: &str, nonce: u64) -> TxRecord {
    TxRecord {
        address: address.to_string(),
        nonce,
        tx_hash: None,
    }
}

#[test]
fn parses_flat_json_line() {
    let line = r#"{"address":"0xabc","nonce":7,"tx_hash":"0xdead"}"#;
    let record = parse_json_line(line).expect("line should parse");
    assert_eq!(record.address, "0xabc");
    assert_eq!(record.nonce, 7);
    assert_eq!(record.tx_hash.as_deref(), Some("0xdead"));
}

#[test]
fn rejects_missing_nonce() {
    let line = r#"{"address":"0xabc","tx_hash":"0xdead"}"#;
    assert!(matches!(
        parse_json_line(line),
        Err(ParseError::MissingField(name)) if name == "nonce"
    ));
}

#[test]
fn reports_gap_and_duplicate() {
    let records = vec![
        record("0xabc", 0),
        record("0xabc", 1),
        record("0xabc", 3),
        record("0xabc", 3),
        record("0xdef", 0),
    ];
    let report = analyze(&records, "0xABC", 0);
    assert_eq!(report.observed, 4);
    assert_eq!(report.gaps.len(), 1);
    assert_eq!(report.gaps[0].start, 2);
    assert_eq!(report.gaps[0].end, 2);
    assert_eq!(report.duplicates, vec![(3, 2)]);
    assert!(report.has_findings());
}

#[test]
fn honors_start_nonce() {
    let records = vec![record("0xabc", 5), record("0xabc", 7)];
    let report = analyze(&records, "0xabc", 5);
    assert_eq!(report.gaps.len(), 1);
    assert_eq!(report.gaps[0].start, 6);
    assert_eq!(report.gaps[0].end, 6);
}

#[test]
fn clean_sequence_has_no_findings() {
    let records = vec![record("0xabc", 0), record("0xabc", 1), record("0xabc", 2)];
    let report = analyze(&records, "0xabc", 0);
    assert!(report.gaps.is_empty());
    assert!(report.duplicates.is_empty());
    assert!(!report.has_findings());
}
