//! OpenDocument text (ODT) inspector.
//!
//! Reads `mimetype`, `META-INF/manifest.xml`, `meta.xml`, `settings.xml`,
//! `content.xml` and `styles.xml`. Parts that the manifest marks as encrypted
//! (password-protected documents) are not read, and the checks that need them
//! are reported as not inspected. Embedded objects, macro libraries and
//! scripts are listed from the archive directory and never opened.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek};
use std::ops::ControlFlow;

use crate::archive::{Archive, PartError};
use crate::inspect::{Collector, Outcome, Tally, item};
use crate::report::{CheckId, Format, Item};
use crate::rules;
use crate::text::looks_like_file_path;
use crate::xml::{self, XmlEvent};

const NS_OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
const NS_META: &str = "urn:oasis:names:tc:opendocument:xmlns:meta:1.0";
const NS_DC: &str = "http://purl.org/dc/elements/1.1/";
const NS_TEXT: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
const NS_XLINK: &str = "http://www.w3.org/1999/xlink";
const NS_MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
const NS_CONFIG: &str = "urn:oasis:names:tc:opendocument:xmlns:config:1.0";
const NS_SCRIPT: &str = "urn:oasis:names:tc:opendocument:xmlns:script:1.0";

const TEXT_TYPES: &[(&str, &str)] = &[
    (
        "application/vnd.oasis.opendocument.text",
        "OpenDocument text",
    ),
    (
        "application/vnd.oasis.opendocument.text-template",
        "OpenDocument text template",
    ),
];

const UNSUPPORTED_TYPES: &[(&str, &str)] = &[
    (
        "application/vnd.oasis.opendocument.spreadsheet",
        "OpenDocument spreadsheet (.ods)",
    ),
    (
        "application/vnd.oasis.opendocument.presentation",
        "OpenDocument presentation (.odp)",
    ),
    (
        "application/vnd.oasis.opendocument.graphics",
        "OpenDocument drawing (.odg)",
    ),
    (
        "application/vnd.oasis.opendocument.text-master",
        "OpenDocument master document (.odm)",
    ),
    (
        "application/vnd.oasis.opendocument.formula",
        "OpenDocument formula (.odf)",
    ),
];

const ENCRYPTED_REASON: &str =
    "Not inspected: the part is encrypted (the document is password-protected).";

pub(crate) fn inspect<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector) -> Outcome {
    let mimetype = match ar.entry("mimetype") {
        Some(e) if e.size <= 256 => match ar.read("mimetype") {
            Ok(bytes) => String::from_utf8_lossy(&bytes).trim().to_owned(),
            Err(e) => {
                return Outcome::Failed {
                    label: "OpenDocument package".into(),
                    reason: format!("The mimetype entry could not be read: {e}."),
                };
            }
        },
        _ => {
            return Outcome::Failed {
                label: "OpenDocument package".into(),
                reason: "The mimetype entry is missing or too large.".into(),
            };
        }
    };
    let Some(&(_, label)) = TEXT_TYPES.iter().find(|t| t.0 == mimetype) else {
        let label = UNSUPPORTED_TYPES
            .iter()
            .find(|t| t.0 == mimetype)
            .map_or("OpenDocument package", |t| t.1);
        return Outcome::Unsupported {
            label: label.into(),
            reason: format!(
                "Only OpenDocument text documents (.odt) are supported in this version; this package is `{}`. Nothing was inspected.",
                c.clean(&mimetype)
            ),
        };
    };

    let encrypted = manifest(ar, c);
    let readable = |part: &str| !encrypted.contains(&part.to_ascii_lowercase());

    let mut body = Body::default();
    if readable("meta.xml") {
        meta(ar, c, &mut body);
    } else {
        c.skip(CheckId::People, ENCRYPTED_REASON);
        c.skip(CheckId::Properties, ENCRYPTED_REASON);
        c.skip(CheckId::ExternalReferences, ENCRYPTED_REASON);
    }
    if readable("settings.xml") {
        settings(ar, c);
    } else {
        c.note(
            CheckId::Properties,
            format!("settings.xml: {ENCRYPTED_REASON}"),
        );
        c.note(
            CheckId::TrackedChanges,
            format!("settings.xml: {ENCRYPTED_REASON}"),
        );
    }
    for part in ["content.xml", "styles.xml"] {
        if !ar.contains(part) {
            continue;
        }
        if readable(part) {
            body.walk(ar, c, part);
        } else {
            for check in [
                CheckId::Comments,
                CheckId::TrackedChanges,
                CheckId::ExternalReferences,
                CheckId::Macros,
                CheckId::HiddenContent,
            ] {
                c.skip(check, ENCRYPTED_REASON);
            }
        }
    }
    body.report(c);
    package_entries(ar, c);

    Outcome::Inspected {
        format: Format::Odt,
        label: label.into(),
    }
}

