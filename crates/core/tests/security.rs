//! Malformed, hostile and unsupported input.

use std::time::SystemTime;

use document_privacy_core::report::{CheckId, CheckStatus, Format, Report, ReportStatus};
use document_privacy_core::{Limits, inspect_bytes, inspect_path, render};
use document_privacy_fixtures as fx;
use zip::CompressionMethod;

fn inspect(name: &str, bytes: &[u8]) -> Report {
    inspect_bytes(name, bytes, &Limits::default())
}

fn check(report: &Report, id: CheckId) -> &document_privacy_core::report::Check {
    report.checks.iter().find(|c| c.id == id).expect("check")
}

fn has(report: &Report, id: &str) -> bool {
    report.findings.iter().any(|f| f.id == id)
}

const DOCX_TYPES_WITH_CORE: &str = r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/></Types>"#;

fn docx_with_core(core: &str) -> Vec<u8> {
    fx::minimal_docx()
        .with("[Content_Types].xml", DOCX_TYPES_WITH_CORE)
        .with("docProps/core.xml", core)
        .zip()
}

/// A temporary directory that is removed afterwards.
struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("dps-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// --- XML attacks ---------------------------------------------------------------------------

#[test]
fn billion_laughs_is_rejected_without_expansion() {
    let core = r#"<?xml version="1.0"?>
<!DOCTYPE lolz [
 <!ENTITY lol "lol">
 <!ENTITY lol2 "&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;">
 <!ENTITY lol3 "&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;">
 <!ENTITY lol4 "&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;">
 <!ENTITY lol5 "&lol4;&lol4;&lol4;&lol4;&lol4;&lol4;&lol4;&lol4;&lol4;&lol4;">
 <!ENTITY lol6 "&lol5;&lol5;&lol5;&lol5;&lol5;&lol5;&lol5;&lol5;&lol5;&lol5;">
 <!ENTITY lol7 "&lol6;&lol6;&lol6;&lol6;&lol6;&lol6;&lol6;&lol6;&lol6;&lol6;">
 <!ENTITY lol8 "&lol7;&lol7;&lol7;&lol7;&lol7;&lol7;&lol7;&lol7;&lol7;&lol7;">
 <!ENTITY lol9 "&lol8;&lol8;&lol8;&lol8;&lol8;&lol8;&lol8;&lol8;&lol8;&lol8;">
]>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:creator>&lol9;</dc:creator></cp:coreProperties>"#;
    let r = inspect("bomb.docx", &docx_with_core(core));
    assert_eq!(r.status, ReportStatus::Partial);
    let people = check(&r, CheckId::People);
    assert_eq!(people.status, CheckStatus::Partial);
    assert!(people.notes[0].contains("docProps/core.xml"));
    assert!(people.notes[0].contains("DTD"));
    assert!(!has(&r, "ooxml.core.creator"));
}

#[test]
fn external_entities_are_never_resolved() {
    let core = r#"<?xml version="1.0"?><!DOCTYPE x [<!ENTITY xxe SYSTEM "file:///etc/passwd"><!ENTITY remote SYSTEM "http://127.0.0.1:9/x">]><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:creator>&xxe;&remote;</dc:creator></cp:coreProperties>"#;
    let r = inspect("xxe.docx", &docx_with_core(core));
    assert_eq!(check(&r, CheckId::Properties).status, CheckStatus::Partial);
    assert!(!has(&r, "ooxml.core.creator"));
    let json = render::to_json(&r);
    assert!(!json.contains("root:"), "no file content may leak");
}

#[test]
fn undeclared_entities_and_malformed_xml_make_a_check_partial() {
    let r = inspect(
        "x.docx",
        &docx_with_core(
            r#"<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:creator>&secret;</dc:creator></cp:coreProperties>"#,
        ),
    );
    assert!(check(&r, CheckId::People).notes[0].contains("undeclared entity"));

    let r = inspect(
        "x.docx",
        &docx_with_core("<cp:coreProperties><dc:creator>unclosed"),
    );
    assert_eq!(r.status, ReportStatus::Partial);
    assert_eq!(check(&r, CheckId::People).status, CheckStatus::Partial);
    // Other checks are unaffected.
    assert_eq!(check(&r, CheckId::Comments).status, CheckStatus::Inspected);
}

#[test]
fn deep_nesting_is_rejected() {
    let deep = format!(
        "<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">{}{}</w:document>",
        "<w:p>".repeat(5000),
        "</w:p>".repeat(5000)
    );
    let r = inspect(
        "deep.docx",
        &fx::minimal_docx().with("word/document.xml", deep).zip(),
    );
    let changes = check(&r, CheckId::TrackedChanges);
    assert_eq!(changes.status, CheckStatus::Partial);
    assert!(changes.notes[0].contains("nesting"), "{:?}", changes.notes);
}

// --- ZIP attacks ---------------------------------------------------------------------------

#[test]
fn highly_compressed_parts_are_not_decompressed() {
    // 8 MiB of spaces compresses to a few KiB: a ratio far above 200:1.
    let padding = " ".repeat(8 << 20);
    let doc = format!(
        "<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">{padding}</w:document>"
    );
    let r = inspect(
        "ratio.docx",
        &fx::minimal_docx().with("word/document.xml", doc).zip(),
    );
    let changes = check(&r, CheckId::TrackedChanges);
    assert_eq!(changes.status, CheckStatus::Partial);
    assert!(
        changes.notes[0].contains("compression ratio"),
        "{:?}",
        changes.notes
    );
}

#[test]
fn oversized_parts_are_not_read() {
    let limits = Limits {
        max_part_bytes: 4096,
        ..Limits::default()
    };
    let big = format!(
        "<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">{}</w:document>",
        "<w:p/>".repeat(2000)
    );
    let bytes = fx::minimal_docx().with("word/document.xml", big).zip();
    let r = inspect_bytes("big.docx", &bytes, &limits);
    let hidden = check(&r, CheckId::HiddenContent);
    assert_eq!(hidden.status, CheckStatus::Partial);
    assert!(
        hidden.notes[0].contains("limit of 4096 bytes"),
        "{:?}",
        hidden.notes
    );
}

#[test]
fn total_decompressed_bytes_are_limited() {
    let limits = Limits {
        max_total_bytes: 3000,
        ..Limits::default()
    };
    let r = inspect_bytes("demo.docx", &fx::demo_docx().zip(), &limits);
    assert_eq!(r.status, ReportStatus::Partial);
    let all_notes: Vec<&String> = r.checks.iter().flat_map(|c| &c.notes).collect();
    assert!(
        all_notes
            .iter()
            .any(|n| n.contains("decompressed bytes per inspection")),
        "{all_notes:?}"
    );
}

#[test]
fn too_many_entries_stop_the_inspection() {
    let limits = Limits {
        max_entries: 5,
        ..Limits::default()
    };
    let r = inspect_bytes("many.docx", &fx::demo_docx().zip(), &limits);
    assert_eq!(r.status, ReportStatus::Failed);
    assert!(
        r.status_detail
            .as_deref()
            .unwrap_or("")
            .contains("more than the limit of 5")
    );
    assert!(r.findings.is_empty());
}

#[test]
fn oversized_files_are_not_opened() {
    let limits = Limits {
        max_file_bytes: 100,
        ..Limits::default()
    };
    let r = inspect_bytes("demo.docx", &fx::demo_docx().zip(), &limits);
    assert_eq!(r.status, ReportStatus::Failed);
}

#[test]
fn path_traversal_names_are_reported_and_never_read() {
    let bytes = fx::minimal_docx()
        .with("../../evil.xml", "<x/>")
        .with("/etc/cron.d/evil", "x")
        .with("C:/Windows/evil.dll", "x")
        .with("word\\..\\..\\evil.xml", "x")
        .zip();
    let r = inspect("traversal.docx", &bytes);
    let f = r
        .findings
        .iter()
        .find(|f| f.id == "archive.unsafe_entry_names")
        .expect("finding");
    assert_eq!(f.count, Some(4));
    assert!(
        f.items
            .iter()
            .any(|i| i.label == "../../evil.xml" && i.value.contains("traversal"))
    );
    // The document itself is still inspected.
    assert_eq!(r.document.format, Format::Docx);
}

#[test]
fn case_insensitive_duplicate_names_are_not_read() {
    let types = r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/></Types>"#;
    let core = |name: &str| {
        format!(
            r#"<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:creator>{name}</dc:creator></cp:coreProperties>"#
        )
    };
    let bytes = fx::minimal_docx()
        .with("[Content_Types].xml", types)
        .with("docProps/core.xml", core("First"))
        .with("docProps/CORE.xml", core("Second"))
        .zip();
    let r = inspect("dup.docx", &bytes);
    assert!(has(&r, "archive.duplicate_entry_names"));
    assert!(
        !has(&r, "ooxml.core.creator"),
        "an ambiguous part is not read"
    );
    assert!(check(&r, CheckId::People).notes[0].contains("more than once"));
}

#[test]
fn truncated_and_corrupt_archives_fail_cleanly() {
    let full = fx::demo_docx().zip();
    for cut in [10, full.len() / 2, full.len() - 10] {
        let r = inspect("cut.docx", &full[..cut]);
        assert_eq!(r.status, ReportStatus::Failed, "cut at {cut}");
        assert!(r.findings.is_empty());
    }
    // Flip bytes inside the compressed data of the first entry.
    let mut corrupt = full.clone();
    for b in &mut corrupt[60..200] {
        *b ^= 0x5A;
    }
    let r = inspect("corrupt.docx", &corrupt);
    assert!(matches!(
        r.status,
        ReportStatus::Failed | ReportStatus::Partial
    ));
}

#[test]
fn stored_entries_are_read() {
    let bytes = fx::raw_zip(
        &[
            ("[Content_Types].xml", br#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#),
            ("word/document.xml", b"<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"/>"),
        ],
        CompressionMethod::Stored,
    );
    // Stored entries are fine.
    assert_eq!(
        inspect("stored.docx", &bytes).status,
        ReportStatus::Complete
    );
}

// --- Unsupported input ---------------------------------------------------------------------

#[test]
fn unsupported_inputs_are_marked_and_nothing_is_inspected() {
    let cfb = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1, 0, 0, 0, 0];
    let ods = fx::minimal_odt()
        .with("mimetype", "application/vnd.oasis.opendocument.spreadsheet")
        .zip();
    let xlsb_types = r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.bin" ContentType="application/vnd.ms-excel.sheet.binary.macroEnabled.main"/></Types>"#;
    let xlsb = fx::Package::new()
        .with("[Content_Types].xml", xlsb_types)
        .with("_rels/.rels", r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.bin"/></Relationships>"#)
        .with("xl/workbook.bin", b"\x00\x01")
        .zip();
    let plain_zip = fx::Package::new().with("readme.txt", "hello").zip();
    let flat_odt = br#"<?xml version="1.0"?><office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"/>"#;
    let cases: Vec<(&str, Vec<u8>, &str)> = vec![
        ("legacy.doc", cfb.to_vec(), "compound file"),
        ("file.pdf", b"%PDF-1.7\n".to_vec(), "PDF"),
        ("empty.docx", Vec::new(), "not a ZIP"),
        ("random.docx", vec![0x42; 64], "not a ZIP"),
        ("flat.fodt", flat_odt.to_vec(), "not a ZIP"),
        ("sheet.ods", ods, "Only OpenDocument text"),
        ("book.xlsb", xlsb, "not supported"),
        (
            "archive.zip",
            plain_zip,
            "not an Office Open XML or OpenDocument",
        ),
    ];
    for (name, bytes, detail) in cases {
        let r = inspect(name, &bytes);
        assert_eq!(r.status, ReportStatus::Unsupported, "{name}");
        assert!(
            r.status_detail.as_deref().unwrap_or("").contains(detail),
            "{name}: {:?}",
            r.status_detail
        );
        assert!(r.findings.is_empty(), "{name}");
        assert!(
            r.checks
                .iter()
                .all(|c| c.status == CheckStatus::NotInspected),
            "{name}"
        );
    }
}

#[test]
fn missing_content_types_parts_fail_cleanly() {
    let bad = fx::minimal_docx()
        .with("[Content_Types].xml", "<Types")
        .zip();
    let r = inspect("bad.docx", &bad);
    assert_eq!(r.status, ReportStatus::Failed);
    let no_main = fx::minimal_docx().without("word/document.xml").zip();
    let r = inspect("nomain.docx", &no_main);
    assert_eq!(r.status, ReportStatus::Failed);
}

// --- Originals are never modified -----------------------------------------------------------

#[test]
fn inspected_files_are_unchanged_and_the_path_is_not_reported() {
    let dir = TempDir::new("unchanged");
    for (name, bytes) in fx::demo_documents() {
        let path = dir.0.join(name);
        std::fs::write(&path, &bytes).expect("write");
        let before_bytes = std::fs::read(&path).expect("read");
        let before_mtime: SystemTime = std::fs::metadata(&path)
            .and_then(|m| m.modified())
            .expect("mtime");
        let before_ro = std::fs::metadata(&path)
            .expect("meta")
            .permissions()
            .readonly();

        let r = inspect_path(&path, &Limits::default());
        assert_eq!(r.status, ReportStatus::Complete, "{name}");
        assert_eq!(r.document.file_name, name);

        assert_eq!(
            std::fs::read(&path).expect("read"),
            before_bytes,
            "{name}: bytes changed"
        );
        let after = std::fs::metadata(&path).expect("meta");
        assert_eq!(
            after.modified().expect("mtime"),
            before_mtime,
            "{name}: mtime changed"
        );
        assert_eq!(after.permissions().readonly(), before_ro);
        // No side files were created next to the document.
        let files = std::fs::read_dir(&dir.0).expect("dir").count();
        assert!(files <= fx::demo_documents().len());

        for text in [
            render::to_json(&r),
            render::to_markdown(&r),
            render::to_html(&r),
        ] {
            let dir_name = dir.0.to_string_lossy();
            assert!(
                !text.contains(dir_name.as_ref()),
                "{name}: report contains the directory"
            );
        }
    }
}

#[test]
fn read_only_files_can_be_inspected() {
    let dir = TempDir::new("readonly");
    let path = dir.0.join("demo.docx");
    std::fs::write(&path, fx::demo_docx().zip()).expect("write");
    let mut perms = std::fs::metadata(&path).expect("meta").permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&path, perms.clone()).expect("set read-only");
    let r = inspect_path(&path, &Limits::default());
    assert_eq!(r.status, ReportStatus::Complete);
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(false);
    std::fs::set_permissions(&path, perms).expect("reset");
}

#[test]
fn missing_files_and_directories_fail_cleanly() {
    let dir = TempDir::new("missing");
    let r = inspect_path(&dir.0.join("nope.docx"), &Limits::default());
    assert_eq!(r.status, ReportStatus::Failed);
    let r = inspect_path(&dir.0, &Limits::default());
    assert_eq!(r.status, ReportStatus::Failed);
}

// --- Output safety -------------------------------------------------------------------------

#[test]
fn hostile_values_are_escaped_in_every_output() {
    let core = r#"<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:creator>&lt;script&gt;alert(1)&lt;/script&gt; [x](javascript:alert(1)) | `code`</dc:creator></cp:coreProperties>"#;
    let r = inspect("<img src=x onerror=alert(1)>.docx", &docx_with_core(core));
    let html = render::to_html(&r);
    assert!(!html.contains("<script"));
    assert!(!html.contains("<img"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(html.contains("default-src 'none'"));
    let md = render::to_markdown(&r);
    assert!(md.contains("\\<script\\>"));
    assert!(md.contains("\\[x\\](javascript:alert(1))"));
    assert!(md.contains("\\|"));
    let json: serde_json::Value = serde_json::from_str(&render::to_json(&r)).expect("valid JSON");
    assert_eq!(
        json["findings"][0]["value"],
        "<script>alert(1)</script> [x](javascript:alert(1)) | `code`"
    );
}

#[test]
fn reports_are_deterministic() {
    let bytes = fx::demo_pptx().zip();
    let a = render::to_json(&inspect("demo.pptx", &bytes));
    let b = render::to_json(&inspect("demo.pptx", &bytes));
    assert_eq!(a, b);
}
