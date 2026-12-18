//! Office Open XML inspector (DOCX, XLSX, PPTX and their template and
//! macro-enabled variants).
//!
//! Parts are selected by content type from `[Content_Types].xml`, the way the
//! Open Packaging Conventions define them, not by conventional file names, so
//! renamed parts are still found. Binary parts (embedded objects, VBA projects,
//! ActiveX data, printer settings, images) are listed from the central directory
//! and never decompressed.

use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Seek};
use std::ops::ControlFlow;

use crate::archive::{Archive, PartError};
use crate::inspect::{Collector, Outcome, Tally, item};
use crate::report::{CheckId, Format, Item};
use crate::rules;
use crate::text::looks_like_file_path;
use crate::xml::{self, Element, XmlEvent};

const NS_CT: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
const NS_RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const NS_W: [&str; 2] = [
    "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
    "http://purl.oclc.org/ooxml/wordprocessingml/main",
];
const NS_S: [&str; 2] = [
    "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
    "http://purl.oclc.org/ooxml/spreadsheetml/main",
];
const NS_P: [&str; 2] = [
    "http://schemas.openxmlformats.org/presentationml/2006/main",
    "http://purl.oclc.org/ooxml/presentationml/main",
];
const NS_A: [&str; 2] = [
    "http://schemas.openxmlformats.org/drawingml/2006/main",
    "http://purl.oclc.org/ooxml/drawingml/main",
];

const CT_CORE: &str = "application/vnd.openxmlformats-package.core-properties+xml";
const CT_APP: &str = "application/vnd.openxmlformats-officedocument.extended-properties+xml";
const CT_CUSTOM: &str = "application/vnd.openxmlformats-officedocument.custom-properties+xml";
const CT_VBA: &str = "application/vnd.ms-office.vbaproject";
const CT_VBA_DATA: &str = "application/vnd.ms-word.vbadata+xml";
const CT_OLE: &str = "application/vnd.openxmlformats-officedocument.oleobject";
const CT_PACKAGE: &str = "application/vnd.openxmlformats-officedocument.package";

/// Main document content types: (content type, format, label, macro-enabled).
const MAIN_TYPES: &[(&str, Format, &str, bool)] = &[
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml",
        Format::Docx,
        "Word document",
        false,
    ),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.template.main+xml",
        Format::Docx,
        "Word template",
        false,
    ),
    (
        "application/vnd.ms-word.document.macroenabled.main+xml",
        Format::Docx,
        "Word macro-enabled document",
        true,
    ),
    (
        "application/vnd.ms-word.template.macroenabledtemplate.main+xml",
        Format::Docx,
        "Word macro-enabled template",
        true,
    ),
    (
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml",
        Format::Xlsx,
        "Excel workbook",
        false,
    ),
    (
        "application/vnd.openxmlformats-officedocument.spreadsheetml.template.main+xml",
        Format::Xlsx,
        "Excel template",
        false,
    ),
    (
        "application/vnd.ms-excel.sheet.macroenabled.main+xml",
        Format::Xlsx,
        "Excel macro-enabled workbook",
        true,
    ),
    (
        "application/vnd.ms-excel.template.macroenabled.main+xml",
        Format::Xlsx,
        "Excel macro-enabled template",
        true,
    ),
    (
        "application/vnd.ms-excel.addin.macroenabled.main+xml",
        Format::Xlsx,
        "Excel add-in",
        true,
    ),
    (
        "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml",
        Format::Pptx,
        "PowerPoint presentation",
        false,
    ),
    (
        "application/vnd.openxmlformats-officedocument.presentationml.slideshow.main+xml",
        Format::Pptx,
        "PowerPoint slide show",
        false,
    ),
    (
        "application/vnd.openxmlformats-officedocument.presentationml.template.main+xml",
        Format::Pptx,
        "PowerPoint template",
        false,
    ),
    (
        "application/vnd.ms-powerpoint.presentation.macroenabled.main+xml",
        Format::Pptx,
        "PowerPoint macro-enabled presentation",
        true,
    ),
    (
        "application/vnd.ms-powerpoint.slideshow.macroenabled.main+xml",
        Format::Pptx,
        "PowerPoint macro-enabled slide show",
        true,
    ),
    (
        "application/vnd.ms-powerpoint.template.macroenabled.main+xml",
        Format::Pptx,
        "PowerPoint macro-enabled template",
        true,
    ),
];

/// Known but unsupported OOXML-family main types.
const UNSUPPORTED_MAIN: &[(&str, &str)] = &[
    (
        "application/vnd.ms-excel.sheet.binary.macroenabled.main",
        "Excel binary workbook (.xlsb)",
    ),
    ("application/vnd.ms-visio.drawing.main+xml", "Visio drawing"),
    (
        "application/vnd.ms-visio.drawing.macroenabled.main+xml",
        "Visio macro-enabled drawing",
    ),
];

/// A part with its resolved content type (lower case).
struct Part {
    name: String,
    content_type: String,
    size: u64,
}