/// Reads the manifest and returns the (lower-case) paths of encrypted entries.
fn manifest<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector) -> BTreeSet<String> {
    let mut encrypted = BTreeSet::new();
    let part = "META-INF/manifest.xml";
    if !ar.contains(part) {
        return encrypted;
    }
    let mut current: Option<String> = None;
    let result = ar.read(part).and_then(|bytes| {
        xml::walk(&bytes, &c.limits, |_, ev| {
            match ev {
                XmlEvent::Start(e) if e.is(NS_MANIFEST, "file-entry") => {
                    current = e
                        .attr(NS_MANIFEST, "full-path")
                        .map(|p| p.to_ascii_lowercase());
                }
                XmlEvent::Start(e) if e.is(NS_MANIFEST, "encryption-data") => {
                    if let Some(p) = &current {
                        encrypted.insert(p.clone());
                    }
                }
                XmlEvent::End(e) if e.is(NS_MANIFEST, "file-entry") => current = None,
                _ => {}
            }
            ControlFlow::Continue(())
        })
        .map_err(PartError::Xml)
    });
    if let Err(e) = result {
        // Without the manifest, encryption cannot be ruled out; parts that are
        // encrypted will then fail to parse and be reported per part.
        c.part_failed(CheckId::Archive, part, &e);
    }
    encrypted
}

fn meta<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector, body: &mut Body) {
    let part = "meta.xml";
    if !ar.contains(part) {
        return;
    }
    // office:document-meta (depth 1) > office:meta (depth 2) > fields (depth 3)
    let children = match ar
        .read(part)
        .and_then(|b| xml::children_of(&b, &c.limits, 2).map_err(PartError::Xml))
    {
        Ok(ch) => ch,
        Err(e) => {
            for check in [
                CheckId::People,
                CheckId::Properties,
                CheckId::ExternalReferences,
            ] {
                c.part_failed(check, part, &e);
            }
            return;
        }
    };
    let mut dates = Vec::new();
    let mut editing = Vec::new();
    let mut descriptive = Vec::new();
    let mut user_defined = Vec::new();
    let mut keywords = Vec::new();
    for child in &children {
        let e = &child.element;
        let text = child.text.trim();
        match (e.name.ns.as_str(), e.name.local.as_str()) {
            (NS_META, "initial-creator") => c.value(&rules::ODF_INITIAL_CREATOR, text, part),
            (NS_DC, "creator") => c.value(&rules::ODF_CREATOR, text, part),
            (NS_META, "printed-by") => c.value(&rules::ODF_PRINTED_BY, text, part),
            (NS_META, "creation-date") => dates.push(item("Created", text)),
            (NS_DC, "date") => dates.push(item("Modified", text)),
            (NS_META, "print-date") => dates.push(item("Last printed", text)),
            (NS_META, "editing-cycles") => editing.push(item("Editing cycles", text)),
            (NS_META, "editing-duration") => editing.push(item("Editing duration", text)),
            (NS_META, "generator") => c.value(&rules::ODF_GENERATOR, text, part),
            (NS_DC, "title") => descriptive.push(item("Title", text)),
            (NS_DC, "subject") => descriptive.push(item("Subject", text)),
            (NS_DC, "description") => descriptive.push(item("Description", text)),
            (NS_DC, "language") => descriptive.push(item("Language", text)),
            (NS_META, "keyword") => keywords.push(text.to_owned()),
            (NS_META, "user-defined") => {
                user_defined.push(item(e.attr(NS_META, "name").unwrap_or("(no name)"), text))
            }
            (NS_META, "template") => {
                if let Some(href) = e.attr(NS_XLINK, "href") {
                    c.value(&rules::ODF_TEMPLATE, href, part);
                    if looks_like_file_path(href) || is_relative_outside(href) {
                        body.paths.push(item("Template", href));
                        body.path_parts.insert(part.to_owned());
                    }
                }
            }
            (NS_META, "auto-reload") => {
                if let Some(href) = e.attr(NS_XLINK, "href") {
                    body.external.push(item("Automatic reload", href));
                    body.external_parts.insert(part.to_owned());
                }
            }
            _ => {}
        }
    }
    if !keywords.is_empty() {
        descriptive.push(item("Keywords", keywords.join(", ")));
    }
    c.listed(&rules::ODF_DATES, dates, vec![part.into()]);
    c.listed(&rules::ODF_EDITING, editing, vec![part.into()]);
    c.listed(&rules::ODF_DESCRIPTIVE, descriptive, vec![part.into()]);
    let n = user_defined.len() as u64;
    c.counted(&rules::ODF_USER_DEFINED, n, user_defined, vec![part.into()]);
}

