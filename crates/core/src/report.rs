//! The inspection report: the versioned finding schema.
//!
//! The JSON form is described in `docs/finding-schema.md` and
//! `schemas/inspection-report-v1.schema.json`. Minor versions only add optional
//! fields or new enum values that consumers can ignore; anything else is a new
//! major version.

use serde::Serialize;

/// Identifier of the schema, as written into every report.
pub const SCHEMA_ID: &str =
    "https://github.com/jahau/document-privacy-studio/schemas/inspection-report-v1.schema.json";
/// Version of the report schema.
pub const SCHEMA_VERSION: &str = "1.0";
/// Name of the tool, as written into every report.
pub const TOOL_NAME: &str = "document-privacy-studio";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Report {
    #[serde(rename = "$schema")]
    pub schema: &'static str,
    pub schema_version: &'static str,
    pub tool: Tool,
    pub document: DocumentInfo,
    pub status: ReportStatus,
    /// Why the status is not `complete`, in plain language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_detail: Option<String>,
    /// One entry per check, in a fixed order, so a reader can tell "inspected,
    /// nothing found" from "not inspected".
    pub checks: Vec<Check>,
    pub findings: Vec<Finding>,
    /// Things this version never inspects, whatever the document contains.
    pub not_inspected: Vec<NotInspected>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Tool {
    pub name: &'static str,
    pub version: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocumentInfo {
    /// File name only; the directory is never written into a report.
    pub file_name: String,
    pub size_bytes: u64,
    /// SHA-256 of the file as inspected, lowercase hex.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    pub format: Format,
    /// Human-readable format, e.g. "Word document (macro-enabled)".
    pub format_label: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Docx,
    Xlsx,
    Pptx,
    Odt,
    /// Recognised but not supported (legacy binary Office, other OpenDocument types, ...).
    Unsupported,
    /// Not recognised.
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    /// Every check ran on every part it needs.
    Complete,
    /// Some checks did not run completely; see `checks`.
    Partial,
    /// The file is not a supported format; nothing was inspected.
    Unsupported,
    /// The file could not be read as an archive (malformed, or over a limit).
    Failed,
}

/// The checks, in report order. Each finding belongs to exactly one check.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum CheckId {
    People,
    Properties,
    Comments,
    TrackedChanges,
    ExternalReferences,
    EmbeddedObjects,
    Macros,
    HiddenContent,
    Archive,
}

impl CheckId {
    pub const ALL: [CheckId; 9] = [
        CheckId::People,
        CheckId::Properties,
        CheckId::Comments,
        CheckId::TrackedChanges,
        CheckId::ExternalReferences,
        CheckId::EmbeddedObjects,
        CheckId::Macros,
        CheckId::HiddenContent,
        CheckId::Archive,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CheckId::People => "People and identities",
            CheckId::Properties => "Document properties",
            CheckId::Comments => "Comments",
            CheckId::TrackedChanges => "Tracked changes",
            CheckId::ExternalReferences => "External references",
            CheckId::EmbeddedObjects => "Embedded objects",
            CheckId::Macros => "Macros and scripts",
            CheckId::HiddenContent => "Hidden and easily overlooked content",
            CheckId::Archive => "Archive structure",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            CheckId::People => "people",
            CheckId::Properties => "properties",
            CheckId::Comments => "comments",
            CheckId::TrackedChanges => "tracked_changes",
            CheckId::ExternalReferences => "external_references",
            CheckId::EmbeddedObjects => "embedded_objects",
            CheckId::Macros => "macros",
            CheckId::HiddenContent => "hidden_content",
            CheckId::Archive => "archive",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    /// The check ran on every part it needs.
    Inspected,
    /// The check ran, but some parts could not be read; see `notes`.
    Partial,
    /// The check did not run (unsupported format, encrypted content, ...).
    NotInspected,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Check {
    pub id: CheckId,
    pub label: &'static str,
    pub status: CheckStatus,
    /// Number of findings that belong to this check.
    pub findings: usize,
    /// Parts that could not be read and other remarks.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Finding {
    /// Stable rule id, e.g. `ooxml.core.creator`; see docs/finding-schema.md.
    pub id: &'static str,
    pub check: CheckId,
    /// Short, neutral title.
    pub title: &'static str,
    /// What this is, where it usually comes from and why it can matter when
    /// sharing. Never a severity or an instruction.
    pub explanation: &'static str,
    /// The value found, when the finding is about one value (shortened and with
    /// control characters made visible).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// How many instances were found, when the finding counts things.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    /// Supporting details (label and value pairs), at most
    /// `Limits::max_items_per_finding`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<Item>,
    /// True when `items` was cut short.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub items_truncated: bool,
    /// Archive parts the finding was read from.
    pub locations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Item {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NotInspected {
    pub id: &'static str,
    pub description: &'static str,
}

/// What every report lists as not inspected by this version.
pub fn never_inspected() -> Vec<NotInspected> {
    vec![
        NotInspected {
            id: "body_text",
            description: "The visible text is not searched for names, e-mail addresses, numbers or other personal data.",
        },
        NotInspected {
            id: "image_metadata",
            description: "Images inside the document are not opened, so their own metadata (EXIF, GPS location, camera details, editing history) is not inspected.",
        },
        NotInspected {
            id: "embedded_object_contents",
            description: "Embedded objects and attached files are listed but never opened, executed or parsed; their own metadata is not inspected.",
        },
        NotInspected {
            id: "macro_code",
            description: "Macro projects and scripts are detected by presence only; their code is never read, run or analysed.",
        },
        NotInspected {
            id: "binary_parts",
            description: "Binary parts (printer settings, legacy binary data, fonts) are listed at most; their contents are not decoded.",
        },
        NotInspected {
            id: "encrypted_documents",
            description: "Password-protected documents cannot be inspected without the password, which this tool never asks for.",
        },
        NotInspected {
            id: "cached_values",
            description: "Cached values (for example spreadsheet values copied from linked workbooks or pivot caches) are not examined.",
        },
    ]
}