pub(crate) fn inspect<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector) -> Outcome {
    let failed = |reason: String| Outcome::Failed {
        label: "Office Open XML package".into(),
        reason,
    };
    let types = match ar.read("[Content_Types].xml") {
        Ok(bytes) => match ContentTypes::parse(&bytes, c) {
            Ok(t) => t,
            Err(e) => return failed(format!("[Content_Types].xml could not be read: {e}.")),
        },
        Err(e) => return failed(format!("[Content_Types].xml could not be read: {e}.")),
    };
    let parts: Vec<Part> = ar
        .entries()
        .iter()
        .filter(|e| !e.is_dir && e.name_problem.is_none())
        .map(|e| Part {
            content_type: types.of(&e.name),
            name: e.name.clone(),
            size: e.size,
        })
        .collect();

    let root_rels = read_rels(ar, c, "_rels/.rels");
    let main_name = root_rels
        .iter()
        .find(|r| r.kind.ends_with("/officedocument") && !r.external)
        .map(|r| resolve_target("", &r.target))
        .or_else(|| {
            parts
                .iter()
                .find(|p| MAIN_TYPES.iter().any(|m| m.0 == p.content_type))
                .map(|p| p.name.clone())
        });
    let Some(main_name) = main_name else {
        return Outcome::Unsupported {
            label: "Office Open XML package".into(),
            reason: "The package has no main document part; nothing was inspected.".into(),
        };
    };
    let main_type = types.of(&main_name);
    let Some(&(_, format, label, macro_enabled)) = MAIN_TYPES.iter().find(|m| m.0 == main_type)
    else {
        let label = UNSUPPORTED_MAIN
            .iter()
            .find(|u| u.0 == main_type)
            .map_or("Office Open XML package", |u| u.1);
        return Outcome::Unsupported {
            label: label.into(),
            reason: format!(
                "This Office Open XML package type ({}) is not supported; only Word, Excel and PowerPoint documents are. Nothing was inspected.",
                c.clean(&main_type)
            ),
        };
    };
    if !ar.contains(&main_name) {
        return failed("The main document part is missing.".into());
    }

    core_properties(ar, c, &parts);
    extended_properties(ar, c, &parts);
    custom_properties(ar, c, &parts);
    let people = people_parts(ar, c, &parts);
    comments(ar, c, &parts, &people);
    relationships(ar, c, &parts);
    embedded_and_macros(c, &parts, &main_type, macro_enabled);
    package_extras(c, &parts, &root_rels);
    match format {
        Format::Docx => word(ar, c, &parts, &main_name),
        Format::Xlsx => excel(ar, c, &parts, &main_name),
        Format::Pptx => powerpoint(ar, c, &parts),
        _ => {}
    }
    Outcome::Inspected {
        format,
        label: label.into(),
    }
}

struct ContentTypes {
    defaults: HashMap<String, String>,
    overrides: HashMap<String, String>,
}

impl ContentTypes {
    fn parse(bytes: &[u8], c: &Collector) -> Result<Self, xml::XmlError> {
        let mut defaults = HashMap::new();
        let mut overrides = HashMap::new();
        xml::walk(bytes, &c.limits, |_, ev| {
            if let XmlEvent::Start(e) = ev {
                let ct = e
                    .attr("", "ContentType")
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase();
                if e.is(NS_CT, "Default") {
                    if let Some(ext) = e.attr("", "Extension") {
                        defaults.insert(ext.to_ascii_lowercase(), ct);
                    }
                } else if e.is(NS_CT, "Override")
                    && let Some(name) = e.attr("", "PartName")
                {
                    let name = name.trim_start_matches('/').to_ascii_lowercase();
                    overrides.insert(name, ct);
                }
            }
            ControlFlow::Continue(())
        })?;
        Ok(ContentTypes {
            defaults,
            overrides,
        })
    }

    fn of(&self, part: &str) -> String {
        let lower = part.trim_start_matches('/').to_ascii_lowercase();
        if let Some(ct) = self.overrides.get(&lower) {
            return ct.clone();
        }
        let ext = lower.rsplit_once('.').map_or("", |(_, e)| e);
        if lower.rsplit('/').next().is_some_and(|f| !f.contains('.')) {
            return String::new();
        }
        self.defaults.get(ext).cloned().unwrap_or_default()
    }
}

/// Resolves a relationship target against the folder of its source part.
fn resolve_target(source_part: &str, target: &str) -> String {
    let target = target.split('#').next().unwrap_or("");
    let mut segments: Vec<&str> = if target.starts_with('/') {
        Vec::new()
    } else {
        let dir = source_part.rsplit_once('/').map_or("", |(d, _)| d);
        dir.split('/').filter(|s| !s.is_empty()).collect()
    };
    for seg in target.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            s => segments.push(s),
        }
    }
    segments.join("/")
}

/// The part a `.rels` part belongs to (`word/_rels/document.xml.rels` -> `word/document.xml`).
fn rels_source(rels_part: &str) -> String {
    let (dir, file) = rels_part.rsplit_once('/').unwrap_or(("", rels_part));
    let dir = dir.strip_suffix("_rels").unwrap_or(dir);
    let file = file.strip_suffix(".rels").unwrap_or(file);
    format!("{dir}{file}")
}

