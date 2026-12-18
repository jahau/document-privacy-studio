// Pure presentation helpers (no DOM), covered by tests/model.test.ts.

import type { Check, CheckStatus, Finding, Report, ReportStatus } from "./types";

export const DISCLAIMER =
  "This inspection lists metadata and structures the app recognises. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed. Review the document itself before sharing it.";

export function statusLabel(status: ReportStatus): string {
  switch (status) {
    case "complete":
      return "Complete: every check ran";
    case "partial":
      return "Partial: some checks did not run completely";
    case "unsupported":
      return "Unsupported: nothing was inspected";
    case "failed":
      return "Failed: the file could not be inspected";
  }
}

export function checkStatusLabel(status: CheckStatus): string {
  switch (status) {
    case "inspected":
      return "Inspected";
    case "partial":
      return "Partly inspected";
    case "not_inspected":
      return "Not inspected";
  }
}

/** One line describing a check's result, e.g. "3 findings" or "Nothing found". */
export function checkSummary(check: Check): string {
  if (check.status === "not_inspected") {
    return "Not inspected";
  }
  const found =
    check.findings === 0 ? "Nothing found" : `${check.findings} ${check.findings === 1 ? "finding" : "findings"}`;
  return check.status === "partial" ? `${found} (partly inspected)` : found;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} bytes`;
  }
  const units = ["KiB", "MiB", "GiB"];
  let value = bytes;
  let unit = "bytes";
  for (const u of units) {
    if (value < 1024) {
      break;
    }
    value /= 1024;
    unit = u;
  }
  return `${value.toFixed(1)} ${unit}`;
}

/** Findings grouped by check, in the report's check order; checks without findings or notes are skipped. */
export function groupFindings(report: Report): { check: Check; findings: Finding[] }[] {
  return report.checks
    .map((check) => ({ check, findings: report.findings.filter((f) => f.check === check.id) }))
    .filter((g) => g.findings.length > 0 || (g.check.notes?.length ?? 0) > 0);
}

/** The headline for a finding: its value, its count, or nothing. */
export function findingHeadline(finding: Finding): string | undefined {
  if (finding.value !== undefined) {
    return finding.value;
  }
  if (finding.count !== undefined) {
    return finding.count === 1 ? "1 instance" : `${finding.count} instances`;
  }
  return undefined;
}

/** A short form of a SHA-256 for display; the full value stays available. */
export function shortHash(hash: string | undefined): string {
  if (!hash) {
    return "not available";
  }
  return `${hash.slice(0, 12)}…${hash.slice(-6)}`;
}

/** The number of findings summarised for screen readers after an inspection. */
export function announcement(report: Report): string {
  const n = report.findings.length;
  const what = n === 0 ? "no findings" : `${n} ${n === 1 ? "finding" : "findings"}`;
  return `Inspected ${report.document.file_name}: ${statusLabel(report.status)}, ${what}.`;
}