fn settings<R: Read + Seek>(ar: &mut Archive<R>, c: &mut Collector) {
    let part = "settings.xml";
    if !ar.contains(part) {
        return;
    }
    let mut current: Option<String> = None;
    let mut text = String::new();
    let mut printer: Option<String> = None;
    let mut recording = false;
    let result = ar.read(part).and_then(|bytes| {
        xml::walk(&bytes, &c.limits, |_, ev| {
            match ev {
                XmlEvent::Start(e) if e.is(NS_CONFIG, "config-item") => {
                    current = e.attr(NS_CONFIG, "name").map(str::to_owned);
                    text.clear();
                }
                XmlEvent::Text(t) if current.is_some() => text.push_str(t),
                XmlEvent::End(e) if e.is(NS_CONFIG, "config-item") => {
                    match current.as_deref() {
                        Some("PrinterName") if !text.trim().is_empty() => {
                            printer = Some(text.trim().to_owned());
                        }
                        Some("RecordChanges") if text.trim() == "true" => recording = true,
                        _ => {}
                    }
                    current = None;
                }
                _ => {}
            }
            ControlFlow::Continue(())
        })
        .map_err(PartError::Xml)
    });
    if let Err(e) = result {
        c.part_failed(CheckId::Properties, part, &e);
        c.part_failed(CheckId::TrackedChanges, part, &e);
        return;
    }
    if let Some(p) = printer {
        c.value(&rules::ODF_PRINTER, &p, part);
    }
    if recording {
        c.value(&rules::ODF_RECORD_CHANGES, "on", part);
    }
}

/// State collected while walking `content.xml` and `styles.xml`.
#[derive(Default)]
struct Body {
    annotation_authors: Tally,
    annotation_parts: BTreeSet<String>,
    change_kinds: BTreeMap<&'static str, u64>,
    change_authors: Tally,
    change_parts: BTreeSet<String>,
    hyperlinks: Vec<Item>,
    hyperlink_count: u64,
    hyperlink_parts: BTreeSet<String>,
    external: Vec<Item>,
    external_parts: BTreeSet<String>,
    paths: Vec<Item>,
    path_parts: BTreeSet<String>,
    hidden: BTreeMap<&'static str, u64>,
    hidden_parts: BTreeSet<String>,
    events: Vec<Item>,
    event_parts: BTreeSet<String>,
}

