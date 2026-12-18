# Finding schema

Every inspection produces one report. The app shows it, and exports it as JSON, HTML or Markdown;
the command-line tool prints it. The JSON form is the reference and is described by
[`schemas/inspection-report-v1.schema.json`](../schemas/inspection-report-v1.schema.json)
(JSON Schema draft 2020-12). Example reports for the demo documents are in
[`examples/reports/`](../examples/reports).

## Versioning

`schema_version` is `MAJOR.MINOR`, currently **1.0**.

- A minor version only adds optional properties, new enum values, new checks or new rule ids.
  Consumers should ignore what they do not know.
- Anything else (removing or renaming a property, changing a meaning) is a new major version with a
  new schema file. Rule ids are stable within a major version.

## Report

| Property | Type | Meaning |
| --- | --- | --- |
| `$schema` | string | The schema id above. |
| `schema_version` | string | `"1.0"`. |
| `tool` | object | `name` (`document-privacy-studio`) and `version`. |
| `document` | object | `file_name` (the name only, never the directory), `size_bytes`, `sha256` (of the bytes inspected), `format` and `format_label`. |
| `status` | enum | See [Status](#status). |
| `status_detail` | string, optional | Why the status is not `complete`, in plain language. |
| `checks` | array | One entry per check, always all of them, in a fixed order. |
| `findings` | array | What was found, grouped by check in check order. |
| `not_inspected` | array | Things this version never inspects, whatever the document contains (`id`, `description`). |

The report contains no timestamp of the inspection, so the same file always gives the same report.

### Status

| `status` | Meaning |
| --- | --- |
| `complete` | Every check ran on every part it needs. |
| `partial` | At least one check did not run completely; its `status` and `notes` say why (for example a malformed part, a DTD, a size limit or encrypted content). |
| `unsupported` | The file is not a supported format (legacy `.doc`, encrypted Office files, PDF, ODS, XLSB, plain ZIP, ...). Nothing was inspected and every check is `not_inspected`. |
| `failed` | The file could not be read as an archive: missing, malformed, truncated or over an archive-level limit. |

`format` is `docx`, `xlsx`, `pptx`, `odt`, `unsupported` (recognised but not supported) or
`unknown`. Template and macro-enabled variants (`.dotx`, `.docm`, `.xlsm`, `.pptm`, `.ott`, ...)
use the base format and say which variant in `format_label`.

## Checks

A check is `inspected` when it ran on every part it needs, `partial` when some of those parts could
not be read, and `not_inspected` when it did not run at all. Together with `findings` (the number of
findings for the check) this separates "looked and found nothing" from "did not look".

| `id` | Label | What it covers |
| --- | --- | --- |
| `people` | People and identities | Author and editor names, company, manager, people lists with account ids, signatures. |
| `properties` | Document properties | Dates, descriptive properties, application, template, editing time, custom properties, printer, revision ids. |
| `comments` | Comments | Comments and their authors. |
| `tracked_changes` | Tracked changes | Unaccepted changes and their authors; change tracking switched on. |
| `external_references` | External references | Hyperlinks, linked templates, images, objects and workbooks, local and network paths. |
| `embedded_objects` | Embedded objects | Files and objects stored inside the document (never opened). |
| `macros` | Macros and scripts | VBA projects, XLM macro sheets, ActiveX controls, ODF Basic and scripts, event bindings (never read or run). |
| `hidden_content` | Hidden and easily overlooked content | Hidden sheets, slides, text and sections, speaker notes, thumbnails, custom XML data. |
| `archive` | Archive structure | Unsafe, duplicate or encrypted ZIP entries. |

## Finding

| Property | Type | Meaning |
| --- | --- | --- |
| `id` | string | Stable rule id (see below). |
| `check` | enum | The check the finding belongs to. |
| `title` | string | Short, neutral title. |
| `explanation` | string | What the item is, where it usually comes from and why it can matter when sharing. Never a severity rating or an instruction. |
| `value` | string, optional | The value found, for findings about one value. |
| `count` | integer, optional | How many instances were found, for findings that count things. Counts are always complete. |
| `items` | array, optional | Details as `label`/`value` pairs, at most 50. |
| `items_truncated` | `true`, optional | Present when `items` was cut short. |
| `locations` | array | The archive parts the finding was read from. |

There is deliberately **no severity**: whether an author name or a comment matters depends on who
the document is shared with. The app presents findings neutrally and leaves the judgement to the
reader.

Values come from the document and are untrusted. Before they reach any output, whitespace is
collapsed, control, bidirectional-formatting and invisible characters are shown as `[U+XXXX]`, and
values longer than 300 characters are shortened with `…`. HTML and Markdown output additionally
escape them.

## Rules

### Office Open XML (DOCX, XLSX, PPTX)

| Rule id | Check | Title |
| --- | --- | --- |
| `ooxml.core.creator` | people | Author |
| `ooxml.core.last_modified_by` | people | Last modified by |
| `ooxml.app.company` | people | Company or organisation |
| `ooxml.app.manager` | people | Manager |
| `ooxml.people.list` | people | People list (`people.xml`, `persons`, comment authors, shared-workbook user names), with account ids when present |
| `ooxml.digital_signatures` | people | Digital signature parts |
| `ooxml.core.dates` | properties | Creation, modification and print dates |
| `ooxml.core.revision` | properties | Revision number |
| `ooxml.core.descriptive` | properties | Title, subject, keywords, description, category, status, identifier, language, version |
| `ooxml.app.application` | properties | Application and version |
| `ooxml.app.template` | properties | Template name |
| `ooxml.app.total_editing_time` | properties | Total editing time |
| `ooxml.custom.properties` | properties | Custom properties (including sensitivity label properties) |
| `ooxml.docx.revision_save_ids` | properties | Revision save identifiers (`w:rsid`) |
| `ooxml.printer_settings` | properties | Printer settings parts (presence only) |
| `ooxml.comments` | comments | Comments (Word, legacy and threaded Excel, legacy and modern PowerPoint) per author |
| `ooxml.docx.tracked_changes` | tracked_changes | Insertions, deletions, moves, formatting and table changes per author, in the body, headers, footers, footnotes and endnotes |
| `ooxml.docx.track_changes_on` | tracked_changes | Change tracking is switched on |
| `ooxml.xlsx.revision_log` | tracked_changes | Shared workbook revision history |
| `ooxml.rels.hyperlinks` | external_references | Hyperlinks (external relationships) |
| `ooxml.rels.external_resources` | external_references | Other external relationships: attached templates, linked images, objects, workbooks, frames |
| `ooxml.rels.file_paths` | external_references | External targets that are local, UNC or `file:` paths |
| `ooxml.app.hyperlink_base` | external_references | Hyperlink base |
| `ooxml.embedded.objects` | embedded_objects | Parts under `embeddings/`, OLE objects and packages (name and size only) |
| `ooxml.macros.vba_project` | macros | VBA project parts (presence only) |
| `ooxml.macros.macro_enabled_type` | macros | Macro-enabled content type |
| `ooxml.macros.excel4_macro_sheets` | macros | Excel 4.0 (XLM) macro sheets |
| `ooxml.macros.activex_controls` | macros | ActiveX control parts |
| `ooxml.xlsx.hidden_sheets` | hidden_content | Hidden and very hidden worksheets |
| `ooxml.pptx.hidden_slides` | hidden_content | Hidden slides |
| `ooxml.pptx.speaker_notes` | hidden_content | Slides whose notes contain text |
| `ooxml.docx.hidden_text` | hidden_content | Runs formatted as hidden (`w:vanish`) |
| `ooxml.thumbnail` | hidden_content | Thumbnail image |
| `ooxml.custom_xml_parts` | hidden_content | Custom XML data parts |

### OpenDocument text (ODT)

| Rule id | Check | Title |
| --- | --- | --- |
| `odf.meta.initial_creator` | people | Initial creator |
| `odf.meta.creator` | people | Last modified by |
| `odf.meta.printed_by` | people | Printed by |
| `odf.digital_signatures` | people | Digital signatures |
| `odf.meta.dates` | properties | Creation, modification and print dates |
| `odf.meta.editing_statistics` | properties | Editing cycles and duration |
| `odf.meta.generator` | properties | Application and version |
| `odf.meta.descriptive` | properties | Title, subject, description, keywords, language |
| `odf.meta.user_defined` | properties | Custom properties |
| `odf.settings.printer_name` | properties | Printer name |
| `odf.annotations` | comments | Comments (annotations) per author |
| `odf.tracked_changes` | tracked_changes | Insertions, deletions and formatting changes per author |
| `odf.settings.record_changes` | tracked_changes | Change recording is switched on |
| `odf.links.hyperlinks` | external_references | Hyperlinks |
| `odf.links.external_resources` | external_references | Linked images, objects, sections and frames outside the package |
| `odf.links.file_paths` | external_references | Local, network, `file:` or document-relative paths (including the template) |
| `odf.meta.template` | external_references | Template reference |
| `odf.embedded.objects` | embedded_objects | Embedded objects (`Object N/`) |
| `odf.macros.basic` | macros | Basic macro libraries (presence only) |
| `odf.macros.scripts` | macros | Script files (presence only) |
| `odf.macros.event_listeners` | macros | Event-bound macros and links to macros |
| `odf.hidden.text` | hidden_content | Hidden text fields, hidden paragraphs, hidden and conditional sections |
| `odf.thumbnail` | hidden_content | Thumbnail image |

### Archive structure (all formats)

| Rule id | Check | Title |
| --- | --- | --- |
| `archive.unsafe_entry_names` | archive | Absolute, `..`, drive-letter, backslash or control-character names (never read) |
| `archive.duplicate_entry_names` | archive | Names that occur more than once, compared case-insensitively (never read) |
| `archive.encrypted_entries` | archive | ZIP-level encrypted entries (never read) |

A test (`crates/core/tests/examples.rs`) fails if a rule in
[`crates/core/src/rules.rs`](../crates/core/src/rules.rs) is missing from this page.
