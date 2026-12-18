import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { announcement, checkSummary, findingHeadline, formatBytes, groupFindings, shortHash } from "../src/model";
import type { Report } from "../src/types";

function example(name: string): Report {
  return JSON.parse(readFileSync(new URL(`../examples/reports/${name}.json`, import.meta.url), "utf8")) as Report;
}

describe("formatBytes", () => {
  it("uses binary units", () => {
    expect(formatBytes(0)).toBe("0 bytes");
    expect(formatBytes(1023)).toBe("1023 bytes");
    expect(formatBytes(1536)).toBe("1.5 KiB");
    expect(formatBytes(5 * 1024 * 1024)).toBe("5.0 MiB");
  });
});

describe("checkSummary", () => {
  it("distinguishes nothing found from not inspected", () => {
    expect(checkSummary({ id: "comments", label: "Comments", status: "inspected", findings: 0 })).toBe("Nothing found");
    expect(checkSummary({ id: "comments", label: "Comments", status: "inspected", findings: 1 })).toBe("1 finding");
    expect(checkSummary({ id: "comments", label: "Comments", status: "partial", findings: 2 })).toBe(
      "2 findings (partly inspected)",
    );
    expect(checkSummary({ id: "comments", label: "Comments", status: "not_inspected", findings: 0 })).toBe(
      "Not inspected",
    );
  });
});

describe("example reports", () => {
  it("groups findings by check in report order", () => {
    const report = example("demo.docx");
    const groups = groupFindings(report);
    const order = report.checks.map((c) => c.id);
    const indexes = groups.map((g) => order.indexOf(g.check.id));
    expect(indexes).toEqual([...indexes].sort((a, b) => a - b));
    expect(groups.reduce((n, g) => n + g.findings.length, 0)).toBe(report.findings.length);
  });

  it("shows values or counts as headlines", () => {
    const report = example("demo.docx");
    const creator = report.findings.find((f) => f.id === "ooxml.core.creator");
    expect(creator && findingHeadline(creator)).toBe("Ada Lovelace");
    const comments = report.findings.find((f) => f.id === "ooxml.comments");
    expect(comments && findingHeadline(comments)).toBe("2 instances");
  });

  it("announces the result", () => {
    expect(announcement(example("demo.odt"))).toMatch(/^Inspected demo\.odt: Complete: every check ran, \d+ findings\.$/);
  });
});

describe("shortHash", () => {
  it("shortens a SHA-256", () => {
    expect(shortHash("a".repeat(64))).toBe(`${"a".repeat(12)}…${"a".repeat(6)}`);
    expect(shortHash(undefined)).toBe("not available");
  });
});