impl Body {
    fn walk<R: Read + Seek>(&mut self, ar: &mut Archive<R>, c: &mut Collector, part: &str) {
        let entries: BTreeSet<String> = ar
            .entries()
            .iter()
            .map(|e| e.name.trim_end_matches('/').to_ascii_lowercase())
            .collect();
        // Annotation and change-info authors are in <dc:creator> children.
        let mut annotation_depth: Option<usize> = None;
        let mut annotation_author = String::new();
        let mut change_kind: Option<&'static str> = None;
        let mut change_author = String::new();
        let mut in_creator = false;
        let result = ar.read(part).and_then(|bytes| {
            xml::walk(&bytes, &c.limits, |stack, ev| {
                match ev {
                    XmlEvent::Start(e) => {
                        let ns = e.name.ns.as_str();
                        let local = e.name.local.as_str();
                        if e.is(NS_OFFICE, "annotation") {
                            annotation_depth = Some(stack.len());
                            annotation_author.clear();
                        } else if ns == NS_TEXT
                            && matches!(local, "insertion" | "deletion" | "format-change")
                        {
                            if stack.iter().any(|s| s.is(NS_TEXT, "changed-region")) {
                                change_kind = Some(match local {
                                    "insertion" => "Insertions",
                                    "deletion" => "Deletions",
                                    _ => "Formatting changes",
                                });
                                change_author.clear();
                            }
                        } else if e.is(NS_DC, "creator") {
                            in_creator = true;
                        } else if ns == NS_TEXT
                            && matches!(local, "hidden-text" | "hidden-paragraph")
                        {
                            let label = if local == "hidden-text" {
                                "Hidden text fields"
                            } else {
                                "Hidden paragraphs"
                            };
                            *self.hidden.entry(label).or_default() += 1;
                            self.hidden_parts.insert(part.to_owned());
                        } else if e.is(NS_TEXT, "section")
                            && e.attr(NS_TEXT, "display") == Some("none")
                        {
                            *self.hidden.entry("Hidden sections").or_default() += 1;
                            self.hidden_parts.insert(part.to_owned());
                        } else if e.is(NS_TEXT, "section")
                            && e.attr(NS_TEXT, "display") == Some("condition")
                        {
                            *self
                                .hidden
                                .entry("Conditionally hidden sections")
                                .or_default() += 1;
                            self.hidden_parts.insert(part.to_owned());
                        } else if e.is(NS_SCRIPT, "event-listener") {
                            let target = e
                                .attr(NS_SCRIPT, "macro-name")
                                .or_else(|| e.attr(NS_XLINK, "href"))
                                .unwrap_or("");
                            let event = e.attr(NS_SCRIPT, "event-name").unwrap_or("event");
                            self.events.push(item(event, target));
                            self.event_parts.insert(part.to_owned());
                        }
                        // Event listeners are reported above; their href is a macro URL.
                        if let Some(href) = e
                            .attr(NS_XLINK, "href")
                            .filter(|_| !e.is(NS_SCRIPT, "event-listener"))
                        {
                            self.link(part, e.is(NS_TEXT, "a"), local, href, &entries);
                        }
                    }
                    XmlEvent::Text(t) if in_creator => {
                        if annotation_depth.is_some() && change_kind.is_none() {
                            annotation_author.push_str(t);
                        } else if change_kind.is_some() {
                            change_author.push_str(t);
                        }
                    }
                    XmlEvent::End(e) => {
                        if e.is(NS_DC, "creator") {
                            in_creator = false;
                        } else if e.is(NS_OFFICE, "annotation")
                            && annotation_depth == Some(stack.len())
                        {
                            self.annotation_authors.add(&annotation_author);
                            self.annotation_parts.insert(part.to_owned());
                            annotation_depth = None;
                        } else if e.name.ns == NS_TEXT
                            && matches!(
                                e.name.local.as_str(),
                                "insertion" | "deletion" | "format-change"
                            )
                            && let Some(kind) = change_kind.take()
                        {
                            *self.change_kinds.entry(kind).or_default() += 1;
                            self.change_authors.add(&change_author);
                            self.change_parts.insert(part.to_owned());
                        }
                    }
                    XmlEvent::Text(_) => {}
                }
                ControlFlow::Continue(())
            })
            .map_err(PartError::Xml)
        });
        if let Err(e) = result {
            for check in [
                CheckId::Comments,
                CheckId::TrackedChanges,
                CheckId::ExternalReferences,
                CheckId::Macros,
                CheckId::HiddenContent,
            ] {
                c.part_failed(check, part, &e);
            }
        }
    }

