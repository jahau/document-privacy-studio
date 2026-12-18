# Privacy inspection: demo.pptx

- **Format:** PowerPoint presentation
- **Size:** 25417 bytes
- **SHA-256:** `76235e0fddf3f7d88f170f6945705ebcdc5f9ec951bcae9d07b14adf43ce7440`
- **Status:** Complete: every check ran
- **Tool:** document-privacy-studio 0.1.0 (report schema 1.0)

> This report lists metadata and structures that Document Privacy Studio recognises. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed, and formats change. Review the document itself before sharing it.

## Checks

| Check | Status | Findings |
| --- | --- | --- |
| People and identities | Inspected | 4 |
| Document properties | Inspected | 5 |
| Comments | Inspected | 1 |
| Tracked changes | Inspected | 0 |
| External references | Inspected | 2 |
| Embedded objects | Inspected | 1 |
| Macros and scripts | Inspected | 0 |
| Hidden and easily overlooked content | Inspected | 2 |
| Archive structure | Inspected | 0 |

## People and identities

### Author

**Value:** Katherine Johnson

The author field in the document properties. Office applications usually fill it from the user name or account of whoever created the file, and keep it when the file is copied or reused as a template.

Rule `ooxml.core.creator` · found in `docProps/core.xml`

### Last modified by

**Value:** Dorothy Vaughan

The name stored as the last person to save the document. It is updated on every save and can differ from the author.

Rule `ooxml.core.last_modified_by` · found in `docProps/core.xml`

### Company or organisation

**Value:** Example Flight Research

An organisation name in the extended document properties, usually taken from the application's or operating system's registration settings.

Rule `ooxml.app.company` · found in `docProps/app.xml`

### People list

**Count:** 2

- Dorothy Vaughan: name only
- Katherine Johnson: name only

A list of people kept by the application for comments and tracked changes. Entries can include account identifiers (for example an e-mail address or directory id) in addition to display names.

Rule `ooxml.people.list` · found in `ppt/commentAuthors.xml`

## Document properties

### Revision number

**Value:** 12

A counter that some applications increase on every save. It hints at how often the document was edited.

Rule `ooxml.core.revision` · found in `docProps/core.xml`

### Creation, modification and print dates

- Created: 2026-03-01T09:15:00Z
- Modified: 2026-03-04T16:40:00Z

Timestamps in the document properties. They are set by the application and can reveal when and in which time zone a document was worked on.

Rule `ooxml.core.dates` · found in `docProps/core.xml`

### Title, subject and other descriptive properties

- Title: Roadmap (demo)
- Subject: Synthetic demo presentation
- Keywords: demo

Descriptive properties such as title, subject, keywords, category and status. They are not shown in the document body and may have been inherited from a template or an older version of the file.

Rule `ooxml.core.descriptive` · found in `docProps/core.xml`

### Application and version

**Value:** Example Office Slides 1.0

The application, and often its exact version, that last saved the document.

Rule `ooxml.app.application` · found in `docProps/app.xml`

### Total editing time

**Value:** 95 minutes

The total number of minutes the document has been open for editing, as recorded by the application.

Rule `ooxml.app.total_editing_time` · found in `docProps/app.xml`

## Comments

### Comments

**Count:** 2

- Dorothy Vaughan: 1 comment
- Katherine Johnson: 1 comment

Comments attached to the document, with their authors. Comments are easy to overlook when a document is shared, especially if comment display is switched off.

Rule `ooxml.comments` · found in `ppt/comments/comment1.xml`

## External references

### External resources

**Count:** 1

- Linked image: file://fileserver.example/marketing/logo.png

References to resources outside the document that are not hyperlinks: attached templates, linked images, linked objects or other workbooks. An application may contact these locations when the document is opened.

Rule `ooxml.rels.external_resources` · found in `ppt/slides/_rels/slide1.xml.rels`

### Local or network file paths

**Count:** 1

- Linked image: file://fileserver.example/marketing/logo.png

External references that point to a local drive, a network share or a file URL. Such paths often contain user names, folder structures or server names.

Rule `ooxml.rels.file_paths` · found in `ppt/slides/_rels/slide1.xml.rels`

## Embedded objects

### Embedded objects and files

**Count:** 1

- Demo\_Workbook.xlsx: 9.0 KiB

Other files stored inside the document (for example OLE objects, spreadsheets in a presentation or attached packages). They can carry their own content and metadata, which this tool does not open.

Rule `ooxml.embedded.objects` · found in `ppt/embeddings/Demo_Workbook.xlsx`

## Hidden and easily overlooked content

### Hidden slides

**Count:** 1

- slide2.xml: hidden

Slides that are skipped in slide shows but stored in full in the file.

Rule `ooxml.pptx.hidden_slides` · found in `ppt/slides/slide2.xml`

### Speaker notes

**Count:** 1

Slides with speaker notes. Notes are not shown during a presentation but travel with the file.

Rule `ooxml.pptx.speaker_notes` · found in `ppt/notesSlides/notesSlide1.xml`

## Not inspected by this version

- The visible text is not searched for names, e-mail addresses, numbers or other personal data.
- Images inside the document are not opened, so their own metadata (EXIF, GPS location, camera details, editing history) is not inspected.
- Embedded objects and attached files are listed but never opened, executed or parsed; their own metadata is not inspected.
- Macro projects and scripts are detected by presence only; their code is never read, run or analysed.
- Binary parts (printer settings, legacy binary data, fonts) are listed at most; their contents are not decoded.
- Password-protected documents cannot be inspected without the password, which this tool never asks for.
- Cached values (for example spreadsheet values copied from linked workbooks or pivot caches) are not examined.