struct Relationship {
    /// Relationship type URI, lower case.
    kind: String,
    target: String,
    external: bool,
}

fn read_rels<R: Read + Seek>(
    ar: &mut Archive<R>,
    c: &mut Collector,
    part: &str,
) -> Vec<Relationship> {
    let mut out = Vec::new();
    if !ar.contains(part) {
        return out;
    }
    let bytes = match ar.read(part) {
        Ok(b) => b,
        Err(e) => {
            c.part_failed(CheckId::ExternalReferences, part, &e);
            return out;
        }
    };
    let result = xml::walk(&bytes, &c.limits, |_, ev| {
        if let XmlEvent::Start(e) = ev
            && e.is(NS_RELS, "Relationship")
        {
            out.push(Relationship {
                kind: e.attr("", "Type").unwrap_or("").to_ascii_lowercase(),
                target: e.attr("", "Target").unwrap_or("").to_owned(),
                external: e
                    .attr("", "TargetMode")
                    .is_some_and(|m| m.eq_ignore_ascii_case("external")),
            });
        }
        ControlFlow::Continue(())
    });
    if let Err(e) = result {
        c.part_failed(CheckId::ExternalReferences, part, &PartError::Xml(e));
    }
    out
}

/// Reads a part and walks it; failures are recorded against every listed check.
fn walk_part<R, F>(
    ar: &mut Archive<R>,
    c: &mut Collector,
    checks: &[CheckId],
    part: &str,
    visit: F,
) -> bool
where
    R: Read + Seek,
    F: FnMut(&[Element], XmlEvent<'_>) -> ControlFlow<()>,
{
    let result = ar
        .read(part)
        .and_then(|bytes| xml::walk(&bytes, &c.limits, visit).map_err(PartError::Xml));
    match result {
        Ok(()) => true,
        Err(e) => {
            for &check in checks {
                c.part_failed(check, part, &e);
            }
            false
        }
    }
}

fn parts_of<'p>(
    parts: &'p [Part],
    c: &mut Collector,
    check: CheckId,
    matches: impl Fn(&Part) -> bool,
) -> Vec<&'p Part> {
    let found: Vec<&Part> = parts.iter().filter(|p| matches(p)).collect();
    let max = c.limits.max_parts_per_kind;
    if found.len() > max {
        c.note(
            check,
            format!(
                "Only the first {max} of {} parts of one kind were read.",
                found.len()
            ),
        );
    }
    found.into_iter().take(max).collect()
}

fn core_properties<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector, parts: &[Part]) {
    for part in parts_of(parts, c, CheckId::Properties, |p| p.content_type == CT_CORE) {
        let children = match ar
            .read(&part.name)
            .and_then(|b| xml::children_of(&b, &c.limits, 1).map_err(PartError::Xml))
        {
            Ok(ch) => ch,
            Err(e) => {
                c.part_failed(CheckId::People, &part.name, &e);
                c.part_failed(CheckId::Properties, &part.name, &e);
                continue;
            }
        };
        let mut dates = Vec::new();
        let mut descriptive = Vec::new();
        for child in &children {
            let text = child.text.as_str();
            match child.element.name.local.as_str() {
                "creator" => c.value(&rules::OOXML_CREATOR, text, &part.name),
                "lastModifiedBy" => c.value(&rules::OOXML_LAST_MODIFIED_BY, text, &part.name),
                "created" => dates.push(item("Created", text)),
                "modified" => dates.push(item("Modified", text)),
                "lastPrinted" => dates.push(item("Last printed", text)),
                "revision" => c.value(&rules::OOXML_REVISION, text, &part.name),
                "title" => descriptive.push(item("Title", text)),
                "subject" => descriptive.push(item("Subject", text)),
                "keywords" => descriptive.push(item("Keywords", text)),
                "description" => descriptive.push(item("Description", text)),
                "category" => descriptive.push(item("Category", text)),
                "contentStatus" => descriptive.push(item("Status", text)),
                "identifier" => descriptive.push(item("Identifier", text)),
                "language" => descriptive.push(item("Language", text)),
                "version" => descriptive.push(item("Version", text)),
                _ => {}
            }
        }
        c.listed(&rules::OOXML_DATES, trimmed(dates), vec![part.name.clone()]);
        c.listed(
            &rules::OOXML_DESCRIPTIVE,
            trimmed(descriptive),
            vec![part.name.clone()],
        );
    }
}

fn trimmed(items: Vec<Item>) -> Vec<Item> {
    items
        .into_iter()
        .map(|i| item(i.label, i.value.trim()))
        .collect()
}

