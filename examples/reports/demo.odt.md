# Privacy inspection: demo.odt

- **Format:** OpenDocument text
- **Size:** 7049 bytes
- **SHA-256:** `92bebf25589385a9b2137d19280bcc525dbb403875667d937a35876b26d1ea92`
- **Status:** Complete: every check ran
- **Tool:** document-privacy-studio 0.1.0 (report schema 1.0)

> This report lists metadata and structures that Document Privacy Studio recognises. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed, and formats change. Review the document itself before sharing it.

## Checks

| Check | Status | Findings |
| --- | --- | --- |
| People and identities | Inspected | 3 |
| Document properties | Inspected | 6 |
| Comments | Inspected | 1 |
| Tracked changes | Inspected | 2 |
| External references | Inspected | 4 |
| Embedded objects | Inspected | 0 |
| Macros and scripts | Inspected | 0 |
| Hidden and easily overlooked content | Inspected | 2 |
| Archive structure | Inspected | 0 |

## People and identities

### Initial creator

**Value:** Ada Lovelace

The name of the person who created the document, as recorded by the application from its user settings.

Rule `odf.meta.initial_creator` · found in `meta.xml`

### Last modified by

**Value:** Charles Babbage

The name of the person who last saved the document.

Rule `odf.meta.creator` · found in `meta.xml`

### Printed by

**Value:** Mary Somerville

The name of the person who last printed the document.

Rule `odf.meta.printed_by` · found in `meta.xml`

## Document properties

### Application and version

**Value:** ExampleOffice/1.0

The application, and usually its exact version and platform, that last saved the document.

Rule `odf.meta.generator` · found in `meta.xml`

### Creation, modification and print dates

- Created: 2026-02-10T08:30:00
- Modified: 2026-02-12T17:05:00
- Last printed: 2026-02-11T09:00:00

Timestamps in the document metadata, set by the application.

Rule `odf.meta.dates` · found in `meta.xml`

### Editing cycles and duration

- Editing cycles: 12
- Editing duration: PT3H25M

How many times the document was saved and the total editing time, as recorded by the application.

Rule `odf.meta.editing_statistics` · found in `meta.xml`

### Title, subject and other descriptive metadata

- Title: Meeting notes (demo)
- Subject: Synthetic demo document
- Keywords: demo, synthetic

Descriptive metadata such as title, subject, description, keywords and language. It is not shown in the document body and may have been inherited from a template.

Rule `odf.meta.descriptive` · found in `meta.xml`

### Custom properties

**Count:** 1

- Project code: DEMO-0042

User-defined metadata fields added by people, templates or extensions.

Rule `odf.meta.user_defined` · found in `meta.xml`

### Printer name

**Value:** Office-Printer-3rd-Floor

The name of the printer configured for the document, stored in the document settings.

Rule `odf.settings.printer_name` · found in `settings.xml`

## Comments

### Comments

**Count:** 2

- Ada Lovelace: 1 comment
- Charles Babbage: 1 comment

Comments (annotations) in the document, with their authors and dates.

Rule `odf.annotations` · found in `content.xml`

## Tracked changes

### Change recording is switched on

**Value:** on

The document is set to record changes. Future edits will be stored with the editor's name.

Rule `odf.settings.record_changes` · found in `settings.xml`

### Tracked changes

**Count:** 2

- Deletions: 1
- Insertions: 1
- Author: Ada Lovelace: 1 change
- Author: Charles Babbage: 1 change

Recorded insertions, deletions and formatting changes that have not been accepted or rejected. Deleted text is still stored in the file, with the author and time of each change.

Rule `odf.tracked_changes` · found in `content.xml`

## External references

### Template reference

**Value:** file:///home/ada/Templates/letterhead.ott

A reference to the template the document was created from, often a path on the author's computer or network.

Rule `odf.meta.template` · found in `meta.xml`

### Hyperlinks

**Count:** 1

- https://example.org/minutes?ref=demo: content.xml

Links to external addresses in the text. Their targets can include tracking parameters, internal addresses or file paths.

Rule `odf.links.hyperlinks` · found in `content.xml`

### External resources

**Count:** 1

- Linked image: ../shared/logo.png

Linked images, objects, sections or templates stored outside the document. An application may load these locations when the document is opened.

Rule `odf.links.external_resources` · found in `content.xml`

### Local or network file paths

**Count:** 2

- Template: file:///home/ada/Templates/letterhead.ott
- Linked image: ../shared/logo.png

References that point to a local drive, a network share, a file URL or a location relative to where the document was saved. Such paths often contain user names or folder structures.

Rule `odf.links.file_paths` · found in `content.xml`, `meta.xml`

## Hidden and easily overlooked content

### Hidden text, paragraphs and sections

**Count:** 1

- Hidden paragraphs: 1

Text, paragraphs or sections that are hidden or shown only under a condition. Their content is stored in the file.

Rule `odf.hidden.text` · found in `content.xml`

### Thumbnail image

**Count:** 1

A preview image of the first page, saved when the document was last saved. It may not match the current content.

Rule `odf.thumbnail` · found in `Thumbnails/thumbnail.png`

## Not inspected by this version

- The visible text is not searched for names, e-mail addresses, numbers or other personal data.
- Images inside the document are not opened, so their own metadata (EXIF, GPS location, camera details, editing history) is not inspected.
- Embedded objects and attached files are listed but never opened, executed or parsed; their own metadata is not inspected.
- Macro projects and scripts are detected by presence only; their code is never read, run or analysed.
- Binary parts (printer settings, legacy binary data, fonts) are listed at most; their contents are not decoded.
- Password-protected documents cannot be inspected without the password, which this tool never asks for.
- Cached values (for example spreadsheet values copied from linked workbooks or pivot caches) are not examined.
