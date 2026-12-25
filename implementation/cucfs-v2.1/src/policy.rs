//! Newly authored CUCFS v2.1 policy/evaluation module.
//! Not recovered historical source. Structural checks do not establish truth,
//! provenance, language validity, or JSON Schema conformance.

use serde_json::Value;

pub const POLICY_FILENAME: &str = ".cucfs_policy.json";

#[derive(Clone, Debug, PartialEq)]
pub struct DomainPolicy {
    pub policy_name: String,
    pub evaluator: String,
    pub drift_gate_max: f32,
    pub required_keys: Vec<String>,
    pub min_bytes: usize,
    pub auto_lock_on_pass: bool,
    // Kept for interface compatibility. This module never executes commands.
    pub linter_cmd: Option<String>,
}

impl DomainPolicy {
    pub fn with_default_drift(default_drift_max: f32) -> Self {
        Self {
            policy_name: "default-universal".to_string(),
            evaluator: "auto".to_string(),
            drift_gate_max: default_drift_max,
            required_keys: Vec::new(),
            min_bytes: 1,
            auto_lock_on_pass: false,
            linter_cmd: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EvaluationOutcome {
    pub scores: (f32, f32, f32, f32),
    pub drift_d: f32,
    pub runes: [i8; 32],
    pub payload_blake3: [u8; 32],
    pub diagnostic: String,
}

pub trait CoherenceEvaluator {
    fn evaluate(&self, uri: &str, payload: &[u8], policy: &DomainPolicy) -> EvaluationOutcome;
}

pub struct JsonStructureEvaluator;
pub struct MediaAssetEvaluator;
pub struct CsvTabularEvaluator;
pub struct CodeSyntaxEvaluator;

fn has_precompressed_magic(header: &[u8]) -> bool {
    header.starts_with(&[0x28, 0xB5, 0x2F, 0xFD])
        || header.starts_with(&[0x04, 0x22, 0x4D, 0x18])
        || header.starts_with(&[0x1A, 0x45, 0xDF, 0xA3])
        || header.starts_with(b"PK\\x03\\x04")
        || header.starts_with(&[0x89, b'P', b'N', b'G'])
        || (header.len() >= 8 && &header[4..8] == b"ftyp")
}

fn outcome(
    payload: &[u8],
    scores: (f32, f32, f32, f32),
    drift_d: f32,
    diagnostic: impl Into<String>,
) -> EvaluationOutcome {
    let digest = *blake3::hash(payload).as_bytes();
    let mut runes = [0i8; 32];
    for (index, byte) in digest.iter().enumerate() {
        runes[index] = match byte % 3 {
            0 => -1,
            1 => 0,
            _ => 1,
        };
    }
    EvaluationOutcome {
        scores,
        drift_d,
        runes,
        payload_blake3: digest,
        diagnostic: diagnostic.into(),
    }
}

fn rejected(payload: &[u8], diagnostic: impl Into<String>) -> EvaluationOutcome {
    outcome(payload, (0.45, 0.50, 1.0, 0.75), 0.45, diagnostic)
}

impl CoherenceEvaluator for JsonStructureEvaluator {
    fn evaluate(&self, _uri: &str, payload: &[u8], policy: &DomainPolicy) -> EvaluationOutcome {
        if payload.len() < policy.min_bytes {
            return rejected(payload, "JSON payload is shorter than policy min_bytes");
        }
        let value: Value = match serde_json::from_slice(payload) {
            Ok(value) => value,
            Err(error) => return rejected(payload, format!("Invalid JSON syntax: {error}")),
        };
        if !policy.required_keys.is_empty() {
            let object = match value.as_object() {
                Some(object) => object,
                None => return outcome(
                    payload, (0.85, 0.70, 1.0, 0.55), 0.35,
                    "Required top-level JSON keys cannot be checked: root is not an object",
                ),
            };
            let missing: Vec<&str> = policy.required_keys.iter()
                .filter(|key| !object.contains_key(key.as_str()))
                .map(String::as_str).collect();
            if !missing.is_empty() {
                return outcome(
                    payload, (0.90, 0.80, 1.0, 0.60), 0.35,
                    format!("Missing required top-level JSON keys: {}", missing.join(", ")),
                );
            }
        }
        outcome(
            payload, (1.0, 0.98, 1.0, 1.0), 0.01,
            "JSON syntax parsed; configured top-level key checks passed (not JSON Schema validation)",
        )
    }
}

impl CoherenceEvaluator for MediaAssetEvaluator {
    fn evaluate(&self, uri: &str, payload: &[u8], policy: &DomainPolicy) -> EvaluationOutcome {
        if payload.len() < policy.min_bytes.max(4) {
            return rejected(payload, "Media payload is shorter than configured minimum");
        }
        let recognized = has_precompressed_magic(payload)
            || payload.starts_with(b"DDS ")
            || payload.starts_with(b"RIFF")
            || payload.starts_with(b"OggS")
            || payload.starts_with(b"\x89PNG\r\n\x1a\n")
            || payload.starts_with(b"\xff\xd8\xff")
            || payload.starts_with(b"GIF87a")
            || payload.starts_with(b"GIF89a")
            || payload.starts_with(b"%PDF-")
            || payload.starts_with(b"\x1a\x45\xdf\xa3")
            || (payload.len() >= 8 && &payload[4..8] == b"ftyp");
        if !recognized {
            return rejected(payload, format!("No recognized media/container signature for {uri}"));
        }
        outcome(
            payload, (1.0, 0.95, 1.0, 0.95), 0.03,
            "Recognized container signature only; decoding and full integrity were not tested",
        )
    }
}

fn csv_column_counts(bytes: &[u8]) -> Result<Vec<usize>, &'static str> {
    let mut counts = Vec::new();
    let mut columns = 1usize;
    let mut in_quotes = false;
    let mut after_quote = false;
    let mut field_start = true;
    let mut index = 0usize;

    while index < bytes.len() {
        let byte = bytes[index];
        if in_quotes {
            if byte == b'"' {
                if bytes.get(index + 1) == Some(&b'"') {
                    index += 2;
                    continue;
                }
                in_quotes = false;
                after_quote = true;
            }
            index += 1;
            continue;
        }
        if after_quote {
            match byte {
                b',' => { columns += 1; field_start = true; after_quote = false; }
                b'\n' => { counts.push(columns); columns = 1; field_start = true; after_quote = false; }
                b'\r' if bytes.get(index + 1) == Some(&b'\n') => {
                    counts.push(columns); columns = 1; field_start = true; after_quote = false; index += 1;
                }
                b' ' | b'\t' => {}
                _ => return Err("Unexpected character after a closing CSV quote"),
            }
            index += 1;
            continue;
        }
        match byte {
            b'"' if field_start => { in_quotes = true; field_start = false; }
            b'"' => return Err("Quote appeared inside an unquoted CSV field"),
            b',' => { columns += 1; field_start = true; }
            b'\n' => { counts.push(columns); columns = 1; field_start = true; }
            b'\r' if bytes.get(index + 1) == Some(&b'\n') => {
                counts.push(columns); columns = 1; field_start = true; index += 1;
            }
            b'\r' => return Err("Bare carriage return in CSV"),
            _ => field_start = false,
        }
        index += 1;
    }
    if in_quotes {
        return Err("Unterminated quoted CSV field");
    }
    if !bytes.is_empty() && bytes.last() != Some(&b'\n') {
        counts.push(columns);
    }
    if counts.is_empty() {
        return Err("CSV contains no records");
    }
    Ok(counts)
}

impl CoherenceEvaluator for CsvTabularEvaluator {
    fn evaluate(&self, _uri: &str, payload: &[u8], policy: &DomainPolicy) -> EvaluationOutcome {
        if payload.len() < policy.min_bytes {
            return rejected(payload, "CSV payload is shorter than policy min_bytes");
        }
        if std::str::from_utf8(payload).is_err() {
            return rejected(payload, "CSV payload is not valid UTF-8");
        }
        let counts = match csv_column_counts(payload) {
            Ok(counts) => counts,
            Err(error) => return rejected(payload, error),
        };
        if counts.iter().any(|count| *count != counts[0]) {
            return outcome(payload, (0.90, 0.85, 1.0, 0.65), 0.30,
                "CSV records have inconsistent field counts");
        }
        outcome(
            payload, (1.0, 0.95, 1.0, 0.95), 0.03,
            "CSV quoting and field counts passed; types and semantics were not validated",
        )
    }
}

fn delimiters_balanced(source: &str) -> bool {
    let bytes = source.as_bytes();
    let mut stack = Vec::new();
    let mut index = 0usize;
    let mut quote = None;
    let mut escaped = false;
    let mut line_comment = false;
    let mut block_comment = false;

    while index < bytes.len() {
        let byte = bytes[index];
        let next = bytes.get(index + 1).copied();
        if line_comment {
            if byte == b'\n' { line_comment = false; }
            index += 1;
            continue;
        }
        if block_comment {
            if byte == b'*' && next == Some(b'/') { block_comment = false; index += 2; }
            else { index += 1; }
            continue;
        }
        if let Some(delimiter) = quote {
            if escaped { escaped = false; }
            else if byte == b'\\' { escaped = true; }
            else if byte == delimiter { quote = None; }
            index += 1;
            continue;
        }
        if byte == b'/' && next == Some(b'/') { line_comment = true; index += 2; continue; }
        if byte == b'/' && next == Some(b'*') { block_comment = true; index += 2; continue; }
        if byte == b'#' { line_comment = true; index += 1; continue; }

        match byte {
            b'"' | b'\'' => quote = Some(byte),
            0x60 => quote = Some(byte),
            b'{' | b'[' | b'(' => stack.push(byte),
            b'}' if stack.pop() != Some(b'{') => return false,
            b']' if stack.pop() != Some(b'[') => return false,
            b')' if stack.pop() != Some(b'(') => return false,
            _ => {}
        }
        index += 1;
    }
    stack.is_empty() && quote.is_none() && !block_comment
}

impl CoherenceEvaluator for CodeSyntaxEvaluator {
    fn evaluate(&self, _uri: &str, payload: &[u8], policy: &DomainPolicy) -> EvaluationOutcome {
        if payload.len() < policy.min_bytes {
            return rejected(payload, "Source payload is shorter than policy min_bytes");
        }
        let source = match std::str::from_utf8(payload) {
            Ok(source) => source,
            Err(_) => return rejected(payload, "Source payload is not valid UTF-8"),
        };
        if source.contains("<<<<<<<") || source.contains("=======") || source.contains(">>>>>>>") {
            return outcome(payload, (0.50, 0.60, 1.0, 0.50), 0.48,
                "Possible unresolved merge-conflict marker detected");
        }
        if !delimiters_balanced(source) {
            return outcome(payload, (0.85, 0.75, 1.0, 0.70), 0.22,
                "Source delimiter/string/comment balance check failed");
        }
        outcome(
            payload, (0.90, 0.90, 1.0, 0.85), 0.12,
            "Delimiter/string/comment balance passed; no language parser or compiler was run",
        )
    }
}

impl CoherenceEvaluator for () {
    fn evaluate(&self, _uri: &str, payload: &[u8], _policy: &DomainPolicy) -> EvaluationOutcome {
        outcome(
            payload, (0.75, 0.75, 0.90, 0.75), 0.25,
            "No domain-specific evaluator selected; opaque payload retained with conservative assessment",
        )
    }
}

pub fn evaluate_with_policy(uri: &str, payload: &[u8], policy: &DomainPolicy) -> EvaluationOutcome {
    let selected = if policy.evaluator == "auto" {
        let lower = uri.to_ascii_lowercase();
        if lower.ends_with(".json") { "json_schema" }
        else if lower.ends_with(".csv") { "csv_tabular" }
        else if [".rs", ".py", ".js", ".ts", ".c", ".h", ".cpp", ".go"]
            .iter().any(|extension| lower.ends_with(extension)) { "code_syntax" }
        else if [".mp4", ".mkv", ".webm", ".png", ".jpg", ".jpeg", ".gif", ".pdf",
                 ".dds", ".pak", ".nca", ".ogg"]
            .iter().any(|extension| lower.ends_with(extension)) { "media_header" }
        else { "generic" }
    } else {
        policy.evaluator.as_str()
    };

    match selected {
        "json_schema" => JsonStructureEvaluator.evaluate(uri, payload, policy),
        "media_header" => MediaAssetEvaluator.evaluate(uri, payload, policy),
        "csv_tabular" => CsvTabularEvaluator.evaluate(uri, payload, policy),
        "code_syntax" => CodeSyntaxEvaluator.evaluate(uri, payload, policy),
        "generic" => ().evaluate(uri, payload, policy),
        _ => rejected(payload, format!("Unsupported evaluator selection: {selected}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_json_is_rejected() {
        let policy = DomainPolicy::with_default_drift(0.15);
        let result = evaluate_with_policy("record.json", b"{bad json}", &policy);
        assert!(result.drift_d > 0.15);
        assert!(result.diagnostic.contains("Invalid JSON"));
    }

    #[test]
    fn required_json_keys_are_checked_as_object_members() {
        let mut policy = DomainPolicy::with_default_drift(0.15);
        policy.required_keys = vec!["claim_id".to_string()];
        let missing = evaluate_with_policy("record.json", br#"{"note":"claim_id"}"#, &policy);
        assert!(missing.diagnostic.contains("Missing required top-level JSON keys"));
        let present = evaluate_with_policy("record.json", br#"{"claim_id":"C-1"}"#, &policy);
        assert!(present.drift_d <= policy.drift_gate_max);
    }

    #[test]
    fn csv_accepts_quoted_commas_and_escaped_quotes() {
        let policy = DomainPolicy::with_default_drift(0.15);
        let result = evaluate_with_policy("table.csv", b"name,description\r\nAda,\"said \"\"hello, world\"\"\"\r\n", &policy);
        assert!(result.drift_d <= policy.drift_gate_max);
    }

    #[test]
    fn csv_rejects_inconsistent_field_counts() {
        let policy = DomainPolicy::with_default_drift(0.15);
        let result = evaluate_with_policy("table.csv", b"a,b\n1,2\n3\n", &policy);
        assert!(result.drift_d > policy.drift_gate_max);
    }

    #[test]
    fn source_diagnostic_does_not_claim_compilation() {
        let policy = DomainPolicy::with_default_drift(0.15);
        let result = evaluate_with_policy("source.rs", b"fn f() { let x = 1; }", &policy);
        assert!(result.diagnostic.contains("no language parser or compiler"));
    }

    #[test]
    fn evaluator_digest_matches_exact_payload() {
        let policy = DomainPolicy::with_default_drift(0.15);
        let payload = br#"{"ok":true}"#;
        let result = evaluate_with_policy("record.json", payload, &policy);
        assert_eq!(result.payload_blake3, *blake3::hash(payload).as_bytes());
    }

    #[test]
    fn linter_command_is_never_executed() {
        let mut policy = DomainPolicy::with_default_drift(0.15);
        policy.linter_cmd = Some("touch /tmp/should-not-exist".to_string());
        let result = evaluate_with_policy("record.json", br#"{"ok":true}"#, &policy);
        assert!(result.diagnostic.contains("JSON syntax parsed"));
    }
}