fn extended_properties<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector, parts: &[Part]) {
    for part in parts_of(parts, c, CheckId::Properties, |p| p.content_type == CT_APP) {
        let children = match ar
            .read(&part.name)
            .and_then(|b| xml::children_of(&b, &c.limits, 1).map_err(PartError::Xml))
        {
            Ok(ch) => ch,
            Err(e) => {
                c.part_failed(CheckId::People, &part.name, &e);
                c.part_failed(CheckId::Properties, &part.name, &e);
                continue;
            }
        };
        let get = |name: &str| {
            children
                .iter()
                .find(|ch| ch.element.name.local == name)
                .map(|ch| ch.text.trim().to_owned())
                .filter(|t| !t.is_empty())
        };
        if let Some(v) = get("Company") {
            c.value(&rules::OOXML_COMPANY, &v, &part.name);
        }
        if let Some(v) = get("Manager") {
            c.value(&rules::OOXML_MANAGER, &v, &part.name);
        }
        if let Some(app) = get("Application") {
            let value = match get("AppVersion") {
                Some(v) => format!("{app} {v}"),
                None => app,
            };
            c.value(&rules::OOXML_APPLICATION, &value, &part.name);
        }
        if let Some(v) = get("Template") {
            c.value(&rules::OOXML_TEMPLATE, &v, &part.name);
        }
        if let Some(v) = get("TotalTime").filter(|v| v != "0") {
            c.value(
                &rules::OOXML_TOTAL_TIME,
                &format!("{v} minutes"),
                &part.name,
            );
        }
        if let Some(v) = get("HyperlinkBase") {
            c.value(&rules::OOXML_HYPERLINK_BASE, &v, &part.name);
        }
    }
}

fn custom_properties<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector, parts: &[Part]) {
    for part in parts_of(parts, c, CheckId::Properties, |p| {
        p.content_type == CT_CUSTOM
    }) {
        match ar
            .read(&part.name)
            .and_then(|b| xml::children_of(&b, &c.limits, 1).map_err(PartError::Xml))
        {
            Ok(children) => {
                let items: Vec<Item> = children
                    .iter()
                    .filter(|ch| ch.element.name.local == "property")
                    .map(|ch| {
                        item(
                            ch.element.attr("", "name").unwrap_or("(no name)"),
                            ch.text.trim(),
                        )
                    })
                    .collect();
                let count = items.len() as u64;
                c.counted(&rules::OOXML_CUSTOM, count, items, vec![part.name.clone()]);
            }
            Err(e) => c.part_failed(CheckId::Properties, &part.name, &e),
        }
    }
}

/// Person ids (comment author ids, person GUIDs) to display names, for resolving comment authors.
#[derive(Default)]
struct People {
    by_id: HashMap<String, String>,
}

fn people_parts<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector, parts: &[Part]) -> People {
    const TYPES: [&str; 5] = [
        "application/vnd.openxmlformats-officedocument.wordprocessingml.people+xml",
        "application/vnd.ms-excel.person+xml",
        "application/vnd.openxmlformats-officedocument.presentationml.commentauthors+xml",
        "application/vnd.ms-powerpoint.authors+xml",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.usernames+xml",
    ];
    let mut people = People::default();
    let mut entries: BTreeMap<String, String> = BTreeMap::new();
    let mut locations = Vec::new();
    for part in parts_of(parts, c, CheckId::People, |p| {
        TYPES.contains(&p.content_type.as_str())
    }) {
        locations.push(part.name.clone());
        let mut current: Option<String> = None;
        walk_part(ar, c, &[CheckId::People], &part.name, |_, ev| {
            match ev {
                XmlEvent::Start(e) => {
                    let local = e.name.local.as_str();
                    // w15:person (w15:author), x:person (displayName), p:cmAuthor (name),
                    // p188:author (name), x:userInfo (name)
                    if matches!(local, "person" | "cmAuthor" | "author" | "userInfo") {
                        let name = e
                            .attrs
                            .iter()
                            .find(|a| matches!(a.local.as_str(), "author" | "displayName" | "name"))
                            .map(|a| a.value.trim().to_owned())
                            .unwrap_or_default();
                        let mut ids = Vec::new();
                        for a in &e.attrs {
                            if a.local == "userId" && !a.value.trim().is_empty() {
                                ids.push(format!("user id {}", a.value.trim()));
                            }
                            if a.local == "providerId" && !a.value.trim().is_empty() {
                                ids.push(format!("provider {}", a.value.trim()));
                            }
                        }
                        if let Some(id) = e.attr("", "id").or_else(|| e.attr("", "guid")) {
                            people.by_id.insert(id.to_owned(), name.clone());
                        }
                        entries.entry(name.clone()).or_default();
                        if !ids.is_empty() {
                            entries.insert(name.clone(), ids.join(", "));
                        }
                        current = Some(name);
                    } else if local == "presenceInfo" {
                        // w15:presenceInfo w15:providerId w15:userId (child of w15:person)
                        if let Some(name) = &current {
                            let mut ids = Vec::new();
                            if let Some(u) = e.attrs.iter().find(|a| a.local == "userId") {
                                ids.push(format!("user id {}", u.value.trim()));
                            }
                            if let Some(p) = e.attrs.iter().find(|a| a.local == "providerId") {
                                ids.push(format!("provider {}", p.value.trim()));
                            }
                            if !ids.is_empty() {
                                entries.insert(name.clone(), ids.join(", "));
                            }
                        }
                    }
                }
                XmlEvent::End(e) => {
                    if matches!(
                        e.name.local.as_str(),
                        "person" | "cmAuthor" | "author" | "userInfo"
                    ) {
                        current = None;
                    }
                }
                XmlEvent::Text(_) => {}
            }
            ControlFlow::Continue(())
        });
    }
    let items: Vec<Item> = entries
        .into_iter()
        .map(|(name, ids)| {
            let label = if name.is_empty() {
                "(no name)".to_owned()
            } else {
                name
            };
            item(
                label,
                if ids.is_empty() {
                    "name only".to_owned()
                } else {
                    ids
                },
            )
        })
        .collect();
    c.counted(&rules::OOXML_PEOPLE, items.len() as u64, items, locations);
    people
}

