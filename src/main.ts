import "./styles.css";
import { currentReport, openDocument, saveReport, subscribe } from "./api";
import { announcement } from "./model";
import type { ExportFormat, Report } from "./types";
import { renderReport } from "./view";

function byId<T extends HTMLElement>(id: string): T {
  const node = document.getElementById(id);
  if (!node) {
    throw new Error(`missing #${id}`);
  }
  return node as T;
}

const openButton = byId<HTMLButtonElement>("open");
const exportButtons = Array.from(document.querySelectorAll<HTMLButtonElement>("[data-export]"));
const content = byId<HTMLElement>("content");
const empty = byId<HTMLElement>("empty");
const status = byId<HTMLElement>("status");

let busy = false;

function setStatus(text: string, kind: "info" | "error" = "info"): void {
  status.textContent = text;
  status.className = `status ${kind}`;
}

function setBusy(value: boolean, text = ""): void {
  busy = value;
  openButton.disabled = value;
  document.body.classList.toggle("busy", value);
  if (value) {
    setStatus(text);
  }
}

function show(report: Report): void {
  empty.hidden = true;
  content.replaceChildren(renderReport(report));
  for (const b of exportButtons) {
    b.disabled = false;
  }
  setStatus(announcement(report));
  document.getElementById("report-title")?.focus();
}

function errorText(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : "Unexpected error.";
}

async function open(): Promise<void> {
  if (busy) {
    return;
  }
  setBusy(true, "Waiting for a file…");
  try {
    const report = await openDocument();
    if (report) {
      show(report);
    } else {
      setStatus("");
    }
  } catch (e) {
    setStatus(errorText(e), "error");
  } finally {
    setBusy(false);
  }
}

async function exportAs(format: ExportFormat): Promise<void> {
  try {
    const saved = await saveReport(format);
    if (saved) {
      setStatus(`Report saved as ${saved}.`);
    }
  } catch (e) {
    setStatus(errorText(e), "error");
  }
}

openButton.addEventListener("click", () => void open());
for (const button of exportButtons) {
  const format = button.dataset["export"] as ExportFormat;
  button.addEventListener("click", () => void exportAs(format));
}
document.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "o") {
    e.preventDefault();
    void open();
  }
});

void subscribe({
  started: (name) => setBusy(true, `Inspecting ${name}…`),
  finished: (report) => {
    setBusy(false);
    show(report);
  },
  failed: (message) => {
    setBusy(false);
    setStatus(message, "error");
  },
  dragging: (active) => document.body.classList.toggle("dragging", active),
});

void currentReport()
  .then((report) => {
    if (report) {
      show(report);
    }
  })
  .catch((e: unknown) => setStatus(errorText(e), "error"));
