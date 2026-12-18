//! Entry points and the shared collector used by the format inspectors.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, Cursor, Read, Seek, SeekFrom};
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::archive::{Archive, PartError};
use crate::limits::Limits;
use crate::report::{
    Check, CheckId, CheckStatus, DocumentInfo, Finding, Format, Item, Report, ReportStatus,
    SCHEMA_ID, SCHEMA_VERSION, TOOL_NAME, Tool, never_inspected,
};
use crate::rules::{self, Rule};
use crate::text::clean_value;
use crate::{odf, ooxml};

/// Inspects a file. The file is opened read-only and never modified; the
/// report contains the file name but not the directory.
pub fn inspect_path(path: &Path, limits: &Limits) -> Report {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let file_name = clean_value(&file_name, limits.max_value_chars);
    let failed = |size: u64, detail: String| {
        empty_report(
            &file_name,
            size,
            None,
            Format::Unknown,
            "Unknown",
            ReportStatus::Failed,
            detail,
        )
    };
    // `File::open` opens for reading only.
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) => return failed(0, format!("The file could not be opened: {e}")),
    };
    let size = match file.metadata() {
        Ok(m) if m.is_file() => m.len(),
        Ok(_) => return failed(0, "The path is not a regular file.".into()),
        Err(e) => return failed(0, format!("The file could not be read: {e}")),
    };
    if size > limits.max_file_bytes {
        return failed(
            size,
            format!(
                "The file is {size} bytes, larger than the limit of {} bytes.",
                limits.max_file_bytes
            ),
        );
    }
    let mut reader = BufReader::new(file);
    let sha256 = match sha256_of(&mut reader) {
        Ok(h) => h,
        Err(e) => return failed(size, format!("The file could not be read: {e}")),
    };
    inspect_reader(&file_name, reader, size, Some(sha256), limits)
}

/// Inspects a document held in memory (used by tests and by callers that already
/// have the bytes).
pub fn inspect_bytes(file_name: &str, bytes: &[u8], limits: &Limits) -> Report {
    let file_name = clean_value(file_name, limits.max_value_chars);
    let size = bytes.len() as u64;
    if size > limits.max_file_bytes {
        return empty_report(
            &file_name,
            size,
            None,
            Format::Unknown,
            "Unknown",
            ReportStatus::Failed,
            format!(
                "The file is {size} bytes, larger than the limit of {} bytes.",
                limits.max_file_bytes
            ),
        );
    }
    let sha256 = hex(&Sha256::digest(bytes));
    inspect_reader(&file_name, Cursor::new(bytes), size, Some(sha256), limits)
}

fn sha256_of<R: Read + Seek>(reader: &mut R) -> std::io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    reader.seek(SeekFrom::Start(0))?;
    Ok(hex(&hasher.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// What a format inspector concluded about the package.
pub(crate) enum Outcome {
    Inspected { format: Format, label: String },
    Unsupported { label: String, reason: String },
    Failed { label: String, reason: String },
}

fn inspect_reader<R: Read + Seek>(
    file_name: &str,
    mut reader: R,
    size: u64,
    sha256: Option<String>,
    limits: &Limits,
) -> Report {
    let mut magic = [0u8; 8];
    let got = read_up_to(&mut reader, &mut magic).unwrap_or(0);
    let magic = &magic[..got];
    let unsupported = |label: &str, detail: &str| {
        empty_report(
            file_name,
            size,
            sha256.clone(),
            Format::Unsupported,
            label,
            ReportStatus::Unsupported,
            detail.to_owned(),
        )
    };
    if magic.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        return unsupported(
            "Compound file (legacy Office or encrypted document)",
            "This is an OLE compound file: either a legacy binary Office document (.doc, .xls, .ppt) or a password-protected (encrypted) Office document. Neither is supported; nothing was inspected.",
        );
    }
    if magic.starts_with(b"%PDF") {
        return unsupported(
            "PDF document",
            "PDF files are not supported in this version; nothing was inspected.",
        );
    }
    if !(magic.starts_with(b"PK\x03\x04") || magic.starts_with(b"PK\x05\x06")) {
        return empty_report(
            file_name,
            size,
            sha256,
            Format::Unknown,
            "Unknown",
            ReportStatus::Unsupported,
            "The file is not a ZIP-based document (DOCX, XLSX, PPTX or ODT); nothing was inspected."
                .into(),
        );
    }
    if reader.seek(SeekFrom::Start(0)).is_err() {
        return empty_report(
            file_name,
            size,
            sha256,
            Format::Unknown,
            "Unknown",
            ReportStatus::Failed,
            "The file could not be read.".into(),
        );
    }
    let mut archive = match Archive::open(reader, limits) {
        Ok(a) => a,
        Err(e) => {
            return empty_report(
                file_name,
                size,
                sha256,
                Format::Unknown,
                "ZIP archive",
                ReportStatus::Failed,
                format!("Inspection stopped: {e}."),
            );
        }
    };

    let mut c = Collector::new(*limits);
    archive_checks(&archive, &mut c);
    let outcome = if archive.contains("[Content_Types].xml") {
        ooxml::inspect(&mut archive, &mut c)
    } else if archive.contains("mimetype") {
        odf::inspect(&mut archive, &mut c)
    } else {
        Outcome::Unsupported {
            label: "ZIP archive".into(),
            reason: "The file is a ZIP archive but not an Office Open XML or OpenDocument package; nothing was inspected.".into(),
        }
    };
    match outcome {
        Outcome::Inspected { format, label } => c.finish(DocumentInfo {
            file_name: file_name.to_owned(),
            size_bytes: size,
            sha256,
            format,
            format_label: label,
        }),
        Outcome::Unsupported { label, reason } => empty_report(
            file_name,
            size,
            sha256,
            Format::Unsupported,
            &label,
            ReportStatus::Unsupported,
            reason,
        ),
        Outcome::Failed { label, reason } => empty_report(
            file_name,
            size,
            sha256,
            Format::Unknown,
            &label,
            ReportStatus::Failed,
            reason,
        ),
    }
}

fn read_up_to<R: Read>(reader: &mut R, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match reader.read(&mut buf[n..])? {
            0 => break,
            k => n += k,
        }
    }
    Ok(n)
}