fn comments<R: Read + Seek>(
    ar: &mut Archive<R>,
    c: &mut Collector,
    parts: &[Part],
    people: &People,
) {
    const TYPES: [&str; 5] = [
        "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml",
        "application/vnd.ms-excel.threadedcomments+xml",
        "application/vnd.openxmlformats-officedocument.presentationml.comments+xml",
        "application/vnd.ms-powerpoint.comments+xml",
    ];
    let mut tally = Tally::default();
    let mut locations = Vec::new();
    for part in parts_of(parts, c, CheckId::Comments, |p| {
        TYPES.contains(&p.content_type.as_str())
    }) {
        let ct = part.content_type.as_str();
        let mut found = false;
        // Legacy spreadsheet comments refer to an <authors> list in the same part.
        let mut sheet_authors: Vec<String> = Vec::new();
        let mut in_author = false;
        let mut author_text = String::new();
        let mut pending: Vec<Option<usize>> = Vec::new();
        walk_part(ar, c, &[CheckId::Comments], &part.name, |_, ev| {
            match ev {
                XmlEvent::Start(e) => {
                    let local = e.name.local.as_str();
                    if ct == TYPES[0] && local == "comment" && NS_W.contains(&e.name.ns.as_str()) {
                        tally.add(
                            e.attrs
                                .iter()
                                .find(|a| a.local == "author")
                                .map_or("", |a| a.value.as_str()),
                        );
                        found = true;
                    } else if ct == TYPES[1] {
                        if local == "author" {
                            in_author = true;
                            author_text.clear();
                        } else if local == "comment" {
                            pending.push(e.attr("", "authorId").and_then(|v| v.parse().ok()));
                            found = true;
                        }
                    } else if ct == TYPES[2] && local == "threadedComment" {
                        let id = e.attr("", "personId").unwrap_or("");
                        tally.add(people.by_id.get(id).map_or(id, String::as_str));
                        found = true;
                    } else if (ct == TYPES[3] || ct == TYPES[4]) && local == "cm" {
                        let id = e.attr("", "authorId").unwrap_or("");
                        tally.add(people.by_id.get(id).map_or(id, String::as_str));
                        found = true;
                    }
                }
                XmlEvent::Text(t) if in_author => author_text.push_str(t),
                XmlEvent::End(e) if in_author && e.name.local == "author" => {
                    sheet_authors.push(author_text.trim().to_owned());
                    in_author = false;
                }
                _ => {}
            }
            ControlFlow::Continue(())
        });
        for author in pending {
            tally.add(
                author
                    .and_then(|i| sheet_authors.get(i))
                    .map_or("", String::as_str),
            );
        }
        if found {
            locations.push(part.name.clone());
        }
    }
    let items = tally.items("comment", "comments");
    c.counted(&rules::OOXML_COMMENTS, tally.total(), items, locations);
}

fn relationships<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector, parts: &[Part]) {
    let rels_parts: Vec<String> = parts_of(parts, c, CheckId::ExternalReferences, |p| {
        p.name.to_ascii_lowercase().ends_with(".rels")
    })
    .into_iter()
    .map(|p| p.name.clone())
    .collect();
    let mut hyperlinks = Vec::new();
    let mut hyperlink_count = 0u64;
    let mut hyperlink_locations = Vec::new();
    let mut external = Vec::new();
    let mut external_locations = Vec::new();
    let mut paths = Vec::new();
    let mut path_locations = Vec::new();
    for rels in rels_parts {
        for r in read_rels(ar, c, &rels).into_iter().filter(|r| r.external) {
            let short = r.kind.rsplit('/').next().unwrap_or("").to_owned();
            let source = rels_source(&rels);
            if short == "hyperlink" {
                hyperlink_count += 1;
                if !hyperlinks.iter().any(|i: &Item| i.label == r.target) {
                    hyperlinks.push(item(r.target.clone(), source.clone()));
                }
                hyperlink_locations.push(rels.clone());
            } else {
                external.push(item(relationship_label(&short), r.target.clone()));
                external_locations.push(rels.clone());
            }
            if looks_like_file_path(&r.target) {
                paths.push(item(relationship_label(&short), r.target.clone()));
                path_locations.push(rels.clone());
            }
        }
    }
    c.counted(
        &rules::OOXML_HYPERLINKS,
        hyperlink_count,
        hyperlinks,
        hyperlink_locations,
    );
    c.counted(
        &rules::OOXML_EXTERNAL,
        external.len() as u64,
        external,
        external_locations,
    );
    c.counted(
        &rules::OOXML_FILE_PATHS,
        paths.len() as u64,
        paths,
        path_locations,
    );
}

