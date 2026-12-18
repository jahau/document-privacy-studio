// DOM rendering. Every value from a document is set with textContent; no HTML
// is ever parsed from report data (enforced by the lint configuration).

import {
  DISCLAIMER,
  checkStatusLabel,
  checkSummary,
  findingHeadline,
  formatBytes,
  groupFindings,
  shortHash,
  statusLabel,
} from "./model";
import type { Check, Finding, Report } from "./types";

type Child = Node | string | null | undefined | false;

/** Creates an element with attributes and children; strings become text nodes. */
export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attrs: Record<string, string> = {},
  ...children: Child[]
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attrs)) {
    node.setAttribute(name, value);
  }
  for (const child of children) {
    if (child === null || child === undefined || child === false) {
      continue;
    }
    node.append(typeof child === "string" ? document.createTextNode(child) : child);
  }
  return node;
}

function sectionId(check: Check): string {
  return `check-${check.id}`;
}

function summary(report: Report): HTMLElement {
  const d = report.document;
  const hash = el("dd", { title: d.sha256 ?? "" }, el("code", {}, shortHash(d.sha256)));
  return el(
    "section",
    { class: "summary", "aria-labelledby": "report-title" },
    el("h2", { id: "report-title", tabindex: "-1" }, d.file_name),
    el(
      "dl",
      {},
      el("dt", {}, "Format"),
      el("dd", {}, d.format_label),
      el("dt", {}, "Size"),
      el("dd", {}, formatBytes(d.size_bytes)),
      el("dt", {}, "SHA-256"),
      hash,
      el("dt", {}, "Status"),
      el("dd", {}, el("span", { class: `badge status-${report.status}` }, statusLabel(report.status))),
    ),
    report.status_detail ? el("p", { class: "detail" }, report.status_detail) : null,
    el("p", { class: "disclaimer" }, DISCLAIMER),
  );
}

function checkGrid(report: Report): HTMLElement {
  const list = el("ul", { class: "checks" });
  for (const check of report.checks) {
    const hasSection = check.findings > 0 || (check.notes?.length ?? 0) > 0;
    const label = el("span", { class: "check-label" }, check.label);
    const result = el("span", { class: "check-result" }, checkSummary(check));
    const body = hasSection
      ? el("a", { href: `#${sectionId(check)}` }, label, result)
      : el("div", {}, label, result);
    list.append(
      el(
        "li",
        {
          class: `check status-${check.status}${check.findings > 0 ? " has-findings" : ""}`,
          title: checkStatusLabel(check.status),
        },
        body,
      ),
    );
  }
  return el("section", { "aria-labelledby": "checks-title" }, el("h2", { id: "checks-title" }, "Checks"), list);
}

function findingCard(finding: Finding): HTMLElement {
  const headline = findingHeadline(finding);
  const items = finding.items ?? [];
  const list =
    items.length > 0
      ? el(
          "ul",
          { class: "items" },
          ...items.map((i) => el("li", {}, el("span", { class: "item-label" }, i.label), ": ", i.value)),
          finding.items_truncated ? el("li", { class: "muted" }, "More entries are not listed.") : null,
        )
      : null;
  const where = finding.locations.length > 0 ? `Found in ${finding.locations.join(", ")}` : "";
  return el(
    "article",
    { class: "finding" },
    el("h4", {}, finding.title),
    headline !== undefined ? el("p", { class: "headline" }, headline) : null,
    list,
    el("p", { class: "explanation" }, finding.explanation),
    el("p", { class: "meta" }, el("code", {}, finding.id), where ? ` · ${where}` : ""),
  );
}

function findingSections(report: Report): HTMLElement {
  const container = el("div", { class: "groups" });
  const groups = groupFindings(report);
  if (groups.length === 0 && report.status === "complete") {
    container.append(
      el("p", { class: "empty-result" }, "None of the checks found anything. See the list of what is not inspected below."),
    );
  }
  for (const { check, findings } of groups) {
    container.append(
      el(
        "section",
        { id: sectionId(check), class: "group", "aria-labelledby": `${sectionId(check)}-title` },
        el("h3", { id: `${sectionId(check)}-title` }, check.label),
        ...(check.notes ?? []).map((n) => el("p", { class: "note" }, n)),
        ...findings.map(findingCard),
      ),
    );
  }
  return container;
}

function notInspected(report: Report): HTMLElement {
  return el(
    "details",
    { class: "not-inspected" },
    el("summary", {}, "Not inspected by this version"),
    el("ul", {}, ...report.not_inspected.map((n) => el("li", {}, n.description))),
  );
}

/** Builds the complete report view. */
export function renderReport(report: Report): HTMLElement {
  return el(
    "div",
    { class: "report" },
    summary(report),
    report.status === "complete" || report.status === "partial" ? checkGrid(report) : null,
    findingSections(report),
    notInspected(report),
  );
}
