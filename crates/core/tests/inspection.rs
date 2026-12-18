//! Inspection of synthetic documents with known metadata.

use document_privacy_core::report::{CheckId, CheckStatus, Finding, Format, Report, ReportStatus};
use document_privacy_core::{Limits, inspect_bytes};
use document_privacy_fixtures as fx;

fn inspect(name: &str, bytes: &[u8]) -> Report {
    inspect_bytes(name, bytes, &Limits::default())
}

fn find<'a>(report: &'a Report, id: &str) -> &'a Finding {
    report
        .findings
        .iter()
        .find(|f| f.id == id)
        .unwrap_or_else(|| panic!("no finding {id}; found {:?}", ids(report)))
}

fn ids(report: &Report) -> Vec<&'static str> {
    report.findings.iter().map(|f| f.id).collect()
}

fn item<'a>(finding: &'a Finding, label: &str) -> &'a str {
    finding
        .items
        .iter()
        .find(|i| i.label == label)
        .map(|i| i.value.as_str())
        .unwrap_or_else(|| panic!("no item {label} in {:?}", finding.items))
}

fn assert_complete(report: &Report) {
    assert_eq!(
        report.status,
        ReportStatus::Complete,
        "{:#?}",
        report.checks
    );
    assert!(
        report
            .checks
            .iter()
            .all(|c| c.status == CheckStatus::Inspected)
    );
}

#[test]
fn demo_docx_metadata_is_identified() {
    let r = inspect("demo.docx", &fx::demo_docx().zip());
    assert_complete(&r);
    assert_eq!(r.document.format, Format::Docx);
    assert_eq!(r.document.format_label, "Word document");
    assert_eq!(
        find(&r, "ooxml.core.creator").value.as_deref(),
        Some("Ada Lovelace")
    );
    assert_eq!(
        find(&r, "ooxml.core.last_modified_by").value.as_deref(),
        Some("Charles Babbage")
    );
    assert_eq!(
        find(&r, "ooxml.app.company").value.as_deref(),
        Some("Example Engines Ltd")
    );
    assert_eq!(
        find(&r, "ooxml.app.manager").value.as_deref(),
        Some("Mary Somerville")
    );
    assert_eq!(
        find(&r, "ooxml.app.template").value.as_deref(),
        Some("Example-Letterhead.dotx")
    );
    assert_eq!(
        find(&r, "ooxml.app.total_editing_time").value.as_deref(),
        Some("42 minutes")
    );
    assert_eq!(find(&r, "ooxml.core.revision").value.as_deref(), Some("7"));

    let dates = find(&r, "ooxml.core.dates");
    assert_eq!(item(dates, "Created"), "2026-03-01T09:15:00Z");
    assert_eq!(item(dates, "Last printed"), "2026-03-03T08:00:00Z");

    let people = find(&r, "ooxml.people.list");
    assert_eq!(people.count, Some(2));
    assert!(item(people, "Ada Lovelace").contains("ada.lovelace@example.com"));

    let custom = find(&r, "ooxml.custom.properties");
    assert_eq!(custom.count, Some(2));
    assert_eq!(item(custom, "Project code"), "DEMO-0042");

    let comments = find(&r, "ooxml.comments");
    assert_eq!(comments.count, Some(2));
    assert_eq!(item(comments, "Charles Babbage"), "1 comment");

    let changes = find(&r, "ooxml.docx.tracked_changes");
    assert_eq!(
        changes.count,
        Some(3),
        "two insertions (one in the footer) and one deletion"
    );
    assert_eq!(item(changes, "Insertions"), "2");
    assert_eq!(item(changes, "Deletions"), "1");
    assert_eq!(item(changes, "Author: Charles Babbage"), "2 changes");
    assert_eq!(changes.locations, ["word/document.xml", "word/footer1.xml"]);
    assert!(ids(&r).contains(&"ooxml.docx.track_changes_on"));
    assert_eq!(find(&r, "ooxml.docx.revision_save_ids").count, Some(3));
    assert_eq!(find(&r, "ooxml.docx.hidden_text").count, Some(1));

    let links = find(&r, "ooxml.rels.hyperlinks");
    assert_eq!(links.count, Some(1));
    assert!(links.items[0].label.contains("utm_source=demo-newsletter"));
    let external = find(&r, "ooxml.rels.external_resources");
    assert_eq!(
        item(external, "Attached template"),
        "file:///C:/Users/ada/AppData/Roaming/Microsoft/Templates/Example-Letterhead.dotx"
    );
    assert_eq!(find(&r, "ooxml.rels.file_paths").count, Some(1));
    assert_eq!(find(&r, "ooxml.thumbnail").count, Some(1));

    for absent in [
        "ooxml.embedded.objects",
        "ooxml.macros.vba_project",
        "archive.unsafe_entry_names",
    ] {
        assert!(!ids(&r).contains(&absent), "{absent}");
    }
}