fn relationship_label(short_type: &str) -> String {
    match short_type {
        "hyperlink" => "Hyperlink",
        "attachedtemplate" => "Attached template",
        "image" => "Linked image",
        "oleobject" => "Linked object",
        "externallinkpath" | "externallink" => "Linked workbook",
        "frame" => "Linked frame",
        "subdocument" => "Subdocument",
        "audio" | "video" | "media" => "Linked media",
        _ => return format!("External relationship ({short_type})"),
    }
    .to_owned()
}

fn file_name(part: &str) -> &str {
    part.rsplit('/').next().unwrap_or(part)
}

fn size_text(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} bytes")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    }
}

fn embedded_and_macros(c: &mut Collector, parts: &[Part], main_type: &str, macro_enabled: bool) {
    let in_folder = |p: &Part, folder: &str| {
        p.name
            .to_ascii_lowercase()
            .split('/')
            .rev()
            .skip(1)
            .any(|seg| seg == folder)
    };
    let embedded: Vec<&Part> = parts
        .iter()
        .filter(|p| {
            !p.name.to_ascii_lowercase().ends_with(".rels")
                && (in_folder(p, "embeddings")
                    || p.content_type == CT_OLE
                    || p.content_type == CT_PACKAGE)
        })
        .collect();
    let items = embedded
        .iter()
        .map(|p| item(file_name(&p.name), size_text(p.size)))
        .collect();
    let locations = embedded.iter().map(|p| p.name.clone()).collect();
    c.counted(
        &rules::OOXML_EMBEDDED,
        embedded.len() as u64,
        items,
        locations,
    );

    let vba: Vec<&Part> = parts
        .iter()
        .filter(|p| {
            p.content_type == CT_VBA
                || p.content_type == CT_VBA_DATA
                || p.name.to_ascii_lowercase().ends_with("vbaproject.bin")
        })
        .collect();
    let items = vba
        .iter()
        .map(|p| item(file_name(&p.name), size_text(p.size)))
        .collect();
    let locations = vba.iter().map(|p| p.name.clone()).collect();
    c.counted(&rules::OOXML_VBA, vba.len() as u64, items, locations);
    if macro_enabled {
        c.value(&rules::OOXML_MACRO_TYPE, main_type, "[Content_Types].xml");
    }

    let xlm: Vec<&Part> = parts
        .iter()
        .filter(|p| {
            p.content_type == "application/vnd.ms-excel.macrosheet+xml"
                || p.content_type == "application/vnd.ms-excel.intlmacrosheet+xml"
        })
        .collect();
    let locations = xlm.iter().map(|p| p.name.clone()).collect();
    c.counted(&rules::OOXML_XLM, xlm.len() as u64, vec![], locations);

    let activex: Vec<&Part> = parts
        .iter()
        .filter(|p| {
            !p.name.to_ascii_lowercase().ends_with(".rels")
                && (in_folder(p, "activex")
                    || p.content_type
                        .starts_with("application/vnd.ms-office.activex"))
        })
        .collect();
    let locations = activex.iter().map(|p| p.name.clone()).collect();
    let controls = activex
        .iter()
        .filter(|p| p.name.to_ascii_lowercase().ends_with(".xml"))
        .count()
        .max(usize::from(!activex.is_empty()));
    c.counted(&rules::OOXML_ACTIVEX, controls as u64, vec![], locations);
}

fn package_extras(c: &mut Collector, parts: &[Part], root_rels: &[Relationship]) {
    // Thumbnail: by relationship type, or by the conventional location.
    let mut thumbs: Vec<String> = root_rels
        .iter()
        .filter(|r| r.kind.ends_with("/thumbnail") && !r.external)
        .map(|r| resolve_target("", &r.target))
        .filter(|t| parts.iter().any(|p| p.name.eq_ignore_ascii_case(t)))
        .collect();
    for p in parts {
        if p.name
            .to_ascii_lowercase()
            .starts_with("docprops/thumbnail.")
            && !thumbs.iter().any(|t| t.eq_ignore_ascii_case(&p.name))
        {
            thumbs.push(p.name.clone());
        }
    }
    let items = thumbs
        .iter()
        .filter_map(|t| parts.iter().find(|p| p.name.eq_ignore_ascii_case(t)))
        .map(|p| item(file_name(&p.name), size_text(p.size)))
        .collect();
    c.counted(
        &rules::OOXML_THUMBNAIL,
        thumbs.len() as u64,
        items,
        thumbs.clone(),
    );

    let custom_xml: Vec<&Part> = parts
        .iter()
        .filter(|p| {
            let lower = p.name.to_ascii_lowercase();
            lower.starts_with("customxml/item")
                && !lower.starts_with("customxml/itemprops")
                && lower.ends_with(".xml")
        })
        .collect();
    let locations = custom_xml.iter().map(|p| p.name.clone()).collect();
    c.counted(
        &rules::OOXML_CUSTOM_XML,
        custom_xml.len() as u64,
        vec![],
        locations,
    );

    let printer: Vec<&Part> = parts
        .iter()
        .filter(|p| p.content_type.ends_with(".printersettings"))
        .collect();
    let locations = printer.iter().map(|p| p.name.clone()).collect();
    c.counted(
        &rules::OOXML_PRINTER,
        printer.len() as u64,
        vec![],
        locations,
    );

    let signatures: Vec<&Part> = parts
        .iter()
        .filter(|p| {
            let lower = p.name.to_ascii_lowercase();
            lower.starts_with("_xmlsignatures/")
                && !lower.ends_with(".rels")
                && !lower.ends_with("origin.sigs")
        })
        .collect();
    let locations = signatures.iter().map(|p| p.name.clone()).collect();
    c.counted(
        &rules::OOXML_SIGNATURES,
        signatures.len() as u64,
        vec![],
        locations,
    );
}

