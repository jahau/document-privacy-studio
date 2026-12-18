//! Synthetic office documents with known metadata, built in code.
//!
//! Everything here is invented: the people are historical figures used as
//! obviously fictional sample data, organisations and hosts use reserved
//! `example` names, and no real document was used as a source. The packages are
//! written deterministically (fixed timestamps, fixed entry order), so the demo
//! files under `examples/documents/` can be regenerated with the same content with
//! `cargo run -p document-privacy-fixtures --bin make-demo-documents`.

use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

/// An ordered list of package parts that can be modified before zipping.
#[derive(Debug, Clone, Default)]
pub struct Package {
    parts: Vec<(String, Vec<u8>)>,
}

impl Package {
    pub fn new() -> Self {
        Package::default()
    }

    /// Adds a part, or replaces the content of a part with the same name.
    pub fn with(mut self, name: &str, content: impl AsRef<[u8]>) -> Self {
        let content = content.as_ref().to_vec();
        match self.parts.iter_mut().find(|(n, _)| n == name) {
            Some(part) => part.1 = content,
            None => self.parts.push((name.to_owned(), content)),
        }
        self
    }

    /// Removes a part.
    pub fn without(mut self, name: &str) -> Self {
        self.parts.retain(|(n, _)| n != name);
        self
    }

    /// Writes the package as a ZIP archive. `mimetype` (ODF) is stored
    /// uncompressed; everything else is deflated.
    pub fn zip(&self) -> Vec<u8> {
        self.write(CompressionMethod::Deflated)
    }

    /// Writes the package without compression, so the entries of the committed
    /// demo documents are readable as-is and do not depend on the compressor.
    pub fn zip_stored(&self) -> Vec<u8> {
        self.write(CompressionMethod::Stored)
    }

    fn write(&self, compression: CompressionMethod) -> Vec<u8> {
        let mut w = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in &self.parts {
            let method = if name == "mimetype" {
                CompressionMethod::Stored
            } else {
                compression
            };
            let options = SimpleFileOptions::default()
                .compression_method(method)
                .last_modified_time(DateTime::default())
                .unix_permissions(0o644);
            w.start_file(name.as_str(), options)
                .expect("start zip entry");
            w.write_all(content).expect("write zip entry");
        }
        w.finish().expect("finish zip").into_inner()
    }
}

/// Builds a ZIP archive from raw entries, with a chosen compression method
/// (for malformed-archive tests).
pub fn raw_zip(entries: &[(&str, &[u8])], method: CompressionMethod) -> Vec<u8> {
    let mut w = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in entries {
        let options = SimpleFileOptions::default()
            .compression_method(method)
            .last_modified_time(DateTime::default())
            .large_file(content.len() > u32::MAX as usize / 2);
        w.start_file(*name, options).expect("start zip entry");
        w.write_all(content).expect("write zip entry");
    }
    w.finish().expect("finish zip").into_inner()
}

/// A 1x1 PNG, used as a thumbnail.
pub const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0xF0,
    0x1F, 0x00, 0x05, 0x00, 0x01, 0xFF, 0x89, 0x99, 0x3D, 0x1D, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

const XML_DECL: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;

fn xml(body: &str) -> String {
    format!("{XML_DECL}\n{body}")
}

// --- Word ---------------------------------------------------------------------------------

const W_NS: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml""#;

