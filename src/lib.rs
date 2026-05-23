use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::io::{self, BufRead};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxRecord {
    pub address: String,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    MalformedLine,
    MissingAddress,
    MissingNonce,
    BadAddress(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::MalformedLine => write!(f, "line is not a flat JSON object"),
            ParseError::MissingAddress => write!(f, "line has no address field"),
            ParseError::MissingNonce => write!(f, "line has no nonce field"),
            ParseError::BadAddress(value) => write!(f, "invalid address {}", value),
        }
    }
}

impl Error for ParseError {}

#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    Parse { line: usize, source: ParseError },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io(error) => write!(f, "read error: {}", error),
            LoadError::Parse { line, source } => write!(f, "line {}: {}", line, source),
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LoadError::Io(error) => Some(error),
            LoadError::Parse { source, .. } => Some(source),
        }
    }
}

impl From<io::Error> for LoadError {
    fn from(error: io::Error) -> Self {
        LoadError::Io(error)
    }
}

fn value_start(json: &str, key: &str) -> Option<usize> {
    let key_pos = json.find(key)?;
    let rest = &json[key_pos + key.len()..];
    let colon = rest.find(':')?;
    Some(key_pos + key.len() + colon + 1)
}

fn extract_string(json: &str, key: &str) -> Option<String> {
    let start = value_start(json, key)?;
    let tail = &json[start..];
    let bytes = tail.as_bytes();
    let mut idx = 0;
    while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    if bytes.get(idx) != Some(&b'"') {
        return None;
    }
    idx += 1;
    let value_start = idx;
    while idx < bytes.len() && bytes[idx] != b'"' {
        idx += 1;
    }
    if idx >= bytes.len() {
        return None;
    }
    Some(tail[value_start..idx].to_string())
}

fn extract_u64(json: &str, key: &str) -> Option<u64> {
    let start = value_start(json, key)?;
    let tail = &json[start..];
    let bytes = tail.as_bytes();
    let mut idx = 0;
    while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    let begin = idx;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if begin == idx {
        return None;
    }
    tail[begin..idx].parse().ok()
}

fn is_hex_address(value: &str) -> bool {
    value.starts_with("0x") && value.len() > 2 && value[2..].chars().all(|c| c.is_ascii_hexdigit())
}

pub fn parse_line(line: &str) -> Result<Option<TxRecord>, ParseError> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return Err(ParseError::MalformedLine);
    }
    let address = extract_string(trimmed, "address").ok_or(ParseError::MissingAddress)?;
    if !is_hex_address(&address) {
        return Err(ParseError::BadAddress(address));
    }
    let nonce = extract_u64(trimmed, "nonce").ok_or(ParseError::MissingNonce)?;
    Ok(Some(TxRecord {
        address: address.to_ascii_lowercase(),
        nonce,
    }))
}

pub fn load_transactions<R: BufRead>(mut reader: R) -> Result<Vec<TxRecord>, LoadError> {
    let mut records = Vec::new();
    let mut line = String::new();
    let mut number = 0;
    loop {
        line.clear();
        let read = reader.read_line(&mut line)?;
        if read == 0 {
            break;
        }
        number += 1;
        match parse_line(&line) {
            Ok(Some(record)) => records.push(record),
            Ok(None) => {}
            Err(source) => return Err(LoadError::Parse { line: number, source }),
        }
    }
    Ok(records)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonceReport {
    pub address: String,
    pub first: Option<u64>,
    pub last: Option<u64>,
    pub observed: usize,
    pub duplicates: Vec<u64>,
    pub missing: Vec<u64>,
}

impl NonceReport {
    pub fn is_clean(&self) -> bool {
        self.missing.is_empty() && self.duplicates.is_empty()
    }
}

pub fn report_for_address(records: &[TxRecord], address: &str) -> NonceReport {
    let wanted = address.to_ascii_lowercase();
    let mut counts: BTreeMap<u64, usize> = BTreeMap::new();
    for record in records.iter().filter(|record| record.address == wanted) {
        *counts.entry(record.nonce).or_insert(0) += 1;
    }
    let mut duplicates = Vec::new();
    for (&nonce, &count) in &counts {
        if count > 1 {
            duplicates.push(nonce);
        }
    }
    let first = counts.keys().next().copied();
    let last = counts.keys().next_back().copied();
    let mut missing = Vec::new();
    if let (Some(min), Some(max)) = (first, last) {
        for nonce in min..=max {
            if !counts.contains_key(&nonce) {
                missing.push(nonce);
            }
        }
    }
    let observed = counts.values().sum();
    NonceReport {
        address: wanted,
        first,
        last,
        observed,
        duplicates,
        missing,
    }
}