fn archive_checks<R: Read + Seek>(archive: &Archive<R>, c: &mut Collector) {
    let unsafe_names: Vec<Item> = archive
        .entries()
        .iter()
        .filter_map(|e| {
            e.name_problem.map(|p| Item {
                label: e.name.clone(),
                value: p.to_owned(),
            })
        })
        .collect();
    if !unsafe_names.is_empty() {
        c.counted(
            &rules::ARCHIVE_UNSAFE_NAMES,
            unsafe_names.len() as u64,
            unsafe_names,
            vec![],
        );
    }
    if !archive.duplicates().is_empty() {
        let items = archive
            .duplicates()
            .iter()
            .map(|d| Item {
                label: d.clone(),
                value: "listed more than once".into(),
            })
            .collect::<Vec<_>>();
        c.counted(
            &rules::ARCHIVE_DUPLICATES,
            items.len() as u64,
            items,
            vec![],
        );
    }
    let encrypted: Vec<Item> = archive
        .entries()
        .iter()
        .filter(|e| e.encrypted)
        .map(|e| Item {
            label: e.name.clone(),
            value: "encrypted".into(),
        })
        .collect();
    if !encrypted.is_empty() {
        c.counted(
            &rules::ARCHIVE_ENCRYPTED,
            encrypted.len() as u64,
            encrypted,
            vec![],
        );
    }
}

fn empty_report(
    file_name: &str,
    size: u64,
    sha256: Option<String>,
    format: Format,
    label: &str,
    status: ReportStatus,
    detail: String,
) -> Report {
    Report {
        schema: SCHEMA_ID,
        schema_version: SCHEMA_VERSION,
        tool: tool(),
        document: DocumentInfo {
            file_name: file_name.to_owned(),
            size_bytes: size,
            sha256,
            format,
            format_label: label.to_owned(),
        },
        status,
        status_detail: Some(detail),
        checks: CheckId::ALL
            .iter()
            .map(|&id| Check {
                id,
                label: id.label(),
                status: CheckStatus::NotInspected,
                findings: 0,
                notes: vec![],
            })
            .collect(),
        findings: vec![],
        not_inspected: never_inspected(),
    }
}

fn tool() -> Tool {
    Tool {
        name: TOOL_NAME,
        version: env!("CARGO_PKG_VERSION"),
    }
}

/// Collects findings and per-check notes while the inspectors run.
pub(crate) struct Collector {
    pub limits: Limits,
    findings: Vec<Finding>,
    notes: BTreeMap<CheckId, Vec<String>>,
    skipped: BTreeMap<CheckId, String>,
}

impl Collector {
    pub fn new(limits: Limits) -> Self {
        Collector {
            limits,
            findings: Vec::new(),
            notes: BTreeMap::new(),
            skipped: BTreeMap::new(),
        }
    }

    /// Shortens and cleans a value for display.
    pub fn clean(&self, raw: &str) -> String {
        clean_value(raw, self.limits.max_value_chars)
    }