fn word<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector, parts: &[Part], main: &str) {
    const STORIES: [&str; 4] = [
        "application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.endnotes+xml",
    ];
    let mut stories: Vec<String> = vec![main.to_owned()];
    stories.extend(
        parts_of(parts, c, CheckId::TrackedChanges, |p| {
            STORIES.contains(&p.content_type.as_str())
        })
        .into_iter()
        .map(|p| p.name.clone()),
    );
    let mut kinds: BTreeMap<&'static str, u64> = BTreeMap::new();
    let mut authors = Tally::default();
    let mut change_locations = Vec::new();
    let mut hidden_runs = 0u64;
    let mut hidden_locations = Vec::new();
    for story in &stories {
        let before = authors.total();
        let hidden_before = hidden_runs;
        walk_part(
            ar,
            c,
            &[CheckId::TrackedChanges, CheckId::HiddenContent],
            story,
            |stack, ev| {
                if let XmlEvent::Start(e) = ev {
                    if !NS_W.contains(&e.name.ns.as_str()) {
                        return ControlFlow::Continue(());
                    }
                    let kind = match e.name.local.as_str() {
                        "ins" => Some("Insertions"),
                        "del" => Some("Deletions"),
                        "moveFrom" | "moveTo" => {
                            Some("Moves (each move counts twice: from and to)")
                        }
                        "rPrChange" | "pPrChange" | "sectPrChange" | "tblPrChange"
                        | "trPrChange" | "tcPrChange" | "tblGridChange" | "numberingChange" => {
                            Some("Formatting changes")
                        }
                        "cellIns" | "cellDel" | "cellMerge" => Some("Table cell changes"),
                        _ => None,
                    };
                    if let Some(kind) = kind {
                        *kinds.entry(kind).or_default() += 1;
                        authors.add(
                            e.attrs
                                .iter()
                                .find(|a| a.local == "author")
                                .map_or("", |a| a.value.as_str()),
                        );
                    } else if e.name.local == "vanish" && is_on(e) {
                        // <w:r><w:rPr><w:vanish/></w:rPr>...</w:r>: a hidden run.
                        let n = stack.len();
                        if n >= 3
                            && stack[n - 2].name.local == "rPr"
                            && stack[n - 3].name.local == "r"
                        {
                            hidden_runs += 1;
                        }
                    }
                }
                ControlFlow::Continue(())
            },
        );
        if authors.total() > before {
            change_locations.push(story.clone());
        }
        if hidden_runs > hidden_before {
            hidden_locations.push(story.clone());
        }
    }
    let total = authors.total();
    let mut items: Vec<Item> = kinds.iter().map(|(k, n)| item(*k, n.to_string())).collect();
    items.extend(
        authors
            .items("change", "changes")
            .into_iter()
            .map(|i| item(format!("Author: {}", i.label), i.value)),
    );
    c.counted(
        &rules::OOXML_TRACKED_CHANGES,
        total,
        items,
        change_locations,
    );
    c.counted(
        &rules::OOXML_HIDDEN_TEXT,
        hidden_runs,
        vec![],
        hidden_locations,
    );

    // Settings: change tracking switch and revision save ids.
    let settings_type =
        "application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml";
    for part in parts_of(parts, c, CheckId::TrackedChanges, |p| {
        p.content_type == settings_type
    }) {
        let mut tracking = false;
        let mut rsids = 0u64;
        walk_part(
            ar,
            c,
            &[CheckId::TrackedChanges, CheckId::Properties],
            &part.name,
            |_, ev| {
                if let XmlEvent::Start(e) = ev
                    && NS_W.contains(&e.name.ns.as_str())
                {
                    match e.name.local.as_str() {
                        "trackRevisions" if is_on(e) => tracking = true,
                        "rsid" | "rsidRoot" => rsids += 1,
                        _ => {}
                    }
                }
                ControlFlow::Continue(())
            },
        );
        if tracking {
            c.value(&rules::OOXML_TRACKING_ON, "on", &part.name);
        }
        c.counted(&rules::OOXML_RSIDS, rsids, vec![], vec![part.name.clone()]);
    }
}

