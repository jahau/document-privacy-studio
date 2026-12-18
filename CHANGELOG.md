# Changelog

All notable changes are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Reports have their own `schema_version`; see
[docs/finding-schema.md](docs/finding-schema.md).

## [Unreleased]

### Added

- Read-only inspection engine (`crates/core`, no UI dependency) for DOCX, XLSX and PPTX (including
  template and macro-enabled variants) and ODT. Parts are selected by content type, not file name.
- Checks: author and editor names, company and manager, people lists with account ids, digital
  signature parts; dates, descriptive and custom properties, application, template, editing time,
  revision save ids, printer settings; comments per author (Word, legacy and threaded Excel, legacy
  and modern PowerPoint, ODF annotations); tracked changes per author and change tracking switched
  on; hyperlinks, external resources and local or network paths; embedded objects; VBA projects,
  XLM macro sheets, ActiveX controls, ODF Basic libraries, scripts and event-bound macros (presence
  only); hidden sheets, slides, text and sections, speaker notes, thumbnails, custom XML data;
  unsafe, duplicate and encrypted ZIP entries.
- Versioned finding schema 1.0 (`schemas/inspection-report-v1.schema.json`) with severity-neutral
  explanations, a per-check status that separates "nothing found" from "not inspected", and an
  explicit list of what is never inspected.
- JSON, Markdown and self-contained HTML reports.
- Security limits: no DTDs (no entity expansion, no external entities), XML depth and event
  limits, ZIP entry count, per-part, total and compression-ratio limits, unsafe entry names never
  read, nothing extracted to disk, no network access.
- Tauri 2 desktop app with a responsive TypeScript UI: open dialog, drag and drop, findings grouped
  by check, report export. The webview has no file system, dialog, shell or HTTP permissions.
- `document-privacy-inspect` command-line tool.
- Synthetic demo documents (`examples/documents/`) generated in code, with committed example
  reports, and CI on Linux, Windows and macOS.

[Unreleased]: https://github.com/jahau/document-privacy-studio/commits/main
