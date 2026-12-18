//! Read-only access to the ZIP container, with limits.
//!
//! Nothing is ever extracted to disk: entry names are only used as lookup keys
//! inside the archive. Names that would be unsafe to extract (absolute paths,
//! `..` segments, drive letters, backslashes, control characters) are reported
//! and never read. Only XML parts are decompressed, one at a time, into memory,
//! within per-part, total and compression-ratio limits that are checked both
//! against the sizes the archive declares and against the bytes actually
//! produced.

use std::collections::HashMap;
use std::io::{Read, Seek};

use zip::ZipArchive;
use zip::result::ZipError;

use crate::limits::Limits;
use crate::xml::XmlError;

/// Metadata of one archive entry, from the central directory.
#[derive(Debug, Clone)]
pub struct EntryInfo {
    pub name: String,
    pub compressed_size: u64,
    pub size: u64,
    pub is_dir: bool,
    pub encrypted: bool,
    /// Set when the name is unsafe or unusual; such entries are never read.
    pub name_problem: Option<&'static str>,
}

/// The archive could not be opened at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchiveError {
    Malformed(String),
    TooManyEntries { count: usize, limit: usize },
}

impl std::fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArchiveError::Malformed(detail) => write!(f, "the ZIP archive is malformed: {detail}"),
            ArchiveError::TooManyEntries { count, limit } => write!(
                f,
                "the ZIP archive lists {count} entries, more than the limit of {limit}"
            ),
        }
    }
}

/// One part could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartError {
    Missing,
    UnsafeName(&'static str),
    Ambiguous,
    Encrypted,
    TooLarge { size: u64, limit: u64 },
    TotalLimit { limit: u64 },
    Ratio { ratio: u64, limit: u64 },
    Corrupt(String),
    Xml(XmlError),
}

impl std::fmt::Display for PartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PartError::Missing => write!(f, "the part is missing"),
            PartError::UnsafeName(why) => write!(f, "the part name is unsafe ({why})"),
            PartError::Ambiguous => write!(f, "the archive contains the part name more than once"),
            PartError::Encrypted => write!(f, "the part is encrypted"),
            PartError::TooLarge { size, limit } => write!(
                f,
                "the part is {size} bytes uncompressed, more than the limit of {limit} bytes"
            ),
            PartError::TotalLimit { limit } => write!(
                f,
                "reading the part would exceed the limit of {limit} decompressed bytes per inspection"
            ),
            PartError::Ratio { ratio, limit } => write!(
                f,
                "the part has a compression ratio of {ratio}:1, more than the limit of {limit}:1"
            ),
            PartError::Corrupt(detail) => write!(f, "the part could not be decompressed: {detail}"),
            PartError::Xml(e) => write!(f, "{e}"),
        }
    }
}

impl From<XmlError> for PartError {
    fn from(e: XmlError) -> Self {
        PartError::Xml(e)
    }
}

pub struct Archive<R: Read + Seek> {
    zip: ZipArchive<R>,
    entries: Vec<EntryInfo>,
    /// Lower-case name to entry index. Part names are case-insensitive in OPC.
    index: HashMap<String, usize>,
    duplicates: Vec<String>,
    limits: Limits,
    total_read: u64,
}

impl<R: Read + Seek> Archive<R> {
    pub fn open(reader: R, limits: &Limits) -> Result<Self, ArchiveError> {
        let mut zip =
            ZipArchive::new(reader).map_err(|e| ArchiveError::Malformed(zip_error(&e)))?;
        if zip.len() > limits.max_entries {
            return Err(ArchiveError::TooManyEntries {
                count: zip.len(),
                limit: limits.max_entries,
            });
        }
        let mut entries = Vec::with_capacity(zip.len());
        let mut index = HashMap::new();
        let mut duplicates = Vec::new();
        for i in 0..zip.len() {
            let file = zip
                .by_index_raw(i)
                .map_err(|e| ArchiveError::Malformed(zip_error(&e)))?;
            let raw = file.name_raw().to_vec();
            let (name, mut problem) = match std::str::from_utf8(&raw) {
                Ok(s) => (s.to_owned(), None),
                Err(_) => (
                    String::from_utf8_lossy(&raw).into_owned(),
                    Some("the name is not valid UTF-8"),
                ),
            };
            if problem.is_none() {
                problem = name_problem(&name, limits);
            }
            let info = EntryInfo {
                name: crate::text::clean_value(&name, limits.max_entry_name_bytes),
                compressed_size: file.compressed_size(),
                size: file.size(),
                is_dir: file.is_dir(),
                encrypted: file.encrypted(),
                name_problem: problem,
            };
            drop(file);
            let key = name.to_ascii_lowercase();
            if index.insert(key, i).is_some() {
                duplicates.push(info.name.clone());
            }
            entries.push(info);
        }
        Ok(Archive {
            zip,
            entries,
            index,
            duplicates,
            limits: *limits,
            total_read: 0,
        })
    }

    pub fn entries(&self) -> &[EntryInfo] {
        &self.entries
    }

    /// Entry names that occur more than once (compared case-insensitively).
    pub fn duplicates(&self) -> &[String] {
        &self.duplicates
    }

