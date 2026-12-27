use nonce_tracker::{analyze, TxRecord};

fn rec(address: &str, nonce: u64) -> TxRecord {
    TxRecord {
        address: address.to_string(),
        nonce,
        tx_hash: None,
    }
}

#[test]
fn empty_address_report_is_clean() {
    let report = analyze(&[], "0xabc", 0);
    assert_eq!(report.observed, 0);
    assert!(report.min_nonce.is_none());
    assert!(!report.has_findings());
}

#[test]
fn start_above_max_skips_leading_gaps() {
    let records = vec![rec("0xabc", 3)];
    let report = analyze(&records, "0xabc", 5);
    assert!(report.gaps.is_empty());
    assert!(!report.has_findings());
}
