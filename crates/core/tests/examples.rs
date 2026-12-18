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

/// Entry names and uncompressed contents, in archive order. The ZIP container
/// bytes themselves can differ by platform (for example in the stored file
/// attributes), so demo documents are compared by content. Embedded ZIP
/// packages, such as a workbook inside a presentation, are expanded the same
/// way.
fn entries(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("valid zip");
    let mut out = Vec::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).expect("entry");
        let mut content = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut content).expect("read entry");
        let name = f.name().expect("entry name").into_owned();
        if content.starts_with(b"PK\x03\x04") {
            for (inner, inner_content) in entries(&content) {
                out.push((format!("{name}!/{inner}"), inner_content));
            }
        } else {
            out.push((name, content));
        }
    }
    out
}

#[test]
fn demo_documents_and_reports_are_up_to_date() {
    let update = std::env::var_os("UPDATE_EXAMPLES").is_some();
    for (name, bytes) in document_privacy_fixtures::demo_documents() {
        let path = repo().join("examples/documents").join(name);
        if update {
            std::fs::create_dir_all(path.parent().expect("parent")).expect("create dir");
            std::fs::write(&path, &bytes).expect("write example");
        }
        let committed = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(
            entries(&committed) == entries(&bytes),
            "{} is out of date; run UPDATE_EXAMPLES=1 cargo test -p document-privacy-core --test examples",
            path.display()
        );
        // Reports describe the committed files, so their size and hash match on
        // every platform.
        let report = inspect_bytes(name, &committed, &Limits::default());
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