    /// Looks up an entry by part name (with or without a leading `/`), case-insensitively.
    pub fn entry(&self, name: &str) -> Option<&EntryInfo> {
        self.lookup(name).map(|i| &self.entries[i])
    }

    pub fn contains(&self, name: &str) -> bool {
        self.lookup(name).is_some()
    }

    fn lookup(&self, name: &str) -> Option<usize> {
        let name = name.strip_prefix('/').unwrap_or(name);
        self.index.get(&name.to_ascii_lowercase()).copied()
    }

    /// Decompresses one part into memory, within the limits.
    pub fn read(&mut self, name: &str) -> Result<Vec<u8>, PartError> {
        let idx = self.lookup(name).ok_or(PartError::Missing)?;
        let info = &self.entries[idx];
        if let Some(problem) = info.name_problem {
            return Err(PartError::UnsafeName(problem));
        }
        let lower = info.name.to_ascii_lowercase();
        if self
            .duplicates
            .iter()
            .any(|d| d.to_ascii_lowercase() == lower)
        {
            return Err(PartError::Ambiguous);
        }
        if info.encrypted {
            return Err(PartError::Encrypted);
        }
        let limits = self.limits;
        // Checks against the declared sizes, before decompressing anything.
        if info.size > limits.max_part_bytes {
            return Err(PartError::TooLarge {
                size: info.size,
                limit: limits.max_part_bytes,
            });
        }
        if self.total_read.saturating_add(info.size) > limits.max_total_bytes {
            return Err(PartError::TotalLimit {
                limit: limits.max_total_bytes,
            });
        }
        check_ratio(info.size, info.compressed_size, &limits)?;

        let compressed = info.compressed_size;
        let mut file = self
            .zip
            .by_index(idx)
            .map_err(|e| PartError::Corrupt(zip_error(&e)))?;
        // Never trust the declared size: read at most one byte more than allowed.
        let allowed = limits
            .max_part_bytes
            .min(limits.max_total_bytes - self.total_read);
        let mut buf = Vec::with_capacity(usize::try_from(info.size.min(1 << 20)).unwrap_or(0));
        (&mut file)
            .take(allowed + 1)
            .read_to_end(&mut buf)
            .map_err(|e| PartError::Corrupt(e.to_string()))?;
        drop(file);
        let actual = buf.len() as u64;
        self.total_read += actual.min(allowed);
        if actual > allowed {
            return Err(if allowed < limits.max_part_bytes {
                PartError::TotalLimit {
                    limit: limits.max_total_bytes,
                }
            } else {
                PartError::TooLarge {
                    size: actual,
                    limit: limits.max_part_bytes,
                }
            });
        }
        check_ratio(actual, compressed, &limits)?;
        Ok(buf)
    }
}

fn check_ratio(size: u64, compressed: u64, limits: &Limits) -> Result<(), PartError> {
    if size >= limits.ratio_check_min_bytes {
        let ratio = size / compressed.max(1);
        if ratio > limits.max_compression_ratio {
            return Err(PartError::Ratio {
                ratio,
                limit: limits.max_compression_ratio,
            });
        }
    }
    Ok(())
}

fn zip_error(e: &ZipError) -> String {
    e.to_string()
}

/// Returns why an entry name is unsafe or unusual, if it is.
pub fn name_problem(name: &str, limits: &Limits) -> Option<&'static str> {
    if name.is_empty() {
        return Some("the name is empty");
    }
    if name.len() > limits.max_entry_name_bytes {
        return Some("the name is too long");
    }
    if name.chars().any(|c| c.is_control()) {
        return Some("the name contains control characters");
    }
    if name.contains('\\') {
        return Some("the name contains a backslash");
    }
    if name.starts_with('/') {
        return Some("the name is an absolute path");
    }
    let bytes = name.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Some("the name starts with a drive letter");
    }
    if name.split('/').any(|seg| seg == "..") {
        return Some("the name contains a `..` segment (path traversal)");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsafe_names_are_detected() {
        let l = Limits::default();
        assert_eq!(name_problem("word/document.xml", &l), None);
        assert_eq!(name_problem("[Content_Types].xml", &l), None);
        assert!(name_problem("../evil.xml", &l).is_some());
        assert!(name_problem("word/../../evil.xml", &l).is_some());
        assert!(name_problem("/etc/passwd", &l).is_some());
        assert!(name_problem("C:/Windows/evil.dll", &l).is_some());
        assert!(name_problem("word\\..\\evil.xml", &l).is_some());
        assert!(name_problem("a\u{0}b", &l).is_some());
        assert!(name_problem("", &l).is_some());
        assert!(name_problem(&"a".repeat(2000), &l).is_some());
        // ".." inside a segment is an ordinary name.
        assert_eq!(name_problem("word/a..b.xml", &l), None);
    }

    #[test]
    fn ratio_check_applies_above_the_minimum_size() {
        let l = Limits::default();
        assert!(check_ratio(1000, 1, &l).is_ok());
        assert!(check_ratio(10 << 20, 1 << 20, &l).is_ok());
        assert!(matches!(
            check_ratio(300 << 20, 1 << 20, &l),
            Err(PartError::Ratio { ratio: 300, .. })
        ));
    }
}