/// WordprocessingML on/off property: present and not `w:val="false|0|off"`.
fn is_on(e: &Element) -> bool {
    match e.attrs.iter().find(|a| a.local == "val") {
        None => true,
        Some(a) => !matches!(a.value.trim(), "false" | "0" | "off"),
    }
}

fn excel<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector, parts: &[Part], main: &str) {
    let mut hidden = Vec::new();
    walk_part(ar, c, &[CheckId::HiddenContent], main, |_, ev| {
        if let XmlEvent::Start(e) = ev
            && e.name.local == "sheet"
            && NS_S.contains(&e.name.ns.as_str())
        {
            let state = e.attr("", "state").unwrap_or("visible");
            if state == "hidden" || state == "veryHidden" {
                let label = if state == "veryHidden" {
                    "very hidden"
                } else {
                    "hidden"
                };
                hidden.push(item(e.attr("", "name").unwrap_or("(no name)"), label));
            }
        }
        ControlFlow::Continue(())
    });
    c.counted(
        &rules::OOXML_HIDDEN_SHEETS,
        hidden.len() as u64,
        hidden,
        vec![main.to_owned()],
    );

    let headers_type =
        "application/vnd.openxmlformats-officedocument.spreadsheetml.revisionheaders+xml";
    let log_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.revisionlog+xml";
    let mut users = Tally::default();
    let mut locations = Vec::new();
    let mut logs = 0u64;
    for part in parts_of(parts, c, CheckId::TrackedChanges, |p| {
        p.content_type == headers_type || p.content_type == log_type
    }) {
        locations.push(part.name.clone());
        if part.content_type == log_type {
            logs += 1;
            continue;
        }
        walk_part(ar, c, &[CheckId::TrackedChanges], &part.name, |_, ev| {
            if let XmlEvent::Start(e) = ev
                && e.name.local == "header"
            {
                users.add(e.attr("", "userName").unwrap_or(""));
            }
            ControlFlow::Continue(())
        });
    }
    let count = users.total().max(logs);
    c.counted(
        &rules::OOXML_XLSX_REVISIONS,
        count,
        users.items("revision", "revisions"),
        locations,
    );
}

fn powerpoint<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector, parts: &[Part]) {
    let slide_type = "application/vnd.openxmlformats-officedocument.presentationml.slide+xml";
    let mut hidden = Vec::new();
    for part in parts_of(parts, c, CheckId::HiddenContent, |p| {
        p.content_type == slide_type
    }) {
        let mut is_hidden = false;
        walk_part(ar, c, &[CheckId::HiddenContent], &part.name, |_, ev| {
            if let XmlEvent::Start(e) = ev {
                if e.name.local == "sld" && NS_P.contains(&e.name.ns.as_str()) {
                    is_hidden = matches!(e.attr("", "show"), Some("0" | "false"));
                }
                // Only the root element is needed.
                return ControlFlow::Break(());
            }
            ControlFlow::Continue(())
        });
        if is_hidden {
            hidden.push(part.name.clone());
        }
    }
    let items = hidden
        .iter()
        .map(|p| item(file_name(p), "hidden"))
        .collect();
    c.counted(
        &rules::OOXML_HIDDEN_SLIDES,
        hidden.len() as u64,
        items,
        hidden.clone(),
    );

    let notes_type = "application/vnd.openxmlformats-officedocument.presentationml.notesslide+xml";
    let mut with_text = Vec::new();
    for part in parts_of(parts, c, CheckId::HiddenContent, |p| {
        p.content_type == notes_type
    }) {
        let mut has_text = false;
        walk_part(ar, c, &[CheckId::HiddenContent], &part.name, |stack, ev| {
            if let XmlEvent::Text(t) = ev {
                // Text in <a:t>, but not inside a field such as the slide number.
                let in_t = stack
                    .last()
                    .is_some_and(|e| e.name.local == "t" && NS_A.contains(&e.name.ns.as_str()));
                let in_field = stack.iter().any(|e| e.name.local == "fld");
                if in_t && !in_field && !t.trim().is_empty() {
                    has_text = true;
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        });
        if has_text {
            with_text.push(part.name.clone());
        }
    }
    c.counted(
        &rules::OOXML_NOTES,
        with_text.len() as u64,
        vec![],
        with_text,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_resolve_relative_to_the_source_folder() {
        assert_eq!(resolve_target("", "word/document.xml"), "word/document.xml");
        assert_eq!(
            resolve_target("", "/word/document.xml"),
            "word/document.xml"
        );
        assert_eq!(
            resolve_target("word/document.xml", "media/a.png"),
            "word/media/a.png"
        );
        assert_eq!(
            resolve_target("ppt/slides/slide1.xml", "../media/a.png"),
            "ppt/media/a.png"
        );
        assert_eq!(resolve_target("a.xml", "../../x.xml"), "x.xml");
    }

    #[test]
    fn rels_part_maps_to_its_source() {
        assert_eq!(
            rels_source("word/_rels/document.xml.rels"),
            "word/document.xml"
        );
        assert_eq!(rels_source("_rels/.rels"), "");
    }
}