    /// A finding about one value.
    pub fn value(&mut self, rule: &Rule, raw: &str, location: &str) {
        let value = self.clean(raw);
        if value.is_empty() {
            return;
        }
        self.push(rule, Some(value), None, vec![], vec![location.to_owned()]);
    }

    /// A finding made of labelled values (for example several dates).
    pub fn listed(&mut self, rule: &Rule, items: Vec<Item>, locations: Vec<String>) {
        let items: Vec<Item> = items.into_iter().filter(|i| !i.value.is_empty()).collect();
        if items.is_empty() {
            return;
        }
        self.push(rule, None, None, items, locations);
    }

    /// A finding that counts instances, with optional details.
    pub fn counted(&mut self, rule: &Rule, count: u64, items: Vec<Item>, locations: Vec<String>) {
        if count == 0 {
            return;
        }
        self.push(rule, None, Some(count), items, locations);
    }

    fn push(
        &mut self,
        rule: &Rule,
        value: Option<String>,
        count: Option<u64>,
        mut items: Vec<Item>,
        mut locations: Vec<String>,
    ) {
        let max = self.limits.max_items_per_finding;
        let items_truncated = items.len() > max;
        items.truncate(max);
        for item in &mut items {
            item.label = self.clean(&item.label);
            item.value = self.clean(&item.value);
        }
        locations.sort();
        locations.dedup();
        let locations_truncated = locations.len() > max;
        locations.truncate(max);
        if locations_truncated {
            locations.push("…".into());
        }
        self.findings.push(Finding {
            id: rule.id,
            check: rule.check,
            title: rule.title,
            explanation: rule.explanation,
            value,
            count,
            items,
            items_truncated,
            locations,
        });
    }

    /// Records that a part needed by a check could not be read.
    pub fn part_failed(&mut self, check: CheckId, part: &str, err: &PartError) {
        let note = format!("{}: {err}", self.clean(part));
        let notes = self.notes.entry(check).or_default();
        if !notes.contains(&note) {
            notes.push(note);
        }
    }

    /// Records a remark that makes a check partial.
    pub fn note(&mut self, check: CheckId, note: String) {
        self.notes.entry(check).or_default().push(note);
    }

    /// Records that a check did not run at all.
    pub fn skip(&mut self, check: CheckId, reason: &str) {
        self.skipped
            .entry(check)
            .or_insert_with(|| reason.to_owned());
    }

    fn finish(mut self, document: DocumentInfo) -> Report {
        self.findings.sort_by_key(|f| f.check);
        let checks: Vec<Check> = CheckId::ALL
            .iter()
            .map(|&id| {
                let findings = self.findings.iter().filter(|f| f.check == id).count();
                let mut notes = self.notes.remove(&id).unwrap_or_default();
                let status = if let Some(reason) = self.skipped.remove(&id) {
                    notes.insert(0, reason);
                    CheckStatus::NotInspected
                } else if notes.is_empty() {
                    CheckStatus::Inspected
                } else {
                    CheckStatus::Partial
                };
                Check {
                    id,
                    label: id.label(),
                    status,
                    findings,
                    notes,
                }
            })
            .collect();
        let incomplete = checks
            .iter()
            .filter(|c| c.status != CheckStatus::Inspected)
            .count();
        let (status, status_detail) = if incomplete == 0 {
            (ReportStatus::Complete, None)
        } else {
            (
                ReportStatus::Partial,
                Some(format!(
                    "{incomplete} of {} checks did not run completely; see the notes of each check.",
                    checks.len()
                )),
            )
        };
        Report {
            schema: SCHEMA_ID,
            schema_version: SCHEMA_VERSION,
            tool: tool(),
            document,
            status,
            status_detail,
            checks,
            findings: self.findings,
            not_inspected: never_inspected(),
        }
    }
}

/// Counts occurrences per key, for "author: n comments" style details.
#[derive(Default)]
pub(crate) struct Tally(BTreeMap<String, u64>);

impl Tally {
    pub fn add(&mut self, key: &str) {
        let key = if key.trim().is_empty() {
            "(no name)".to_owned()
        } else {
            key.trim().to_owned()
        };
        *self.0.entry(key).or_default() += 1;
    }

    pub fn total(&self) -> u64 {
        self.0.values().sum()
    }

    pub fn items(&self, unit: &str, plural: &str) -> Vec<Item> {
        self.0
            .iter()
            .map(|(k, &n)| Item {
                label: k.clone(),
                value: format!("{n} {}", if n == 1 { unit } else { plural }),
            })
            .collect()
    }
}

/// Builds an item.
pub(crate) fn item(label: impl Into<String>, value: impl Into<String>) -> Item {
    Item {
        label: label.into(),
        value: value.into(),
    }
}