#[test]
fn demo_xlsx_metadata_is_identified() {
    let r = inspect("demo.xlsx", &fx::demo_xlsx().zip());
    assert_complete(&r);
    assert_eq!(r.document.format, Format::Xlsx);
    assert_eq!(
        find(&r, "ooxml.core.creator").value.as_deref(),
        Some("Grace Hopper")
    );
    let hidden = find(&r, "ooxml.xlsx.hidden_sheets");
    assert_eq!(hidden.count, Some(2));
    assert_eq!(item(hidden, "Salaries (demo)"), "hidden");
    assert_eq!(item(hidden, "Lookup"), "very hidden");
    let comments = find(&r, "ooxml.comments");
    assert_eq!(comments.count, Some(3));
    assert_eq!(item(comments, "Alan Turing"), "2 comments");
    assert_eq!(item(comments, "Grace Hopper"), "1 comment");
    let external = find(&r, "ooxml.rels.external_resources");
    assert_eq!(
        item(external, "Linked workbook"),
        "file:///C:/Users/grace/Documents/budget-2026.xlsx"
    );
    assert_eq!(find(&r, "ooxml.rels.file_paths").count, Some(1));
}

#[test]
fn demo_pptx_metadata_is_identified() {
    let r = inspect("demo.pptx", &fx::demo_pptx().zip());
    assert_complete(&r);
    assert_eq!(r.document.format, Format::Pptx);
    assert_eq!(
        find(&r, "ooxml.core.creator").value.as_deref(),
        Some("Katherine Johnson")
    );
    let hidden = find(&r, "ooxml.pptx.hidden_slides");
    assert_eq!(hidden.count, Some(1));
    assert_eq!(hidden.locations, ["ppt/slides/slide2.xml"]);
    assert_eq!(find(&r, "ooxml.pptx.speaker_notes").count, Some(1));
    let comments = find(&r, "ooxml.comments");
    assert_eq!(comments.count, Some(2));
    assert_eq!(item(comments, "Dorothy Vaughan"), "1 comment");
    let embedded = find(&r, "ooxml.embedded.objects");
    assert_eq!(embedded.count, Some(1));
    assert_eq!(embedded.items[0].label, "Demo_Workbook.xlsx");
    let external = find(&r, "ooxml.rels.external_resources");
    assert_eq!(
        item(external, "Linked image"),
        "file://fileserver.example/marketing/logo.png"
    );
    assert_eq!(find(&r, "ooxml.people.list").count, Some(2));
}

