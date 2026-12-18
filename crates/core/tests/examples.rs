//! The committed demo documents and example reports match what the code
//! produces, and every rule is documented.
//!
//! After an intended change, regenerate with:
//! `UPDATE_EXAMPLES=1 cargo test -p document-privacy-core --test examples`

use std::path::PathBuf;

use document_privacy_core::{Limits, inspect_bytes, render, rules};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn check_file(path: PathBuf, expected: &[u8]) {
    if std::env::var_os("UPDATE_EXAMPLES").is_some() {
        std::fs::create_dir_all(path.parent().expect("parent")).expect("create dir");
        std::fs::write(&path, expected).expect("write example");
        return;
    }
    let actual = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert!(
        actual == expected,
        "{} is out of date; run UPDATE_EXAMPLES=1 cargo test -p document-privacy-core --test examples",
        path.display()
    );
}

#[test]
fn demo_documents_and_reports_are_up_to_date() {
    for (name, bytes) in document_privacy_fixtures::demo_documents() {
        check_file(repo().join("examples/documents").join(name), &bytes);
        let report = inspect_bytes(name, &bytes, &Limits::default());
        let reports = repo().join("examples/reports");
        check_file(
            reports.join(format!("{name}.json")),
            render::to_json(&report).as_bytes(),
        );
        check_file(
            reports.join(format!("{name}.md")),
            render::to_markdown(&report).as_bytes(),
        );
        check_file(
            reports.join(format!("{name}.html")),
            render::to_html(&report).as_bytes(),
        );
    }
}

#[test]
fn every_rule_is_documented() {
    let doc = std::fs::read_to_string(repo().join("docs/finding-schema.md"))
        .expect("docs/finding-schema.md");
    for rule in rules::ALL {
        assert!(
            doc.contains(&format!("`{}`", rule.id)),
            "{} is not documented",
            rule.id
        );
    }
}