/// A minimal Word document without any metadata.
pub fn minimal_docx() -> Package {
    Package::new()
        .with(
            "[Content_Types].xml",
            xml(r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#),
        )
        .with(
            "_rels/.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#),
        )
        .with(
            "word/document.xml",
            xml(&format!(r#"<w:document {W_NS}><w:body><w:p><w:r><w:t>Hello.</w:t></w:r></w:p></w:body></w:document>"#)),
        )
}

/// The demo Word document: author fields, company, custom properties, people
/// with account ids, comments, tracked changes, hidden text, a hyperlink, an
/// attached template on a local path, change tracking switched on, revision
/// save ids and a thumbnail.
pub fn demo_docx() -> Package {
    Package::new()
        .with(
            "[Content_Types].xml",
            xml(r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/comments.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml"/><Override PartName="/word/people.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.people+xml"/><Override PartName="/word/settings.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"/><Override PartName="/word/footer1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/><Override PartName="/docProps/custom.xml" ContentType="application/vnd.openxmlformats-officedocument.custom-properties+xml"/></Types>"#),
        )
        .with(
            "_rels/.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/><Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/custom-properties" Target="docProps/custom.xml"/><Relationship Id="rId5" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail" Target="docProps/thumbnail.png"/></Relationships>"#),
        )
        .with("docProps/core.xml", xml(&core_props(
            "Ada Lovelace",
            "Charles Babbage",
            "Notes on the Analytical Engine (demo)",
            "Synthetic demo document",
            "demo; synthetic; metadata",
            "7",
            Some("2026-03-03T08:00:00Z"),
        )))
        .with(
            "docProps/app.xml",
            xml(r#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><Template>Example-Letterhead.dotx</Template><TotalTime>42</TotalTime><Pages>1</Pages><Words>40</Words><Application>Example Office Writer</Application><DocSecurity>0</DocSecurity><Company>Example Engines Ltd</Company><Manager>Mary Somerville</Manager><AppVersion>1.0</AppVersion></Properties>"#),
        )
        .with("docProps/custom.xml", xml(CUSTOM_PROPS))
        .with("docProps/thumbnail.png", TINY_PNG)
        .with(
            "word/_rels/document.xml.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="comments.xml"/><Relationship Id="rId2" Type="http://schemas.microsoft.com/office/2011/relationships/people" Target="people.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings" Target="settings.xml"/><Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://example.com/engine?utm_source=demo-newsletter" TargetMode="External"/><Relationship Id="rId5" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer1.xml"/></Relationships>"#),
        )
        .with(
            "word/document.xml",
            xml(&format!(
                r#"<w:document {W_NS}><w:body><w:p><w:r><w:t xml:space="preserve">The engine can compute </w:t></w:r><w:ins w:id="1" w:author="Charles Babbage" w:date="2026-03-02T10:00:00Z"><w:r><w:t xml:space="preserve">Bernoulli numbers </w:t></w:r></w:ins><w:del w:id="2" w:author="Ada Lovelace" w:date="2026-03-02T11:00:00Z"><w:r><w:delText xml:space="preserve">anything at all </w:delText></w:r></w:del><w:r><w:t>in principle.</w:t></w:r></w:p><w:p><w:commentRangeStart w:id="0"/><w:r><w:t>See the published notes.</w:t></w:r><w:commentRangeEnd w:id="0"/><w:r><w:commentReference w:id="0"/></w:r><w:commentRangeStart w:id="1"/><w:r><w:t xml:space="preserve"> </w:t></w:r><w:commentRangeEnd w:id="1"/><w:r><w:commentReference w:id="1"/></w:r></w:p><w:p><w:hyperlink r:id="rId4"><w:r><w:t>Project page</w:t></w:r></w:hyperlink></w:p><w:p><w:r><w:rPr><w:vanish/></w:rPr><w:t>Internal: budget figures are still draft.</w:t></w:r></w:p><w:sectPr><w:footerReference w:type="default" r:id="rId5"/></w:sectPr></w:body></w:document>"#
            )),
        )
        .with(
            "word/footer1.xml",
            xml(&format!(
                r#"<w:ftr {W_NS}><w:p><w:ins w:id="3" w:author="Charles Babbage" w:date="2026-03-02T12:00:00Z"><w:r><w:t>Draft</w:t></w:r></w:ins></w:p></w:ftr>"#
            )),
        )
        .with(
            "word/comments.xml",
            xml(&format!(
                r#"<w:comments {W_NS}><w:comment w:id="0" w:author="Charles Babbage" w:date="2026-03-02T09:30:00Z" w:initials="CB"><w:p><w:r><w:t>Check this against the lecture notes.</w:t></w:r></w:p></w:comment><w:comment w:id="1" w:author="Ada Lovelace" w:date="2026-03-02T09:45:00Z" w:initials="AL"><w:p><w:r><w:t>Done.</w:t></w:r></w:p></w:comment></w:comments>"#
            )),
        )
        .with(
            "word/people.xml",
            xml(&format!(
                r#"<w15:people {W_NS}><w15:person w15:author="Ada Lovelace"><w15:presenceInfo w15:providerId="AD" w15:userId="ada.lovelace@example.com"/></w15:person><w15:person w15:author="Charles Babbage"><w15:presenceInfo w15:providerId="None" w15:userId="Charles Babbage"/></w15:person></w15:people>"#
            )),
        )
        .with(
            "word/settings.xml",
            xml(&format!(
                r#"<w:settings {W_NS}><w:trackRevisions/><w:attachedTemplate r:id="rId1"/><w:rsids><w:rsidRoot w:val="00A1B2C3"/><w:rsid w:val="00A1B2C3"/><w:rsid w:val="00D4E5F6"/></w:rsids></w:settings>"#
            )),
        )
        .with(
            "word/_rels/settings.xml.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/attachedTemplate" Target="file:///C:/Users/ada/AppData/Roaming/Microsoft/Templates/Example-Letterhead.dotx" TargetMode="External"/></Relationships>"#),
        )
}

fn core_props(
    creator: &str,
    last_modified_by: &str,
    title: &str,
    subject: &str,
    keywords: &str,
    revision: &str,
    last_printed: Option<&str>,
) -> String {
    let printed = last_printed
        .map(|p| format!("<cp:lastPrinted>{p}</cp:lastPrinted>"))
        .unwrap_or_default();
    format!(
        r#"<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:dcmitype="http://purl.org/dc/dcmitype/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:title>{title}</dc:title><dc:subject>{subject}</dc:subject><dc:creator>{creator}</dc:creator><cp:keywords>{keywords}</cp:keywords><cp:lastModifiedBy>{last_modified_by}</cp:lastModifiedBy><cp:revision>{revision}</cp:revision>{printed}<dcterms:created xsi:type="dcterms:W3CDTF">2026-03-01T09:15:00Z</dcterms:created><dcterms:modified xsi:type="dcterms:W3CDTF">2026-03-04T16:40:00Z</dcterms:modified></cp:coreProperties>"#
    )
}

const CUSTOM_PROPS: &str = r#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><property fmtid="{D5CDD505-2E9C-101B-9397-08002B2CF9AE}" pid="2" name="Project code"><vt:lpwstr>DEMO-0042</vt:lpwstr></property><property fmtid="{D5CDD505-2E9C-101B-9397-08002B2CF9AE}" pid="3" name="MSIP_Label_00000000-0000-0000-0000-000000000000_SiteId"><vt:lpwstr>11111111-2222-3333-4444-555555555555</vt:lpwstr></property></Properties>"#;

// --- Excel --------------------------------------------------------------------------------

const S_NS: &str = r#"xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;

fn xlsx_content_types(extra: &str) -> String {
    xml(&format!(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="vml" ContentType="application/vnd.openxmlformats-officedocument.vmlDrawing"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>{extra}</Types>"#
    ))
}

/// A minimal workbook without any metadata.
pub fn minimal_xlsx() -> Package {
    Package::new()
        .with("[Content_Types].xml", xlsx_content_types(""))
        .with(
            "_rels/.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#),
        )
        .with(
            "xl/workbook.xml",
            xml(&format!(r#"<workbook {S_NS}><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>"#)),
        )
        .with(
            "xl/_rels/workbook.xml.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#),
        )
        .with(
            "xl/worksheets/sheet1.xml",
            xml(&format!(r#"<worksheet {S_NS}><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Hello</t></is></c></row></sheetData></worksheet>"#)),
        )
}

/// The demo workbook: author fields, a hidden and a very hidden sheet, legacy
/// comments by two authors and a link to another workbook on a local path.
pub fn demo_xlsx() -> Package {
    let sheet = |name: &str| {
        xml(&format!(
            r#"<worksheet {S_NS}><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>{name}</t></is></c><c r="B1"><v>42</v></c></row></sheetData></worksheet>"#
        ))
    };
    Package::new()
        .with(
            "[Content_Types].xml",
            xlsx_content_types(r#"<Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet3.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/comments1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml"/><Override PartName="/xl/externalLinks/externalLink1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.externalLink+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>"#),
        )
        .with(
            "_rels/.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/></Relationships>"#),
        )
        .with("docProps/core.xml", xml(&core_props(
            "Grace Hopper",
            "Alan Turing",
            "Quarterly figures (demo)",
            "Synthetic demo workbook",
            "demo",
            "3",
            None,
        )))
        .with(
            "docProps/app.xml",
            xml(r#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>Example Office Sheets</Application><Company>Example Computing Lab</Company><AppVersion>1.0</AppVersion></Properties>"#),
        )
        .with(
            "xl/workbook.xml",
            xml(&format!(
                r#"<workbook {S_NS}><sheets><sheet name="Summary" sheetId="1" r:id="rId1"/><sheet name="Salaries (demo)" sheetId="2" state="hidden" r:id="rId2"/><sheet name="Lookup" sheetId="3" state="veryHidden" r:id="rId3"/></sheets><externalReferences><externalReference r:id="rId4"/></externalReferences></workbook>"#
            )),
        )
        .with(
            "xl/_rels/workbook.xml.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet3.xml"/><Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLink" Target="externalLinks/externalLink1.xml"/></Relationships>"#),
        )
        .with(
            "xl/worksheets/sheet1.xml",
            xml(&format!(
                r#"<worksheet {S_NS}><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Summary</t></is></c><c r="B1"><v>42</v></c></row></sheetData><legacyDrawing r:id="rId2"/></worksheet>"#
            )),
        )
        .with(
            "xl/worksheets/_rels/sheet1.xml.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="../comments1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/vmlDrawing" Target="../drawings/vmlDrawing1.vml"/></Relationships>"#),
        )
        .with("xl/worksheets/sheet2.xml", sheet("Salaries (demo)"))
        .with("xl/worksheets/sheet3.xml", sheet("Lookup"))
        .with(
            "xl/comments1.xml",
            xml(&format!(
                r#"<comments {S_NS}><authors><author>Grace Hopper</author><author>Alan Turing</author></authors><commentList><comment ref="A1" authorId="0"><text><r><t>Numbers are synthetic.</t></r></text></comment><comment ref="B1" authorId="1"><text><r><t>Checked.</t></r></text></comment><comment ref="B1" authorId="1"><text><r><t>Second look.</t></r></text></comment></commentList></comments>"#
            )),
        )
        .with(
            "xl/drawings/vmlDrawing1.vml",
            r##"<xml xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:x="urn:schemas-microsoft-com:office:excel"><v:shape type="#_x0000_t202" style="visibility:hidden"><x:ClientData ObjectType="Note"><x:Row>0</x:Row><x:Column>0</x:Column></x:ClientData></v:shape><v:shape type="#_x0000_t202" style="visibility:hidden"><x:ClientData ObjectType="Note"><x:Row>0</x:Row><x:Column>1</x:Column></x:ClientData></v:shape></xml>"##,
        )
        .with(
            "xl/externalLinks/externalLink1.xml",
            xml(&format!(
                r#"<externalLink {S_NS}><externalBook r:id="rId1"><sheetNames><sheetName val="Budget"/></sheetNames></externalBook></externalLink>"#
            )),
        )
        .with(
            "xl/externalLinks/_rels/externalLink1.xml.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLinkPath" Target="file:///C:/Users/grace/Documents/budget-2026.xlsx" TargetMode="External"/></Relationships>"#),
        )
}

// --- PowerPoint ---------------------------------------------------------------------------

const P_NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;

fn pptx_base(extra_types: &str, slides: &[(&str, bool)]) -> Package {
    let mut types = String::new();
    let mut ids = String::new();
    let mut rels = String::from(
        r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="slideMasters/slideMaster1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="theme/theme1.xml"/>"#,
    );
    for (i, _) in slides.iter().enumerate() {
        let n = i + 1;
        types.push_str(&format!(
            r#"<Override PartName="/ppt/slides/slide{n}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>"#
        ));
        ids.push_str(&format!(
            r#"<p:sldId id="{}" r:id="rId{}"/>"#,
            255 + n,
            10 + n
        ));
        rels.push_str(&format!(
            r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide{n}.xml"/>"#,
            10 + n
        ));
    }
    let mut pkg = Package::new()
        .with(
            "[Content_Types].xml",
            xml(&format!(
                r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/><Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/><Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/><Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>{types}{extra_types}</Types>"#
            )),
        )
        .with(
            "_rels/.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/></Relationships>"#),
        )
        .with(
            "ppt/presentation.xml",
            xml(&format!(
                r#"<p:presentation {P_NS}><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx="9144000" cy="6858000"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#
            )),
        )
        .with("ppt/_rels/presentation.xml.rels", xml(&format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#)))
        .with(
            "ppt/slideMasters/slideMaster1.xml",
            xml(&format!(
                r#"<p:sldMaster {P_NS}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld><p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/><p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst></p:sldMaster>"#
            )),
        )
        .with(
            "ppt/slideMasters/_rels/slideMaster1.xml.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/></Relationships>"#),
        )
        .with(
            "ppt/slideLayouts/slideLayout1.xml",
            xml(&format!(
                r#"<p:sldLayout {P_NS} type="blank"><p:cSld name="Blank"><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld></p:sldLayout>"#
            )),
        )
        .with(
            "ppt/slideLayouts/_rels/slideLayout1.xml.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/></Relationships>"#),
        )
        .with("ppt/theme/theme1.xml", xml(THEME));
    for (i, (text, hidden)) in slides.iter().enumerate() {
        let n = i + 1;
        let show = if *hidden { r#" show="0""# } else { "" };
        pkg = pkg
            .with(
                &format!("ppt/slides/slide{n}.xml"),
                xml(&format!(
                    r#"<p:sld {P_NS}{show}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/><p:sp><p:nvSpPr><p:cNvPr id="2" name="Text"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="457200" y="457200"/><a:ext cx="8229600" cy="914400"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang="en-GB"/><a:t>{text}</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>"#
                )),
            )
            .with(
                &format!("ppt/slides/_rels/slide{n}.xml.rels"),
                xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/></Relationships>"#),
            );
    }
    pkg
}

const THEME: &str = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Demo"><a:themeElements><a:clrScheme name="Demo"><a:dk1><a:srgbClr val="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="1F2937"/></a:dk2><a:lt2><a:srgbClr val="F3F4F6"/></a:lt2><a:accent1><a:srgbClr val="2563EB"/></a:accent1><a:accent2><a:srgbClr val="16A34A"/></a:accent2><a:accent3><a:srgbClr val="CA8A04"/></a:accent3><a:accent4><a:srgbClr val="DC2626"/></a:accent4><a:accent5><a:srgbClr val="7C3AED"/></a:accent5><a:accent6><a:srgbClr val="0891B2"/></a:accent6><a:hlink><a:srgbClr val="2563EB"/></a:hlink><a:folHlink><a:srgbClr val="7C3AED"/></a:folHlink></a:clrScheme><a:fontScheme name="Demo"><a:majorFont><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/></a:majorFont><a:minorFont><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/></a:minorFont></a:fontScheme><a:fmtScheme name="Demo"><a:fillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:fillStyleLst><a:lnStyleLst><a:ln w="6350"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="12700"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="19050"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln></a:lnStyleLst><a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst><a:bgFillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"#;

/// A minimal presentation with one slide and no metadata.
pub fn minimal_pptx() -> Package {
    pptx_base("", &[("Hello", false)])
        .without("_rels/.rels")
        .with(
            "_rels/.rels",
            xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/></Relationships>"#),
        )
}

/// The demo presentation: author fields, a hidden slide, speaker notes, legacy
/// comments, an embedded workbook and a linked image on a network share.
pub fn demo_pptx() -> Package {
    let embedded = demo_xlsx().zip_stored();
    pptx_base(
        r#"<Override PartName="/ppt/notesSlides/notesSlide1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml"/><Override PartName="/ppt/commentAuthors.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.commentAuthors+xml"/><Override PartName="/ppt/comments/comment1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.comments+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/><Default Extension="xlsx" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"/>"#,
        &[("Roadmap (demo)", false), ("Draft pricing (hidden demo slide)", true)],
    )
    .with("docProps/core.xml", xml(&core_props(
        "Katherine Johnson",
        "Dorothy Vaughan",
        "Roadmap (demo)",
        "Synthetic demo presentation",
        "demo",
        "12",
        None,
    )))
    .with(
        "docProps/app.xml",
        xml(r#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><TotalTime>95</TotalTime><Application>Example Office Slides</Application><Company>Example Flight Research</Company><AppVersion>1.0</AppVersion></Properties>"#),
    )
    .with(
        "ppt/slides/_rels/slide1.xml.rels",
        xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide" Target="../notesSlides/notesSlide1.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="../comments/comment1.xml"/><Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/package" Target="../embeddings/Demo_Workbook.xlsx"/><Relationship Id="rId5" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="file://fileserver.example/marketing/logo.png" TargetMode="External"/></Relationships>"#),
    )
    .with(
        "ppt/notesSlides/notesSlide1.xml",
        xml(&format!(
            r#"<p:notes {P_NS}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/><p:sp><p:nvSpPr><p:cNvPr id="2" name="Notes"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>Mention that the launch date is not public yet.</a:t></a:r></a:p></p:txBody></p:sp><p:sp><p:nvSpPr><p:cNvPr id="3" name="Slide number"/><p:cNvSpPr/><p:nvPr><p:ph type="sldNum" idx="2"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:fld id="{{B6F15528-21DE-4FAA-801E-634DDDAF4B2B}}" type="slidenum"><a:t>1</a:t></a:fld></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:notes>"#
        )),
    )
    .with(
        "ppt/notesSlides/_rels/notesSlide1.xml.rels",
        xml(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="../slides/slide1.xml"/></Relationships>"#),
    )
    .with(
        "ppt/commentAuthors.xml",
        xml(&format!(
            r#"<p:cmAuthorLst {P_NS}><p:cmAuthor id="0" name="Katherine Johnson" initials="KJ" lastIdx="1" clrIdx="0"/><p:cmAuthor id="1" name="Dorothy Vaughan" initials="DV" lastIdx="1" clrIdx="1"/></p:cmAuthorLst>"#
        )),
    )
    .with(
        "ppt/comments/comment1.xml",
        xml(&format!(
            r#"<p:cmLst {P_NS}><p:cm authorId="0" dt="2026-04-01T10:00:00.000" idx="1"><p:pos x="10" y="10"/><p:text>Is this date confirmed?</p:text></p:cm><p:cm authorId="1" dt="2026-04-01T11:00:00.000" idx="1"><p:pos x="10" y="20"/><p:text>Not yet.</p:text></p:cm></p:cmLst>"#
        )),
    )
    .with("ppt/embeddings/Demo_Workbook.xlsx", embedded)
}

// --- OpenDocument text --------------------------------------------------------------------

const ODF_NS: &str = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" xmlns:script="urn:oasis:names:tc:opendocument:xmlns:script:1.0" office:version="1.3""#;

fn odt_manifest(extra: &str) -> String {
    xml(&format!(
        r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:version="1.3" manifest:media-type="application/vnd.oasis.opendocument.text"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="styles.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="meta.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="settings.xml" manifest:media-type="text/xml"/>{extra}</manifest:manifest>"#
    ))
}

/// The content.xml of an ODT with the given body.
pub fn odt_content(body: &str) -> String {
    xml(&format!(
        r#"<office:document-content {ODF_NS}><office:body><office:text>{body}</office:text></office:body></office:document-content>"#
    ))
}

/// A minimal text document without any metadata.
pub fn minimal_odt() -> Package {
    Package::new()
        .with("mimetype", "application/vnd.oasis.opendocument.text")
        .with("META-INF/manifest.xml", odt_manifest(""))
        .with("content.xml", odt_content("<text:p>Hello.</text:p>"))
        .with(
            "styles.xml",
            xml(&format!(r#"<office:document-styles {ODF_NS}/>"#)),
        )
        .with(
            "meta.xml",
            xml(&format!(
                r#"<office:document-meta {ODF_NS}><office:meta/></office:document-meta>"#
            )),
        )
        .with(
            "settings.xml",
            xml(&format!(r#"<office:document-settings {ODF_NS}/>"#)),
        )
}

/// The demo text document: creator fields, dates, editing statistics, a
/// template on a local path, a custom field, a printer name, comments,
/// tracked changes with change recording on, a hidden paragraph, a hyperlink, a
/// linked image outside the package and a thumbnail.
pub fn demo_odt() -> Package {
    Package::new()
        .with("mimetype", "application/vnd.oasis.opendocument.text")
        .with(
            "META-INF/manifest.xml",
            odt_manifest(r#"<manifest:file-entry manifest:full-path="Thumbnails/thumbnail.png" manifest:media-type="image/png"/>"#),
        )
        .with(
            "meta.xml",
            xml(&format!(
                r#"<office:document-meta {ODF_NS}><office:meta><meta:initial-creator>Ada Lovelace</meta:initial-creator><dc:creator>Charles Babbage</dc:creator><meta:printed-by>Mary Somerville</meta:printed-by><meta:creation-date>2026-02-10T08:30:00</meta:creation-date><dc:date>2026-02-12T17:05:00</dc:date><meta:print-date>2026-02-11T09:00:00</meta:print-date><meta:editing-cycles>12</meta:editing-cycles><meta:editing-duration>PT3H25M</meta:editing-duration><meta:generator>ExampleOffice/1.0</meta:generator><dc:title>Meeting notes (demo)</dc:title><dc:subject>Synthetic demo document</dc:subject><meta:keyword>demo</meta:keyword><meta:keyword>synthetic</meta:keyword><meta:template xlink:type="simple" xlink:actuate="onRequest" xlink:title="Letterhead" xlink:href="file:///home/ada/Templates/letterhead.ott"/><meta:user-defined meta:name="Project code" meta:value-type="string">DEMO-0042</meta:user-defined></office:meta></office:document-meta>"#
            )),
        )
        .with(
            "settings.xml",
            xml(&format!(
                r#"<office:document-settings {ODF_NS}><office:settings><config:config-item-set config:name="ooo:configuration-settings"><config:config-item config:name="PrinterName" config:type="string">Office-Printer-3rd-Floor</config:config-item><config:config-item config:name="RecordChanges" config:type="boolean">true</config:config-item></config:config-item-set></office:settings></office:document-settings>"#
            )),
        )
        .with(
            "content.xml",
            odt_content(
                r#"<text:tracked-changes><text:changed-region text:id="ct1"><text:insertion><office:change-info><dc:creator>Ada Lovelace</dc:creator><dc:date>2026-02-11T10:00:00</dc:date></office:change-info></text:insertion></text:changed-region><text:changed-region text:id="ct2"><text:deletion><office:change-info><dc:creator>Charles Babbage</dc:creator><dc:date>2026-02-11T11:00:00</dc:date></office:change-info><text:p>Old wording.</text:p></text:deletion></text:changed-region></text:tracked-changes><text:p>Agenda <text:change-start text:change-id="ct1"/>and minutes<text:change-end text:change-id="ct1"/><text:change text:change-id="ct2"/>.<office:annotation><dc:creator>Charles Babbage</dc:creator><dc:date>2026-02-11T12:00:00</dc:date><text:p>Who takes the minutes?</text:p></office:annotation></text:p><text:p><office:annotation><dc:creator>Ada Lovelace</dc:creator><dc:date>2026-02-11T12:30:00</dc:date><text:p>I will.</text:p></office:annotation>See <text:a xlink:type="simple" xlink:href="https://example.org/minutes?ref=demo">the minutes page</text:a>.</text:p><text:hidden-paragraph text:condition="ooow:1" text:is-hidden="true"/><text:p><draw:frame draw:name="Logo" svg:width="2cm" svg:height="1cm"><draw:image xlink:type="simple" xlink:href="../shared/logo.png" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame></text:p>"#,
            ),
        )
        .with("styles.xml", xml(&format!(r#"<office:document-styles {ODF_NS}/>"#)))
        .with("Thumbnails/thumbnail.png", TINY_PNG)
}

/// The demo documents with their file names, in a fixed order.
pub fn demo_documents() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("demo.docx", demo_docx().zip_stored()),
        ("demo.xlsx", demo_xlsx().zip_stored()),
        ("demo.pptx", demo_pptx().zip_stored()),
        ("demo.odt", demo_odt().zip_stored()),
    ]
}