#[test]
fn demo_odt_metadata_is_identified() {
    let r = inspect("demo.odt", &fx::demo_odt().zip());
    assert_complete(&r);
    assert_eq!(r.document.format, Format::Odt);
    assert_eq!(
        find(&r, "odf.meta.initial_creator").value.as_deref(),
        Some("Ada Lovelace")
    );
    assert_eq!(
        find(&r, "odf.meta.creator").value.as_deref(),
        Some("Charles Babbage")
    );
    assert_eq!(
        find(&r, "odf.meta.printed_by").value.as_deref(),
        Some("Mary Somerville")
    );
    assert_eq!(
        find(&r, "odf.meta.generator").value.as_deref(),
        Some("ExampleOffice/1.0")
    );
    assert_eq!(
        item(find(&r, "odf.meta.editing_statistics"), "Editing cycles"),
        "12"
    );
    assert_eq!(
        item(find(&r, "odf.meta.descriptive"), "Keywords"),
        "demo, synthetic"
    );
    assert_eq!(
        item(find(&r, "odf.meta.user_defined"), "Project code"),
        "DEMO-0042"
    );
    assert_eq!(
        find(&r, "odf.meta.template").value.as_deref(),
        Some("file:///home/ada/Templates/letterhead.ott")
    );
    assert_eq!(
        find(&r, "odf.settings.printer_name").value.as_deref(),
        Some("Office-Printer-3rd-Floor")
    );
    assert!(ids(&r).contains(&"odf.settings.record_changes"));

    let comments = find(&r, "odf.annotations");
    assert_eq!(comments.count, Some(2));
    assert_eq!(item(comments, "Ada Lovelace"), "1 comment");
    let changes = find(&r, "odf.tracked_changes");
    assert_eq!(changes.count, Some(2));
    assert_eq!(item(changes, "Author: Charles Babbage"), "1 change");
    assert_eq!(find(&r, "odf.links.hyperlinks").count, Some(1));
    assert_eq!(
        item(find(&r, "odf.links.external_resources"), "Linked image"),
        "../shared/logo.png"
    );
    let paths = find(&r, "odf.links.file_paths");
    assert_eq!(
        paths.count,
        Some(2),
        "the template and the relative image link"
    );
    assert_eq!(item(find(&r, "odf.hidden.text"), "Hidden paragraphs"), "1");
    assert_eq!(find(&r, "odf.thumbnail").count, Some(1));
    // A file-path finding appears once, not once per part.
    assert_eq!(
        ids(&r)
            .iter()
            .filter(|i| **i == "odf.links.file_paths")
            .count(),
        1
    );
}

#[test]
fn documents_without_metadata_have_no_findings() {
    for (name, bytes) in [
        ("minimal.docx", fx::minimal_docx().zip()),
        ("minimal.xlsx", fx::minimal_xlsx().zip()),
        ("minimal.pptx", fx::minimal_pptx().zip()),
        ("minimal.odt", fx::minimal_odt().zip()),
    ] {
        let r = inspect(name, &bytes);
        assert_complete(&r);
        assert!(r.findings.is_empty(), "{name}: {:?}", ids(&r));
    }
}

#[test]
fn every_check_is_listed_in_a_fixed_order() {
    for r in [
        inspect("demo.docx", &fx::demo_docx().zip()),
        inspect("x.bin", b"not a document"),
    ] {
        let order: Vec<CheckId> = r.checks.iter().map(|c| c.id).collect();
        assert_eq!(order, CheckId::ALL);
        for check in &r.checks {
            let n = r.findings.iter().filter(|f| f.check == check.id).count();
            assert_eq!(check.findings, n);
        }
    }
}

#[test]
fn macro_enabled_documents_are_flagged_by_presence_only() {
    let types = r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="bin" ContentType="application/vnd.ms-office.vbaProject"/><Override PartName="/word/document.xml" ContentType="application/vnd.ms-word.document.macroEnabled.main+xml"/><Override PartName="/word/embeddings/oleObject1.bin" ContentType="application/vnd.openxmlformats-officedocument.oleObject"/><Override PartName="/word/activeX/activeX1.xml" ContentType="application/vnd.ms-office.activeX+xml"/></Types>"#;
    // The "VBA project" is junk: it must never be parsed, so it cannot fail.
    let docm = fx::minimal_docx()
        .with("[Content_Types].xml", types)
        .with(
            "word/vbaProject.bin",
            b"\x00\x01 not a real VBA project \xff\xfe",
        )
        .with("word/embeddings/oleObject1.bin", b"not a real OLE object")
        .with(
            "word/activeX/activeX1.xml",
            "<ax:ocx xmlns:ax=\"http://schemas.microsoft.com/office/2006/activeX\"/>",
        )
        .zip();
    let r = inspect("macro.docm", &docm);
    assert_complete(&r);
    assert_eq!(r.document.format_label, "Word macro-enabled document");
    assert_eq!(find(&r, "ooxml.macros.vba_project").count, Some(1));
    assert!(ids(&r).contains(&"ooxml.macros.macro_enabled_type"));
    assert_eq!(find(&r, "ooxml.macros.activex_controls").count, Some(1));
    let embedded = find(&r, "ooxml.embedded.objects");
    assert_eq!(embedded.items[0].label, "oleObject1.bin");
}