    fn link(
        &mut self,
        part: &str,
        is_hyperlink: bool,
        element: &str,
        href: &str,
        entries: &BTreeSet<String>,
    ) {
        let h = href.trim();
        if h.is_empty() || h.starts_with('#') {
            return;
        }
        let has_scheme = scheme(h).is_some();
        if !is_hyperlink && !has_scheme && !is_relative_outside(h) {
            // A package-internal reference such as "Pictures/x.png" or "./Object 1".
            let inner = h
                .trim_start_matches("./")
                .trim_end_matches('/')
                .to_ascii_lowercase();
            if entries.contains(&inner)
                || entries.iter().any(|e| e.starts_with(&format!("{inner}/")))
            {
                return;
            }
        }
        if scheme(h).is_some_and(|s| s.starts_with("vnd.sun.star.script") || s == "macro") {
            self.events.push(item("Link to a macro", h));
            self.event_parts.insert(part.to_owned());
            return;
        }
        if is_hyperlink {
            self.hyperlink_count += 1;
            if !self.hyperlinks.iter().any(|i| i.label == h) {
                self.hyperlinks.push(item(h, part));
            }
            self.hyperlink_parts.insert(part.to_owned());
        } else {
            self.external.push(item(element_label(element), h));
            self.external_parts.insert(part.to_owned());
        }
        if looks_like_file_path(h) || !has_scheme {
            let label = if is_hyperlink {
                "Hyperlink".to_owned()
            } else {
                element_label(element)
            };
            self.paths.push(item(label, h));
            self.path_parts.insert(part.to_owned());
        }
    }

    fn report(self, c: &mut Collector) {
        let set = |s: BTreeSet<String>| s.into_iter().collect::<Vec<_>>();
        let total = self.annotation_authors.total();
        c.counted(
            &rules::ODF_ANNOTATIONS,
            total,
            self.annotation_authors.items("comment", "comments"),
            set(self.annotation_parts),
        );

        let total = self.change_authors.total();
        let mut items: Vec<Item> = self
            .change_kinds
            .iter()
            .map(|(k, n)| item(*k, n.to_string()))
            .collect();
        items.extend(
            self.change_authors
                .items("change", "changes")
                .into_iter()
                .map(|i| item(format!("Author: {}", i.label), i.value)),
        );
        c.counted(
            &rules::ODF_TRACKED_CHANGES,
            total,
            items,
            set(self.change_parts),
        );

        c.counted(
            &rules::ODF_HYPERLINKS,
            self.hyperlink_count,
            self.hyperlinks,
            set(self.hyperlink_parts),
        );
        c.counted(
            &rules::ODF_EXTERNAL,
            self.external.len() as u64,
            self.external,
            set(self.external_parts),
        );
        c.counted(
            &rules::ODF_FILE_PATHS,
            self.paths.len() as u64,
            self.paths,
            set(self.path_parts),
        );

        let total: u64 = self.hidden.values().sum();
        let items = self
            .hidden
            .iter()
            .map(|(k, n)| item(*k, n.to_string()))
            .collect();
        c.counted(
            &rules::ODF_HIDDEN_TEXT,
            total,
            items,
            set(self.hidden_parts),
        );

        c.counted(
            &rules::ODF_EVENTS,
            self.events.len() as u64,
            self.events,
            set(self.event_parts),
        );
    }
}

fn element_label(local: &str) -> String {
    match local {
        "image" => "Linked image",
        "object" | "object-ole" => "Linked object",
        "section-source" => "Linked section",
        "plugin" | "applet" | "floating-frame" => "Linked frame or plug-in",
        "background-image" => "Linked background image",
        "dde-source" | "dde-connection-decl" => "DDE link",
        _ => return format!("Linked resource ({local})"),
    }
    .to_owned()
}

