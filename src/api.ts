// The only bridge to the Rust side: three app commands and four events.
// The webview gets no file system, shell, HTTP or dialog permissions; file
// dialogs are shown by the Rust side.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ExportFormat, Report } from "./types";

/** Shows the open dialog and inspects the chosen file. `null` when cancelled. */
export function openDocument(): Promise<Report | null> {
  return invoke<Report | null>("open_document");
}

/** The report of the last inspection (for example a file given on the command line). */
export function currentReport(): Promise<Report | null> {
  return invoke<Report | null>("current_report");
}

/** Shows the save dialog and writes the report. Resolves to the saved file name, or `null` when cancelled. */
export function saveReport(format: ExportFormat): Promise<string | null> {
  return invoke<string | null>("save_report", { format });
}

export interface Handlers {
  started: (fileName: string) => void;
  finished: (report: Report) => void;
  failed: (message: string) => void;
  dragging: (active: boolean) => void;
}

/** Subscribes to inspections started by dropping a file on the window. */
export async function subscribe(handlers: Handlers): Promise<UnlistenFn> {
  const unlisten = await Promise.all([
    listen<string>("inspection-started", (e) => handlers.started(e.payload)),
    listen<Report>("inspection-finished", (e) => handlers.finished(e.payload)),
    listen<string>("inspection-failed", (e) => handlers.failed(e.payload)),
    listen<boolean>("drag-state", (e) => handlers.dragging(e.payload)),
  ]);
  return () => unlisten.forEach((u) => u());
}