#[test]
fn odt_macros_scripts_and_event_listeners_are_flagged() {
    let content = fx::odt_content(
        r#"<text:p><text:a xlink:href="vnd.sun.star.script:Standard.Module1.Main?language=Basic&amp;location=document">Run</text:a></text:p><office:event-listeners><script:event-listener script:language="ooo:script" script:event-name="dom:load" xlink:href="vnd.sun.star.script:Standard.Module1.OnLoad?language=Basic&amp;location=document"/></office:event-listeners><text:p><draw:object xlink:href="./Object 1" xlink:type="simple"/></text:p>"#,
    );
    let odt = fx::minimal_odt()
        .with("content.xml", content)
        .with("Basic/Standard/Module1.xml", "REM junk that is never read")
        .with("Basic/Standard/script-lb.xml", "<x/>")
        .with("Scripts/python/macro.py", "print('never run')")
        .with("Object 1/content.xml", "<x/>")
        .zip();
    let r = inspect("macros.odt", &odt);
    assert_complete(&r);
    assert_eq!(find(&r, "odf.macros.basic").count, Some(1));
    assert_eq!(find(&r, "odf.macros.scripts").count, Some(1));
    assert_eq!(find(&r, "odf.macros.event_listeners").count, Some(2));
    assert_eq!(find(&r, "odf.embedded.objects").count, Some(1));
    // The internal object reference is not an external resource.
    assert!(!ids(&r).contains(&"odf.links.external_resources"));
    assert!(!ids(&r).contains(&"odf.links.hyperlinks"));
}

#[test]
fn encrypted_odt_parts_are_marked_not_inspected() {
    let manifest = r#"<?xml version="1.0" encoding="UTF-8"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.text"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"><manifest:encryption-data manifest:checksum-type="SHA1/1K" manifest:checksum="AAAA"><manifest:algorithm manifest:algorithm-name="Blowfish CFB" manifest:initialisation-vector="AAAA"/></manifest:encryption-data></manifest:file-entry></manifest:manifest>"#;
    let odt = fx::minimal_odt()
        .with("META-INF/manifest.xml", manifest)
        .with("content.xml", b"\x8f\x01\x02 encrypted bytes")
        .zip();
    let r = inspect("locked.odt", &odt);
    assert_eq!(r.status, ReportStatus::Partial);
    let comments = r.checks.iter().find(|c| c.id == CheckId::Comments).unwrap();
    assert_eq!(comments.status, CheckStatus::NotInspected);
    assert!(comments.notes[0].contains("encrypted"));
    let people = r.checks.iter().find(|c| c.id == CheckId::People).unwrap();
    assert_eq!(
        people.status,
        CheckStatus::Inspected,
        "meta.xml is not encrypted here"
    );
}

#[test]
fn values_are_cleaned_for_display() {
    let core = "<?xml version=\"1.0\"?><cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:creator>  Eve\u{202E}gnp.exe \n <![CDATA[<script>]]></dc:creator></cp:coreProperties>";
    let types = r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/></Types>"#;
    let docx = fx::minimal_docx()
        .with("[Content_Types].xml", types)
        .with("docProps/core.xml", core)
        .zip();
    let r = inspect("x.docx", &docx);
    assert_eq!(
        find(&r, "ooxml.core.creator").value.as_deref(),
        Some("Eve[U+202E]gnp.exe <script>")
    );
}

#[test]
fn renamed_parts_are_found_by_content_type() {
    // Comments stored under an unusual name are still found through [Content_Types].xml.
    let base = fx::demo_docx().zip();
    let r1 = inspect("a.docx", &base);
    let types = r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/notes-from-review.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml"/></Types>"#;
    let comments = r#"<w:comments xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:comment w:id="0" w:author="Hidden Reviewer"/></w:comments>"#;
    let renamed = fx::minimal_docx()
        .with("[Content_Types].xml", types)
        .with("word/notes-from-review.xml", comments)
        .zip();
    let r2 = inspect("b.docx", &renamed);
    assert_eq!(find(&r1, "ooxml.comments").count, Some(2));
    assert_eq!(
        item(find(&r2, "ooxml.comments"), "Hidden Reviewer"),
        "1 comment"
    );
}
