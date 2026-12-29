//! SARIF 2.1.0 report writer.

use bellcheck_core::{Finding, RuleMeta, ScanReport, Severity};
use serde_json::{json, Value};

const SARIF_SCHEMA: &str = "https://json.schemastore.org/sarif-2.1.0.json";
const INFO_URI: &str = "https://github.com/bellcheck-org/bellcheck";

/// Render the report as a SARIF 2.1.0 log with one run.
pub fn render(report: &ScanReport) -> Result<String, serde_json::Error> {
    let log = json!({
        "$schema": SARIF_SCHEMA,
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": report.tool.name,
                    "version": report.tool.version,
                    "informationUri": INFO_URI,
                    "rules": collect_rules(report),
                }
            },
            "results": report.findings.iter().map(finding_to_result).collect::<Vec<_>>(),
        }]
    });
    let mut out = serde_json::to_string_pretty(&log)?;
    out.push('\n');
    Ok(out)
}

fn level(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warn => "warning",
        Severity::Info => "note",
    }
}

/// One rule descriptor per rule id that produced a finding, sorted by id.
fn collect_rules(report: &ScanReport) -> Vec<Value> {
    let mut ids: Vec<&str> = report
        .findings
        .iter()
        .map(|finding| finding.rule_id.as_str())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter()
        .map(|id| match bellcheck_core::rules::rule_meta(id) {
            Some(meta) => rule_to_sarif(&meta),
            None => {
                let severity = report
                    .findings
                    .iter()
                    .find(|finding| finding.rule_id == id)
                    .map(|finding| finding.severity)
                    .unwrap_or(Severity::Error);
                json!({
                    "id": id,
                    "shortDescription": { "text": id },
                    "defaultConfiguration": { "level": level(severity) },
                })
            }
        })
        .collect()
}

fn rule_to_sarif(meta: &RuleMeta) -> Value {
    json!({
        "id": meta.id,
        "name": meta.slug,
        "shortDescription": { "text": meta.title },
        "fullDescription": { "text": meta.rationale },
        "helpUri": meta.source_urls.first().copied().unwrap_or(INFO_URI),
        "help": { "text": meta.fix_hint },
        "defaultConfiguration": { "level": level(meta.severity) },
        "properties": {
            "confidence": meta.confidence.as_str(),
            "tags": meta.caps,
        }
    })
}

fn finding_to_result(finding: &Finding) -> Value {
    let mut result = json!({
        "ruleId": finding.rule_id,
        "level": level(finding.severity),
        "message": { "text": finding.message },
        "properties": {
            "confidence": finding.confidence.as_str(),
            "fixHint": finding.fix_hint,
            "sourceUrls": finding.source_urls,
        }
    });
    if let Some(location) = &finding.location {
        let uri = encode_artifact_uri(&location.file.to_string_lossy());
        result["locations"] = json!([{
            "physicalLocation": {
                "artifactLocation": { "uri": uri },
                "region": {
                    "startLine": location.line,
                    "startColumn": location.column,
                    "endLine": location.end_line,
                    "endColumn": location.end_column,
                }
            }
        }]);
    }
    result
}

/// Encode a file path as a relative URI reference for `artifactLocation.uri`.
///
/// Path separators are preserved (Windows `\` becomes `/`). Every other byte
/// that is not allowed unescaped in a URI path segment is percent-encoded,
/// including spaces, `#`, `?`, literal `%` signs and non-ASCII bytes, so a
/// filename such as `a #1` or `literal%20name` cannot be misread as a
/// fragment or as an already-encoded name.
fn encode_artifact_uri(path: &str) -> String {
    let mut uri = String::with_capacity(path.len());
    for &byte in path.as_bytes() {
        match byte {
            b'\\' => uri.push('/'),
            // Unreserved characters, sub-delims, `:` and `@` (RFC 3986
            // `pchar`), plus the `/` path separator, stay as they are.
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'.'
            | b'_'
            | b'~'
            | b'!'
            | b'$'
            | b'&'
            | b'\''
            | b'('
            | b')'
            | b'*'
            | b'+'
            | b','
            | b';'
            | b'='
            | b':'
            | b'@'
            | b'/' => uri.push(byte as char),
            _ => {
                uri.push('%');
                uri.push(
                    char::from_digit(u32::from(byte >> 4), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase(),
                );
                uri.push(
                    char::from_digit(u32::from(byte & 0x0f), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase(),
                );
            }
        }
    }
    uri
}
