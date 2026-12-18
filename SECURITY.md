# Security and privacy

## Design boundaries

Document Privacy Studio treats every document as untrusted input and as someone else's data.

- **Read-only.** Documents are opened with a read-only file handle and never written, renamed,
  re-saved or "cleaned". Tests check that the bytes, the modification time and the read-only flag
  of inspected files are unchanged and that no side files appear. Reports are written only to a
  path chosen in a save dialog (or with `--output`); the app and the CLI refuse a target that is
  the inspected document, and the app refuses report names with a document extension. The CLI
  refuses to replace an existing file unless `--force` is given.
- **Nothing is extracted to disk.** ZIP entry names are only lookup keys. Names that would be unsafe
  to extract (absolute paths, `..` segments, drive letters, backslashes, control characters, empty
  or over-long names) and duplicate names (compared case-insensitively) are reported and never
  read.
- **Nothing is executed or parsed as code.** VBA projects, XLM macro sheets, ActiveX controls, ODF
  Basic libraries, scripts and embedded objects are detected from the archive directory, content
  types and element names only. Their bytes are never decompressed, decoded, run or handed to
  another program.
- **XML without DTDs.** Parts are parsed with `quick-xml`. A document type declaration
  (`<!DOCTYPE`) makes the part fail, so no entity is ever declared or expanded (no "billion
  laughs") and no external entity or DTD is ever fetched (no XXE). Only the five predefined
  entities and numeric character references are resolved; any other entity reference is an error.
  Nesting depth and event count are limited.
- **ZIP bomb limits.** Only XML parts are decompressed, one at a time, into memory. The limits are
  checked against the sizes the archive declares and again against the bytes actually produced;
  reading stops one byte past a limit.
- **No network access.** The inspection engine has no networking code. The desktop app has no
  HTTP, shell, file system or updater plugin; its Content-Security-Policy allows only the app's own
  bundled files and the Tauri IPC channel. The webview cannot read or write files: it calls three
  commands (`open_document`, `current_report`, `save_report`), and the file dialogs are shown from
  Rust. External links in documents are shown as text, never opened or resolved. No telemetry.
- **No paths in reports.** Reports contain the file name, not the directory.
- **Untrusted values are neutralised.** Values from documents have control, bidirectional and
  invisible characters made visible as `[U+XXXX]` and are shortened. The UI sets them with
  `textContent` only (a lint rule forbids `innerHTML`); HTML reports escape every value, contain no
  scripts and carry `default-src 'none'`; Markdown reports escape Markdown syntax.

## Limits

| Limit | Default | Effect when exceeded |
| --- | --- | --- |
| Input file size | 1 GiB | Not opened (`failed`). |
| ZIP entries | 20,000 | Not inspected (`failed`). |
| Entry name length | 1,024 bytes | Entry reported as unsafe, not read. |
| Uncompressed size of one XML part | 128 MiB | Part not read; the checks that need it become `partial`. |
| Total decompressed bytes per inspection | 512 MiB | Further parts not read (`partial`). |
| Compression ratio of a part over 1 MiB | 200:1 | Part not read (`partial`). |
| XML nesting depth | 256 | Part fails (`partial`). |
| XML events per part | 20,000,000 | Part fails (`partial`). |
| Parts of one kind read (slides, comment parts, ...) | 5,000 | The rest are skipped with a note (`partial`). |
| Listed details per finding | 50 | Counts stay complete; the list is marked as truncated. |
| Value length in reports | 300 characters | Shortened with `…`. |

The limits are in [`crates/core/src/limits.rs`](crates/core/src/limits.rs) and covered by tests
in [`crates/core/tests/security.rs`](crates/core/tests/security.rs).

## What it cannot protect against

- **It is not an anonymiser.** A report without findings does not mean a document is free of
  personal data. The visible text, images (including their EXIF and GPS metadata), embedded files,
  macro code and binary parts are not analysed. Formats evolve; applications add new metadata.
- **Bugs in the parsers.** A crafted file could trigger a bug in `zip`, `quick-xml`, `flate2` or
  `zlib-rs`. They are maintained, memory-safe Rust crates, kept current through Dependabot and
  `cargo deny`; the project itself forbids `unsafe` code. Inspect files from untrusted sources on a
  copy, in a sandbox if it matters.
- **The operating system's file dialogs and the WebView** (WebView2, WKWebView, WebKitGTK) are
  outside this project; keep the system updated.
- **Reports contain the metadata they describe.** Author names, paths and comment authors appear in
  exported reports. Treat a report like the document it describes.

## Reporting a vulnerability

Please report security issues privately through
[GitHub private vulnerability reporting](https://github.com/jahau/document-privacy-studio/security/advisories/new)
rather than in a public issue. Include the version or commit and, if possible, a synthetic file
that reproduces the problem (please do not send real documents). You should get a first answer
within a week.

Of particular interest: any write to an inspected document, any network request, any code
execution or parsing of macro or object contents, limits that do not hold, entity expansion, and
document values that can inject markup into the UI or a report.
