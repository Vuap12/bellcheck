//! Snapshot tests for the text, JSON and SARIF writers.

use std::path::PathBuf;

use bellcheck_core::model::{SeverityCounts, Summary, Target, ToolInfo, SCHEMA_VERSION};
use bellcheck_core::{Confidence, Finding, Location, RuleMeta, ScanReport, Severity};
use bellcheck_report::{render, Format};

fn sample_report() -> ScanReport {
    let meta = RuleMeta {
        id: "BELL001",
        slug: "muxed-storage-key",
        title: "MuxedAddress used as a storage key",
        severity: Severity::Error,
        confidence: Confidence::High,
        caps: &["CAP-84"],
        source_urls: &["https://example.org/bell"],
        rationale: "A muxed contract address cannot be a storage key.",
        fix_hint: "Key by to.address() and publish to.id() in events.",
    };
    let location = Location {
        file: PathBuf::from("fixtures/contracts/bell001_broken/src/lib.rs"),
        line: 11,
        column: 38,
        end_line: 11,
        end_column: 40,
    };
    let finding = Finding::from_meta(
        &meta,
        Some(location),
        "`to` is a MuxedAddress and is used as a storage key",
    );
    ScanReport {
        schema_version: SCHEMA_VERSION,
        tool: ToolInfo { name: "bellcheck".to_string(), version: "0.1.0".to_string() },
        target: Target { kind: "path".to_string(), value: "fixtures".to_string() },
        started_at: "2026-12-26T20:00:00Z".to_string(),
        findings: vec![finding],
        summary: Summary {
            files_scanned: 4,
            findings_total: 1,
            findings_by_severity: SeverityCounts { error: 1, warn: 0, info: 0 },
            findings_by_rule: [("BELL001".to_string(), 1)].into_iter().collect(),
        },
        notes: vec![
            "BELL005: stellar-cli version not checked (not found on PATH and --stellar-cli not given)."
                .to_string(),
        ],
        limits: vec!["Scanned code is never built or run.".to_string()],
    }
}

#[test]
fn text_report() {
    let rendered = render(Format::Text, &sample_report()).unwrap();
    insta::assert_snapshot!("text", rendered);
}

#[test]
fn json_report() {
    let rendered = render(Format::Json, &sample_report()).unwrap();
    insta::assert_snapshot!("json", rendered);
}

#[test]
fn sarif_report() {
    let rendered = render(Format::Sarif, &sample_report()).unwrap();
    insta::assert_snapshot!("sarif", rendered);
}

#[test]
fn sarif_encodes_reserved_characters_in_artifact_paths() {
    let cases = [
        (
            "fixtures/contracts/bell001_broken/src/lib.rs",
            "fixtures/contracts/bell001_broken/src/lib.rs",
        ),
        (r"contracts\a #1\lib.rs", "contracts/a%20%231/lib.rs"),
        ("contracts/what?/lib.rs", "contracts/what%3F/lib.rs"),
        (
            "contracts/literal%20name/lib.rs",
            "contracts/literal%2520name/lib.rs",
        ),
        ("contracts/café/lib.rs", "contracts/caf%C3%A9/lib.rs"),
    ];
    for (path, expected_uri) in cases {
        let mut report = sample_report();
        report.findings[0].location.as_mut().unwrap().file = PathBuf::from(path);
        let sarif = render(Format::Sarif, &report).unwrap();
        assert!(
            sarif.contains(&format!("\"uri\": \"{expected_uri}\"")),
            "path {path:?} should encode to {expected_uri:?}, got:\n{sarif}"
        );
        // The original source region is preserved unchanged.
        assert!(sarif.contains("\"startLine\": 11"));
        assert!(sarif.contains("\"startColumn\": 38"));
        assert!(sarif.contains("\"endLine\": 11"));
        assert!(sarif.contains("\"endColumn\": 40"));
    }

    // JSON and text output keep the original path.
    let mut report = sample_report();
    report.findings[0].location.as_mut().unwrap().file = PathBuf::from("contracts/a #1/lib.rs");
    let json = render(Format::Json, &report).unwrap();
    assert!(json.contains("contracts/a #1/lib.rs"));
    let text = render(Format::Text, &report).unwrap();
    assert!(text.contains("contracts/a #1/lib.rs"));

    // Findings without locations still omit the location.
    report.findings[0].location = None;
    let sarif = render(Format::Sarif, &report).unwrap();
    assert!(!sarif.contains("\"locations\""));
    assert!(!sarif.contains("artifactLocation"));
}

#[test]
fn html_escapes_untrusted_fields_and_filters_source_links() {
    let mut report = sample_report();
    report.target.value = "<script>alert(1)</script>".into();
    report.notes.push("a & b".into());
    let finding = &mut report.findings[0];
    finding.source_urls.push("javascript:alert(1)".into());
    finding.message = "<img onerror='oops'>".into();
    let html = render(Format::parse("html").unwrap(), &report).unwrap();
    assert!(html.contains("&lt;script&gt;"));
    assert!(html.contains("a &amp; b"));
    assert!(!html.contains("<img"));
    assert!(!html.contains("javascript:"));
    assert!(html.contains("href=\"https://example.org/bell\""));
    assert!(html.contains("lib.rs:11:38"));
    assert!(html.contains("Key by to.address()"));
    assert!(html.contains("Scanned code is never built"));
    assert!(html.ends_with("</html>\n"));
}
