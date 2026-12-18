# Privacy inspection: demo.docx

- **Format:** Word document
- **Size:** 10270 bytes
- **SHA-256:** `fe7e2b0f7aa522c456910f147559cf85a292f140ac998152be44a97bcb6c1fc1`
- **Status:** Complete: every check ran
- **Tool:** document-privacy-studio 0.1.0 (report schema 1.0)

> This report lists metadata and structures that Document Privacy Studio recognises. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed, and formats change. Review the document itself before sharing it.

## Checks

| Check | Status | Findings |
| --- | --- | --- |
| People and identities | Inspected | 5 |
| Document properties | Inspected | 8 |
| Comments | Inspected | 1 |
| Tracked changes | Inspected | 2 |
| External references | Inspected | 3 |
| Embedded objects | Inspected | 0 |
| Macros and scripts | Inspected | 0 |
| Hidden and easily overlooked content | Inspected | 2 |
| Archive structure | Inspected | 0 |

## People and identities

### Author

**Value:** Ada Lovelace

The author field in the document properties. Office applications usually fill it from the user name or account of whoever created the file, and keep it when the file is copied or reused as a template.

Rule `ooxml.core.creator` · found in `docProps/core.xml`

### Last modified by

**Value:** Charles Babbage

The name stored as the last person to save the document. It is updated on every save and can differ from the author.

Rule `ooxml.core.last_modified_by` · found in `docProps/core.xml`

### Company or organisation

**Value:** Example Engines Ltd

An organisation name in the extended document properties, usually taken from the application's or operating system's registration settings.

Rule `ooxml.app.company` · found in `docProps/app.xml`

### Manager

**Value:** Mary Somerville

A manager name in the extended document properties. It is only present if someone or some template entered it.

Rule `ooxml.app.manager` · found in `docProps/app.xml`

### People list

**Count:** 2

- Ada Lovelace: user id ada.lovelace@example.com, provider AD
- Charles Babbage: user id Charles Babbage, provider None

A list of people kept by the application for comments and tracked changes. Entries can include account identifiers (for example an e-mail address or directory id) in addition to display names.

Rule `ooxml.people.list` · found in `word/people.xml`

## Document properties

### Revision number

**Value:** 7

A counter that some applications increase on every save. It hints at how often the document was edited.

Rule `ooxml.core.revision` · found in `docProps/core.xml`

### Creation, modification and print dates

- Last printed: 2026-03-03T08:00:00Z
- Created: 2026-03-01T09:15:00Z
- Modified: 2026-03-04T16:40:00Z

Timestamps in the document properties. They are set by the application and can reveal when and in which time zone a document was worked on.

Rule `ooxml.core.dates` · found in `docProps/core.xml`

### Title, subject and other descriptive properties

- Title: Notes on the Analytical Engine (demo)
- Subject: Synthetic demo document
- Keywords: demo; synthetic; metadata

Descriptive properties such as title, subject, keywords, category and status. They are not shown in the document body and may have been inherited from a template or an older version of the file.

Rule `ooxml.core.descriptive` · found in `docProps/core.xml`

### Application and version

**Value:** Example Office Writer 1.0

The application, and often its exact version, that last saved the document.

Rule `ooxml.app.application` · found in `docProps/app.xml`

### Template name

**Value:** Example-Letterhead.dotx

The name of the template the document was based on. Template names can refer to an organisation's internal templates.

Rule `ooxml.app.template` · found in `docProps/app.xml`

### Total editing time

**Value:** 42 minutes

The total number of minutes the document has been open for editing, as recorded by the application.

Rule `ooxml.app.total_editing_time` · found in `docProps/app.xml`

### Custom properties

**Count:** 2

- Project code: DEMO-0042
- MSIP\_Label\_00000000-0000-0000-0000-000000000000\_SiteId: 11111111-2222-3333-4444-555555555555

Custom document properties added by people, templates, add-ins or document management systems. They can include sensitivity labels, tenant or site identifiers, case numbers or other internal values.

Rule `ooxml.custom.properties` · found in `docProps/custom.xml`

### Revision save identifiers

**Count:** 3

Random identifiers that Word records for each editing session. They do not contain names, but they can be used to tell whether two documents share editing history.

Rule `ooxml.docx.revision_save_ids` · found in `word/settings.xml`

## Comments

### Comments

**Count:** 2

- Ada Lovelace: 1 comment
- Charles Babbage: 1 comment

Comments attached to the document, with their authors. Comments are easy to overlook when a document is shared, especially if comment display is switched off.

Rule `ooxml.comments` · found in `word/comments.xml`

## Tracked changes

### Tracked changes

**Count:** 3

- Deletions: 1
- Insertions: 2
- Author: Ada Lovelace: 1 change
- Author: Charles Babbage: 2 changes

Insertions, deletions, moves and formatting changes recorded with change tracking that have not been accepted or rejected. Deleted text is still stored in the file, together with the author and time of each change.

Rule `ooxml.docx.tracked_changes` · found in `word/document.xml`, `word/footer1.xml`

### Change tracking is switched on

**Value:** on

The document is set to record changes. Future edits will be stored as tracked changes with the editor's name.

Rule `ooxml.docx.track_changes_on` · found in `word/settings.xml`

## External references

### Hyperlinks

**Count:** 1

- https://example.com/engine?utm\_source=demo-newsletter: word/document.xml

Links to external addresses. They are part of the visible content in most cases, but their targets can include tracking parameters, internal addresses or file paths.

Rule `ooxml.rels.hyperlinks` · found in `word/_rels/document.xml.rels`

### External resources

**Count:** 1

- Attached template: file:///C:/Users/ada/AppData/Roaming/Microsoft/Templates/Example-Letterhead.dotx

References to resources outside the document that are not hyperlinks: attached templates, linked images, linked objects or other workbooks. An application may contact these locations when the document is opened.

Rule `ooxml.rels.external_resources` · found in `word/_rels/settings.xml.rels`

### Local or network file paths

**Count:** 1

- Attached template: file:///C:/Users/ada/AppData/Roaming/Microsoft/Templates/Example-Letterhead.dotx

External references that point to a local drive, a network share or a file URL. Such paths often contain user names, folder structures or server names.

Rule `ooxml.rels.file_paths` · found in `word/_rels/settings.xml.rels`

## Hidden and easily overlooked content

### Thumbnail image

**Count:** 1

- thumbnail.png: 70 bytes

A preview image of the first page or slide, saved when the document was last saved. It may not match the current content.

Rule `ooxml.thumbnail` · found in `docProps/thumbnail.png`

### Hidden text

**Count:** 1

Text runs formatted as hidden. The text is stored in the file and can be shown by changing a display setting.

Rule `ooxml.docx.hidden_text` · found in `word/document.xml`

## Not inspected by this version

- The visible text is not searched for names, e-mail addresses, numbers or other personal data.
- Images inside the document are not opened, so their own metadata (EXIF, GPS location, camera details, editing history) is not inspected.
- Embedded objects and attached files are listed but never opened, executed or parsed; their own metadata is not inspected.
- Macro projects and scripts are detected by presence only; their code is never read, run or analysed.
- Binary parts (printer settings, legacy binary data, fonts) are listed at most; their contents are not decoded.
- Password-protected documents cannot be inspected without the password, which this tool never asks for.
- Cached values (for example spreadsheet values copied from linked workbooks or pivot caches) are not examined.
