# Privacy inspection: demo.xlsx

- **Format:** Excel workbook
- **Size:** 9231 bytes
- **SHA-256:** `b65a9ff1ce08ca4a8aaaf7900d4962b370d3cfffedf937a262bb8201de5a4cd5`
- **Status:** Complete: every check ran
- **Tool:** document-privacy-studio 0.1.0 (report schema 1.0)

> This report lists metadata and structures that Document Privacy Studio recognises. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed, and formats change. Review the document itself before sharing it.

## Checks

| Check | Status | Findings |
| --- | --- | --- |
| People and identities | Inspected | 3 |
| Document properties | Inspected | 4 |
| Comments | Inspected | 1 |
| Tracked changes | Inspected | 0 |
| External references | Inspected | 2 |
| Embedded objects | Inspected | 0 |
| Macros and scripts | Inspected | 0 |
| Hidden and easily overlooked content | Inspected | 1 |
| Archive structure | Inspected | 0 |

## People and identities

### Author

**Value:** Grace Hopper

The author field in the document properties. Office applications usually fill it from the user name or account of whoever created the file, and keep it when the file is copied or reused as a template.

Rule `ooxml.core.creator` · found in `docProps/core.xml`

### Last modified by

**Value:** Alan Turing

The name stored as the last person to save the document. It is updated on every save and can differ from the author.

Rule `ooxml.core.last_modified_by` · found in `docProps/core.xml`

### Company or organisation

**Value:** Example Computing Lab

An organisation name in the extended document properties, usually taken from the application's or operating system's registration settings.

Rule `ooxml.app.company` · found in `docProps/app.xml`

## Document properties

### Revision number

**Value:** 3

A counter that some applications increase on every save. It hints at how often the document was edited.

Rule `ooxml.core.revision` · found in `docProps/core.xml`

### Creation, modification and print dates

- Created: 2026-03-01T09:15:00Z
- Modified: 2026-03-04T16:40:00Z

Timestamps in the document properties. They are set by the application and can reveal when and in which time zone a document was worked on.

Rule `ooxml.core.dates` · found in `docProps/core.xml`

### Title, subject and other descriptive properties

- Title: Quarterly figures (demo)
- Subject: Synthetic demo workbook
- Keywords: demo

Descriptive properties such as title, subject, keywords, category and status. They are not shown in the document body and may have been inherited from a template or an older version of the file.

Rule `ooxml.core.descriptive` · found in `docProps/core.xml`

### Application and version

**Value:** Example Office Sheets 1.0

The application, and often its exact version, that last saved the document.

Rule `ooxml.app.application` · found in `docProps/app.xml`

## Comments

### Comments

**Count:** 3

- Alan Turing: 2 comments
- Grace Hopper: 1 comment

Comments attached to the document, with their authors. Comments are easy to overlook when a document is shared, especially if comment display is switched off.

Rule `ooxml.comments` · found in `xl/comments1.xml`

## External references

### External resources

**Count:** 1

- Linked workbook: file:///C:/Users/grace/Documents/budget-2026.xlsx

References to resources outside the document that are not hyperlinks: attached templates, linked images, linked objects or other workbooks. An application may contact these locations when the document is opened.

Rule `ooxml.rels.external_resources` · found in `xl/externalLinks/_rels/externalLink1.xml.rels`

### Local or network file paths

**Count:** 1

- Linked workbook: file:///C:/Users/grace/Documents/budget-2026.xlsx

External references that point to a local drive, a network share or a file URL. Such paths often contain user names, folder structures or server names.

Rule `ooxml.rels.file_paths` · found in `xl/externalLinks/_rels/externalLink1.xml.rels`

## Hidden and easily overlooked content

### Hidden worksheets

**Count:** 2

- Salaries (demo): hidden
- Lookup: very hidden

Worksheets marked hidden or very hidden. Their content is stored in full and can be made visible again.

Rule `ooxml.xlsx.hidden_sheets` · found in `xl/workbook.xml`

## Not inspected by this version

- The visible text is not searched for names, e-mail addresses, numbers or other personal data.
- Images inside the document are not opened, so their own metadata (EXIF, GPS location, camera details, editing history) is not inspected.
- Embedded objects and attached files are listed but never opened, executed or parsed; their own metadata is not inspected.
- Macro projects and scripts are detected by presence only; their code is never read, run or analysed.
- Binary parts (printer settings, legacy binary data, fonts) are listed at most; their contents are not decoded.
- Password-protected documents cannot be inspected without the password, which this tool never asks for.
- Cached values (for example spreadsheet values copied from linked workbooks or pivot caches) are not examined.
