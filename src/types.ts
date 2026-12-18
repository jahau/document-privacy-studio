// TypeScript view of the inspection report (schema 1.0).
// Source of truth: crates/core/src/report.rs and schemas/inspection-report-v1.schema.json.

export type Format = "docx" | "xlsx" | "pptx" | "odt" | "unsupported" | "unknown";
export type ReportStatus = "complete" | "partial" | "unsupported" | "failed";
export type CheckStatus = "inspected" | "partial" | "not_inspected";
export type CheckId =
  | "people"
  | "properties"
  | "comments"
  | "tracked_changes"
  | "external_references"
  | "embedded_objects"
  | "macros"
  | "hidden_content"
  | "archive";

export interface Item {
  label: string;
  value: string;
}

export interface Finding {
  id: string;
  check: CheckId;
  title: string;
  explanation: string;
  value?: string;
  count?: number;
  items?: Item[];
  items_truncated?: boolean;
  locations: string[];
}

export interface Check {
  id: CheckId;
  label: string;
  status: CheckStatus;
  findings: number;
  notes?: string[];
}

export interface DocumentInfo {
  file_name: string;
  size_bytes: number;
  sha256?: string;
  format: Format;
  format_label: string;
}

export interface NotInspected {
  id: string;
  description: string;
}

export interface Report {
  $schema: string;
  schema_version: string;
  tool: { name: string; version: string };
  document: DocumentInfo;
  status: ReportStatus;
  status_detail?: string;
  checks: Check[];
  findings: Finding[];
  not_inspected: NotInspected[];
}

export type ExportFormat = "json" | "html" | "markdown";
