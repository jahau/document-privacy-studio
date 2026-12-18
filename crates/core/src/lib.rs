//! Read-only inspection of privacy-relevant metadata in office documents.
//!
//! Supported: DOCX, XLSX and PPTX (including template and macro-enabled
//! variants) and ODT. The inspector never writes to the input, never extracts
//! files to disk, never executes or parses macros, scripts or embedded objects,
//! and does no network access. See `SECURITY.md` for the limits it enforces.
//!
//! ```no_run
//! use document_privacy_core::{inspect_path, render, Limits};
//!
//! let report = inspect_path(std::path::Path::new("example.docx"), &Limits::default());
//! println!("{}", render::to_markdown(&report));
//! ```

pub mod archive;
mod inspect;
pub mod limits;
mod odf;
mod ooxml;
pub mod render;
pub mod report;
pub mod rules;
pub mod text;
pub mod xml;

pub use inspect::{inspect_bytes, inspect_path};
pub use limits::Limits;
pub use report::Report;
