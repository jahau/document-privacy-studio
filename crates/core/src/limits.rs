//! Resource limits applied to every inspection.

use serde::Serialize;

const MIB: u64 = 1024 * 1024;

/// Bounds on the work one inspection may do. The defaults are generous for real
/// office documents and small enough to stop ZIP bombs and XML bombs; they are
/// documented in `SECURITY.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Limits {
    /// Largest input file that is opened at all.
    pub max_file_bytes: u64,
    /// Most entries the ZIP central directory may list.
    pub max_entries: usize,
    /// Longest entry name, in bytes.
    pub max_entry_name_bytes: usize,
    /// Largest uncompressed size of one part that is decompressed (XML parts only;
    /// binary parts such as images and embedded objects are never decompressed).
    pub max_part_bytes: u64,
    /// Total uncompressed bytes decompressed for one inspection.
    pub max_total_bytes: u64,
    /// Highest compression ratio (uncompressed / compressed) accepted for a part
    /// larger than `ratio_check_min_bytes`.
    pub max_compression_ratio: u64,
    /// Parts smaller than this are not subject to the ratio check.
    pub ratio_check_min_bytes: u64,
    /// Deepest XML element nesting.
    pub max_xml_depth: usize,
    /// Most XML events (start tags, end tags, text nodes) per part.
    pub max_xml_events: u64,
    /// Most parts of one kind (slides, headers, comment parts, ...) that are read.
    pub max_parts_per_kind: usize,
    /// Most example values listed in one finding; counts are always complete.
    pub max_items_per_finding: usize,
    /// Longest value shown in a report, in characters.
    pub max_value_chars: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_file_bytes: 1024 * MIB,
            max_entries: 20_000,
            max_entry_name_bytes: 1024,
            max_part_bytes: 128 * MIB,
            max_total_bytes: 512 * MIB,
            max_compression_ratio: 200,
            ratio_check_min_bytes: MIB,
            max_xml_depth: 256,
            max_xml_events: 20_000_000,
            max_parts_per_kind: 5_000,
            max_items_per_finding: 50,
            max_value_chars: 300,
        }
    }
}
