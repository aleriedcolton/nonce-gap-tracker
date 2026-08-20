use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxRecord {
    pub address: String,
    pub nonce: u64,
    pub tx_hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    pub start: u64,
    pub end: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonceReport {
    pub address: String,
    pub observed: usize,
    pub min_nonce: Option<u64>,
    pub max_nonce: Option<u64>,
    pub gaps: Vec<Gap>,
    pub duplicates: Vec<(u64, usize)>,
}

impl NonceReport {
    pub fn has_findings(&self) -> bool {
        !self.gaps.is_empty() || !self.duplicates.is_empty()
    }

    pub fn summary_line(&self) -> String {
        match (self.min_nonce, self.max_nonce) {
            (Some(lo), Some(hi)) => format!(
                "address {} observed={} range={}..{} gaps={} duplicates={}",
                self.address,
                self.observed,
                lo,
                hi,
                self.gaps.len(),
                self.duplicates.len()
            ),
            _ => format!(
                "address {} observed=0 gaps=0 duplicates=0",
                self.address
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    MissingField(String),
    InvalidNonce(String),
    UnterminatedString,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::MissingField(name) => write!(f, "missing field: {name}"),
            ParseError::InvalidNonce(value) => write!(f, "invalid nonce: {value}"),
            ParseError::UnterminatedString => write!(f, "unterminated string"),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse_json_line(line: &str) -> Result<TxRecord, ParseError> {
    let address = string_field(line, "address")?;
    let nonce = u64_field(line, "nonce")?;
    let tx_hash = optional_string_field(line, "tx_hash")?;
    Ok(TxRecord { address, nonce, tx_hash })
}

pub fn analyze(records: &[TxRecord], address: &str, start_nonce: u64) -> NonceReport {
    let mut counts: BTreeMap<u64, usize> = BTreeMap::new();
    for record in records
        .iter()
        .filter(|record| record.address.eq_ignore_ascii_case(address))
    {
        *counts.entry(record.nonce).or_insert(0) += 1;
    }

    let observed: usize = counts.values().sum();
    let min_nonce = counts.keys().next().copied();
    let max_nonce = counts.keys().next_back().copied();
    let duplicates = counts
        .iter()
        .filter(|(_, count)| **count > 1)
        .map(|(nonce, count)| (*nonce, *count))
        .collect();

    let mut gaps = Vec::new();
    if let Some(max) = max_nonce {
        let mut missing_start = None;
        let mut expected = start_nonce;
        while expected <= max {
            if counts.contains_key(&expected) {
                if let Some(start) = missing_start.take() {
                    gaps.push(Gap {
                        start,
                        end: expected - 1,
                    });
                }
            } else if missing_start.is_none() {
                missing_start = Some(expected);
            }
            expected = match expected.checked_add(1) {
                Some(next) => next,
                None => break,
            };
        }
        if let Some(start) = missing_start {
            gaps.push(Gap { start, end: max });
        }
    }

    NonceReport {
        address: address.to_string(),
        observed,
        min_nonce,
        max_nonce,
        gaps,
        duplicates,
    }
}

fn quoted_key(key: &str) -> String {
    let mut needle = String::new();
    needle.push('"');
    needle.push_str(key);
    needle.push('"');
    needle
}

fn value_after_key<'a>(line: &'a str, key: &str) -> Result<&'a str, ParseError> {
    let needle = quoted_key(key);
    let position = line
        .find(&needle)
        .ok_or_else(|| ParseError::MissingField(key.to_string()))?;
    let rest = &line[position + needle.len()..];
    let colon = rest
        .find(':')
        .ok_or_else(|| ParseError::MissingField(key.to_string()))?;
    Ok(rest[colon + 1..].trim_start())
}

fn string_field(line: &str, key: &str) -> Result<String, ParseError> {
    let rest = value_after_key(line, key)?;
    if !rest.starts_with('"') {
        return Err(ParseError::MissingField(key.to_string()));
    }
    let inner = &rest[1..];
    let end = inner
        .find('"')
        .ok_or(ParseError::UnterminatedString)?;
    Ok(inner[..end].to_string())
}

fn optional_string_field(line: &str, key: &str) -> Result<Option<String>, ParseError> {
    let needle = quoted_key(key);
    if !line.contains(&needle) {
        return Ok(None);
    }
    string_field(line, key).map(Some)
}

fn u64_field(line: &str, key: &str) -> Result<u64, ParseError> {
    let rest = value_after_key(line, key)?;
    let token: String = rest
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect();
    if token.is_empty() {
        let preview: String = rest.chars().take(12).collect();
        return Err(ParseError::InvalidNonce(preview));
    }
    token
        .parse()
        .map_err(|_| ParseError::InvalidNonce(token))
}