/// The URI scheme of `href`, lower case, if it has one ("https", "file", ...).
fn scheme(href: &str) -> Option<String> {
    let (head, _) = href.split_once(':')?;
    let mut chars = head.chars();
    let first = chars.next()?;
    // A single letter before ':' is a drive letter, not a scheme.
    if head.len() < 2 || !first.is_ascii_alphabetic() {
        return None;
    }
    if head
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.'))
    {
        Some(head.to_ascii_lowercase())
    } else {
        None
    }
}

/// A reference relative to the document's own location (outside the package).
fn is_relative_outside(href: &str) -> bool {
    let h = href.trim();
    h.starts_with("../")
        || h.starts_with("..\\")
        || h.starts_with('/')
        || h.starts_with("\\\\")
        || (scheme(h).is_none() && h.len() >= 2 && h.as_bytes()[1] == b':')
}

fn package_entries<R: Read + Seek>(ar: &Archive<R>, c: &mut Collector) {
    let names: Vec<(String, u64)> = ar
        .entries()
        .iter()
        .filter(|e| e.name_problem.is_none())
        .map(|e| (e.name.clone(), e.size))
        .collect();
    // Embedded objects live in "Object N/" folders (or "Object N" files for OLE data).
    let mut objects: BTreeSet<String> = BTreeSet::new();
    for (name, _) in &names {
        let top = name.split('/').next().unwrap_or("");
        if top.starts_with("Object ") && !top.is_empty() {
            objects.insert(top.to_owned());
        }
    }
    let items = objects
        .iter()
        .map(|o| item(o.clone(), "embedded object"))
        .collect();
    let locations = objects.iter().map(|o| format!("{o}/")).collect();
    c.counted(&rules::ODF_EMBEDDED, objects.len() as u64, items, locations);

    let in_dir = |dir: &str| -> Vec<String> {
        names
            .iter()
            .filter(|(n, _)| n.starts_with(dir) && !n.ends_with('/'))
            .map(|(n, _)| n.clone())
            .collect()
    };
    let basic: Vec<String> = in_dir("Basic/")
        .into_iter()
        .filter(|n| !n.ends_with("script-lc.xml") && !n.ends_with("script-lb.xml"))
        .collect();
    let items = basic
        .iter()
        .map(|n| item(n.clone(), "macro module"))
        .collect();
    c.counted(&rules::ODF_BASIC, basic.len() as u64, items, basic.clone());

    let scripts = in_dir("Scripts/");
    let items = scripts
        .iter()
        .map(|n| item(n.clone(), "script file"))
        .collect();
    c.counted(
        &rules::ODF_SCRIPTS,
        scripts.len() as u64,
        items,
        scripts.clone(),
    );

    let thumbs: Vec<String> = names
        .iter()
        .filter(|(n, _)| n.starts_with("Thumbnails/") && !n.ends_with('/'))
        .map(|(n, _)| n.clone())
        .collect();
    c.counted(&rules::ODF_THUMBNAIL, thumbs.len() as u64, vec![], thumbs);

    let signatures: Vec<String> = names
        .iter()
        .filter(|(n, _)| {
            n.eq_ignore_ascii_case("META-INF/documentsignatures.xml")
                || n.eq_ignore_ascii_case("META-INF/macrosignatures.xml")
        })
        .map(|(n, _)| n.clone())
        .collect();
    c.counted(
        &rules::ODF_SIGNATURES,
        signatures.len() as u64,
        vec![],
        signatures,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schemes_and_drive_letters_are_told_apart() {
        assert_eq!(scheme("https://example.com").as_deref(), Some("https"));
        assert_eq!(scheme("file:///C:/x").as_deref(), Some("file"));
        assert_eq!(scheme("C:\\Users\\x"), None);
        assert_eq!(scheme("Pictures/a.png"), None);
        assert!(is_relative_outside("../shared/report.ods"));
        assert!(is_relative_outside("C:\\Users\\x\\a.ott"));
        assert!(!is_relative_outside("Pictures/a.png"));
    }
}
