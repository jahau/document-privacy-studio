//! The catalogue of finding rules. Every finding in a report comes from one of
//! these; ids are stable within a major schema version and documented in
//! `docs/finding-schema.md` (a test checks that every id is documented).
//!
//! Explanations are deliberately neutral: they say what the item is, where it
//! usually comes from and why someone might want to know before sharing. They
//! never rate severity or tell the reader what to do.

use crate::report::CheckId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
    pub id: &'static str,
    pub check: CheckId,
    pub title: &'static str,
    pub explanation: &'static str,
}

macro_rules! rules {
    ($($name:ident = ($id:literal, $check:ident, $title:literal, $explanation:literal);)*) => {
        $(pub const $name: Rule = Rule { id: $id, check: CheckId::$check, title: $title, explanation: $explanation };)*
        /// Every rule, in catalogue order.
        pub const ALL: &[Rule] = &[$($name),*];
    };
}

rules! {
    // --- Office Open XML (DOCX, XLSX, PPTX) -------------------------------------------------
    OOXML_CREATOR = ("ooxml.core.creator", People, "Author",
        "The author field in the document properties. Office applications usually fill it from the user name or account of whoever created the file, and keep it when the file is copied or reused as a template.");
    OOXML_LAST_MODIFIED_BY = ("ooxml.core.last_modified_by", People, "Last modified by",
        "The name stored as the last person to save the document. It is updated on every save and can differ from the author.");
    OOXML_COMPANY = ("ooxml.app.company", People, "Company or organisation",
        "An organisation name in the extended document properties, usually taken from the application's or operating system's registration settings.");
    OOXML_MANAGER = ("ooxml.app.manager", People, "Manager",
        "A manager name in the extended document properties. It is only present if someone or some template entered it.");
    OOXML_PEOPLE = ("ooxml.people.list", People, "People list",
        "A list of people kept by the application for comments and tracked changes. Entries can include account identifiers (for example an e-mail address or directory id) in addition to display names.");
    OOXML_SIGNATURES = ("ooxml.digital_signatures", People, "Digital signature parts",
        "The document contains digital signature parts. Signatures normally embed the signer's certificate, which identifies a person or organisation.");
    OOXML_DATES = ("ooxml.core.dates", Properties, "Creation, modification and print dates",
        "Timestamps in the document properties. They are set by the application and can reveal when and in which time zone a document was worked on.");
    OOXML_REVISION = ("ooxml.core.revision", Properties, "Revision number",
        "A counter that some applications increase on every save. It hints at how often the document was edited.");
    OOXML_DESCRIPTIVE = ("ooxml.core.descriptive", Properties, "Title, subject and other descriptive properties",
        "Descriptive properties such as title, subject, keywords, category and status. They are not shown in the document body and may have been inherited from a template or an older version of the file.");
    OOXML_APPLICATION = ("ooxml.app.application", Properties, "Application and version",
        "The application, and often its exact version, that last saved the document.");
    OOXML_TEMPLATE = ("ooxml.app.template", Properties, "Template name",
        "The name of the template the document was based on. Template names can refer to an organisation's internal templates.");
    OOXML_TOTAL_TIME = ("ooxml.app.total_editing_time", Properties, "Total editing time",
        "The total number of minutes the document has been open for editing, as recorded by the application.");
    OOXML_CUSTOM = ("ooxml.custom.properties", Properties, "Custom properties",
        "Custom document properties added by people, templates, add-ins or document management systems. They can include sensitivity labels, tenant or site identifiers, case numbers or other internal values.");
    OOXML_RSIDS = ("ooxml.docx.revision_save_ids", Properties, "Revision save identifiers",
        "Random identifiers that Word records for each editing session. They do not contain names, but they can be used to tell whether two documents share editing history.");
    OOXML_PRINTER = ("ooxml.printer_settings", Properties, "Printer settings",
        "Binary printer settings stored with the document. They usually contain the name of the printer that was last used and are not decoded by this tool.");
    OOXML_COMMENTS = ("ooxml.comments", Comments, "Comments",
        "Comments attached to the document, with their authors. Comments are easy to overlook when a document is shared, especially if comment display is switched off.");
    OOXML_TRACKED_CHANGES = ("ooxml.docx.tracked_changes", TrackedChanges, "Tracked changes",
        "Insertions, deletions, moves and formatting changes recorded with change tracking that have not been accepted or rejected. Deleted text is still stored in the file, together with the author and time of each change.");
    OOXML_TRACKING_ON = ("ooxml.docx.track_changes_on", TrackedChanges, "Change tracking is switched on",
        "The document is set to record changes. Future edits will be stored as tracked changes with the editor's name.");
    OOXML_XLSX_REVISIONS = ("ooxml.xlsx.revision_log", TrackedChanges, "Shared workbook revision history",
        "A revision log from the legacy shared-workbook feature. It records changes and the names of the people who made them.");
    OOXML_HYPERLINKS = ("ooxml.rels.hyperlinks", ExternalReferences, "Hyperlinks",
        "Links to external addresses. They are part of the visible content in most cases, but their targets can include tracking parameters, internal addresses or file paths.");
    OOXML_EXTERNAL = ("ooxml.rels.external_resources", ExternalReferences, "External resources",
        "References to resources outside the document that are not hyperlinks: attached templates, linked images, linked objects or other workbooks. An application may contact these locations when the document is opened.");
    OOXML_FILE_PATHS = ("ooxml.rels.file_paths", ExternalReferences, "Local or network file paths",
        "External references that point to a local drive, a network share or a file URL. Such paths often contain user names, folder structures or server names.");
    OOXML_HYPERLINK_BASE = ("ooxml.app.hyperlink_base", ExternalReferences, "Hyperlink base",
        "A base address used to resolve relative links in the document.");
    OOXML_EMBEDDED = ("ooxml.embedded.objects", EmbeddedObjects, "Embedded objects and files",
        "Other files stored inside the document (for example OLE objects, spreadsheets in a presentation or attached packages). They can carry their own content and metadata, which this tool does not open.");
    OOXML_VBA = ("ooxml.macros.vba_project", Macros, "VBA macro project",
        "The document contains a VBA project. Macro code can carry author names and file paths of its own. It is detected by presence only and never read or run.");
    OOXML_MACRO_TYPE = ("ooxml.macros.macro_enabled_type", Macros, "Macro-enabled file type",
        "The document's content type is a macro-enabled variant (such as .docm, .xlsm or .pptm).");
    OOXML_XLM = ("ooxml.macros.excel4_macro_sheets", Macros, "Excel 4.0 macro sheets",
        "The workbook contains Excel 4.0 (XLM) macro sheets, a legacy macro format. They are detected by presence only.");
    OOXML_ACTIVEX = ("ooxml.macros.activex_controls", Macros, "ActiveX controls",
        "The document contains ActiveX control parts. Controls can run code when enabled. They are detected by presence only.");
    OOXML_HIDDEN_SHEETS = ("ooxml.xlsx.hidden_sheets", HiddenContent, "Hidden worksheets",
        "Worksheets marked hidden or very hidden. Their content is stored in full and can be made visible again.");
    OOXML_HIDDEN_SLIDES = ("ooxml.pptx.hidden_slides", HiddenContent, "Hidden slides",
        "Slides that are skipped in slide shows but stored in full in the file.");
    OOXML_NOTES = ("ooxml.pptx.speaker_notes", HiddenContent, "Speaker notes",
        "Slides with speaker notes. Notes are not shown during a presentation but travel with the file.");
    OOXML_HIDDEN_TEXT = ("ooxml.docx.hidden_text", HiddenContent, "Hidden text",
        "Text runs formatted as hidden. The text is stored in the file and can be shown by changing a display setting.");
    OOXML_THUMBNAIL = ("ooxml.thumbnail", HiddenContent, "Thumbnail image",
        "A preview image of the first page or slide, saved when the document was last saved. It may not match the current content.");
    OOXML_CUSTOM_XML = ("ooxml.custom_xml_parts", HiddenContent, "Custom XML data",
        "Custom XML data parts, used by templates, document management systems and content controls. They can hold data that is not visible in the document.");

    // --- OpenDocument text (ODT) --------------------------------------------------------------
    ODF_INITIAL_CREATOR = ("odf.meta.initial_creator", People, "Initial creator",
        "The name of the person who created the document, as recorded by the application from its user settings.");
    ODF_CREATOR = ("odf.meta.creator", People, "Last modified by",
        "The name of the person who last saved the document.");
    ODF_PRINTED_BY = ("odf.meta.printed_by", People, "Printed by",
        "The name of the person who last printed the document.");
    ODF_SIGNATURES = ("odf.digital_signatures", People, "Digital signatures",
        "The document contains digital signatures. Signatures normally embed the signer's certificate, which identifies a person or organisation.");
    ODF_DATES = ("odf.meta.dates", Properties, "Creation, modification and print dates",
        "Timestamps in the document metadata, set by the application.");
    ODF_EDITING = ("odf.meta.editing_statistics", Properties, "Editing cycles and duration",
        "How many times the document was saved and the total editing time, as recorded by the application.");
    ODF_GENERATOR = ("odf.meta.generator", Properties, "Application and version",
        "The application, and usually its exact version and platform, that last saved the document.");
    ODF_DESCRIPTIVE = ("odf.meta.descriptive", Properties, "Title, subject and other descriptive metadata",
        "Descriptive metadata such as title, subject, description, keywords and language. It is not shown in the document body and may have been inherited from a template.");
    ODF_USER_DEFINED = ("odf.meta.user_defined", Properties, "Custom properties",
        "User-defined metadata fields added by people, templates or extensions.");
    ODF_PRINTER = ("odf.settings.printer_name", Properties, "Printer name",
        "The name of the printer configured for the document, stored in the document settings.");
    ODF_ANNOTATIONS = ("odf.annotations", Comments, "Comments",
        "Comments (annotations) in the document, with their authors and dates.");
    ODF_TRACKED_CHANGES = ("odf.tracked_changes", TrackedChanges, "Tracked changes",
        "Recorded insertions, deletions and formatting changes that have not been accepted or rejected. Deleted text is still stored in the file, with the author and time of each change.");
    ODF_RECORD_CHANGES = ("odf.settings.record_changes", TrackedChanges, "Change recording is switched on",
        "The document is set to record changes. Future edits will be stored with the editor's name.");
    ODF_HYPERLINKS = ("odf.links.hyperlinks", ExternalReferences, "Hyperlinks",
        "Links to external addresses in the text. Their targets can include tracking parameters, internal addresses or file paths.");
    ODF_EXTERNAL = ("odf.links.external_resources", ExternalReferences, "External resources",
        "Linked images, objects, sections or templates stored outside the document. An application may load these locations when the document is opened.");
    ODF_FILE_PATHS = ("odf.links.file_paths", ExternalReferences, "Local or network file paths",
        "References that point to a local drive, a network share, a file URL or a location relative to where the document was saved. Such paths often contain user names or folder structures.");
    ODF_TEMPLATE = ("odf.meta.template", ExternalReferences, "Template reference",
        "A reference to the template the document was created from, often a path on the author's computer or network.");
    ODF_EMBEDDED = ("odf.embedded.objects", EmbeddedObjects, "Embedded objects",
        "Objects stored inside the document (charts, formulas, other documents or OLE objects). They can carry their own content and metadata, which this tool does not open.");
    ODF_BASIC = ("odf.macros.basic", Macros, "Basic macro libraries",
        "The document contains Basic macro libraries. They are detected by presence only and never read or run.");
    ODF_SCRIPTS = ("odf.macros.scripts", Macros, "Scripts",
        "The document contains script files (for example JavaScript, BeanShell or Python). They are detected by presence only and never read or run.");
    ODF_EVENTS = ("odf.macros.event_listeners", Macros, "Event-bound macros",
        "Elements that bind macros or scripts to events such as opening the document or clicking a control.");
    ODF_HIDDEN_TEXT = ("odf.hidden.text", HiddenContent, "Hidden text, paragraphs and sections",
        "Text, paragraphs or sections that are hidden or shown only under a condition. Their content is stored in the file.");
    ODF_THUMBNAIL = ("odf.thumbnail", HiddenContent, "Thumbnail image",
        "A preview image of the first page, saved when the document was last saved. It may not match the current content.");

    // --- Archive structure (all formats) ------------------------------------------------------
    ARCHIVE_UNSAFE_NAMES = ("archive.unsafe_entry_names", Archive, "Unsafe entry names",
        "Entries whose names are absolute paths, contain `..` segments, drive letters, backslashes or control characters. Office applications do not create such names. These entries were not read.");
    ARCHIVE_DUPLICATES = ("archive.duplicate_entry_names", Archive, "Duplicate entry names",
        "The archive contains the same entry name more than once. Different programs may read different copies, so these entries were not read.");
    ARCHIVE_ENCRYPTED = ("archive.encrypted_entries", Archive, "Encrypted entries",
        "Entries encrypted at the ZIP level. Office applications do not create these; they were not read.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_ids_are_unique_and_well_formed() {
        let mut ids: Vec<&str> = ALL.iter().map(|r| r.id).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "duplicate rule id");
        for id in ids {
            assert!(
                id.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_'),
                "{id}"
            );
        }
    }

    #[test]
    fn explanations_stay_neutral() {
        for rule in ALL {
            let lower = rule.explanation.to_lowercase();
            for word in [
                "critical",
                "danger",
                "severe",
                "high risk",
                "you must",
                "you should",
                "remove",
            ] {
                assert!(!lower.contains(word), "{}: {word}", rule.id);
            }
        }
    }
}
