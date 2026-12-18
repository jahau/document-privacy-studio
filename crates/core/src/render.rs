//! Report output: JSON, Markdown and a self-contained HTML page.
//!
//! All three are deterministic for the same input. Values were already cleaned
//! (control and bidirectional characters made visible, length limited) when the
//! findings were created; here they are additionally escaped for the target
//! format. The HTML page contains no scripts, loads nothing and carries a
//! restrictive Content-Security-Policy.

use crate::report::{Check, CheckStatus, Finding, Report, ReportStatus};

/// Pretty-printed JSON, following `schemas/inspection-report-v1.schema.json`.
pub fn to_json(report: &Report) -> String {
    let mut s =
        serde_json::to_string_pretty(report).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"));
    s.push('\n');
    s
}

const DISCLAIMER: &str = "This report lists metadata and structures that Document Privacy Studio recognises. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed, and formats change. Review the document itself before sharing it.";

fn status_text(status: ReportStatus) -> &'static str {
    match status {
        ReportStatus::Complete => "Complete: every check ran",
        ReportStatus::Partial => "Partial: some checks did not run completely",
        ReportStatus::Unsupported => "Unsupported: nothing was inspected",
        ReportStatus::Failed => "Failed: the file could not be inspected",
    }
}

fn check_status_text(status: CheckStatus) -> &'static str {
    match status {
        CheckStatus::Inspected => "Inspected",
        CheckStatus::Partial => "Partly inspected",
        CheckStatus::NotInspected => "Not inspected",
    }
}

fn findings_of<'a>(report: &'a Report, check: &'a Check) -> impl Iterator<Item = &'a Finding> {
    report.findings.iter().filter(move |f| f.check == check.id)
}

/// Markdown report.
pub fn to_markdown(report: &Report) -> String {
    let mut out = String::new();
    let d = &report.document;
    out.push_str(&format!("# Privacy inspection: {}\n\n", md(&d.file_name)));
    out.push_str(&format!("- **Format:** {}\n", md(&d.format_label)));
    out.push_str(&format!("- **Size:** {} bytes\n", d.size_bytes));
    if let Some(h) = &d.sha256 {
        out.push_str(&format!("- **SHA-256:** `{h}`\n"));
    }
    out.push_str(&format!("- **Status:** {}\n", status_text(report.status)));
    if let Some(detail) = &report.status_detail {
        out.push_str(&format!("- **Detail:** {}\n", md(detail)));
    }
    out.push_str(&format!(
        "- **Tool:** {} {} (report schema {})\n\n",
        report.tool.name, report.tool.version, report.schema_version
    ));
    out.push_str(&format!("> {DISCLAIMER}\n\n"));

    out.push_str("## Checks\n\n| Check | Status | Findings |\n| --- | --- | --- |\n");
    for check in &report.checks {
        out.push_str(&format!(
            "| {} | {} | {} |\n",
            check.label,
            check_status_text(check.status),
            check.findings
        ));
    }
    out.push('\n');
    for check in &report.checks {
        let findings: Vec<&Finding> = findings_of(report, check).collect();
        if findings.is_empty() && check.notes.is_empty() {
            continue;
        }
        out.push_str(&format!("## {}\n\n", check.label));
        for note in &check.notes {
            out.push_str(&format!("*Note:* {}\n\n", md(note)));
        }
        for f in findings {
            out.push_str(&format!("### {}\n\n", f.title));
            if let Some(v) = &f.value {
                out.push_str(&format!("**Value:** {}\n\n", md(v)));
            }
            if let Some(n) = f.count {
                out.push_str(&format!("**Count:** {n}\n\n"));
            }
            for i in &f.items {
                out.push_str(&format!("- {}: {}\n", md(&i.label), md(&i.value)));
            }
            if f.items_truncated {
                out.push_str("- …more entries not listed\n");
            }
            if !f.items.is_empty() {
                out.push('\n');
            }
            out.push_str(&format!("{}\n\n", f.explanation));
            if !f.locations.is_empty() {
                let locs: Vec<String> = f
                    .locations
                    .iter()
                    .map(|l| format!("`{}`", code(l)))
                    .collect();
                out.push_str(&format!(
                    "Rule `{}` · found in {}\n\n",
                    f.id,
                    locs.join(", ")
                ));
            } else {
                out.push_str(&format!("Rule `{}`\n\n", f.id));
            }
        }
    }
    out.push_str("## Not inspected by this version\n\n");
    for n in &report.not_inspected {
        out.push_str(&format!("- {}\n", n.description));
    }
    out
}

/// Escapes Markdown punctuation so values render literally.
fn md(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            // Values never start a line, so list and heading markers need no escaping;
            // `(` after an escaped `]` cannot form a link.
            '\\' | '`' | '*' | '_' | '[' | ']' | '#' | '|' | '<' | '>' | '~' | '&' => {
                out.push('\\');
                out.push(ch);
            }
            '\n' | '\r' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

/// Inline code cannot contain backticks.
fn code(s: &str) -> String {
    s.replace('`', "'")
}

/// Self-contained HTML report.
pub fn to_html(report: &Report) -> String {
    let d = &report.document;
    let mut body = String::new();
    body.push_str(&format!(
        "<h1>Privacy inspection: {}</h1>\n",
        esc(&d.file_name)
    ));
    body.push_str("<dl class=\"meta\">\n");
    body.push_str(&format!(
        "<dt>Format</dt><dd>{}</dd>\n",
        esc(&d.format_label)
    ));
    body.push_str(&format!("<dt>Size</dt><dd>{} bytes</dd>\n", d.size_bytes));
    if let Some(h) = &d.sha256 {
        body.push_str(&format!(
            "<dt>SHA-256</dt><dd><code>{}</code></dd>\n",
            esc(h)
        ));
    }
    body.push_str(&format!(
        "<dt>Status</dt><dd class=\"status-{}\">{}</dd>\n",
        status_class(report.status),
        status_text(report.status)
    ));
    if let Some(detail) = &report.status_detail {
        body.push_str(&format!("<dt>Detail</dt><dd>{}</dd>\n", esc(detail)));
    }
    body.push_str(&format!(
        "<dt>Tool</dt><dd>{} {} (report schema {})</dd>\n</dl>\n",
        esc(report.tool.name),
        esc(report.tool.version),
        esc(report.schema_version)
    ));
    body.push_str(&format!(
        "<p class=\"disclaimer\">{}</p>\n",
        esc(DISCLAIMER)
    ));

    body.push_str("<h2>Checks</h2>\n<table>\n<thead><tr><th scope=\"col\">Check</th><th scope=\"col\">Status</th><th scope=\"col\">Findings</th></tr></thead>\n<tbody>\n");
    for check in &report.checks {
        body.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            esc(check.label),
            check_status_text(check.status),
            check.findings
        ));
    }
    body.push_str("</tbody>\n</table>\n");

    for check in &report.checks {
        let findings: Vec<&Finding> = findings_of(report, check).collect();
        if findings.is_empty() && check.notes.is_empty() {
            continue;
        }
        body.push_str(&format!("<section>\n<h2>{}</h2>\n", esc(check.label)));
        for note in &check.notes {
            body.push_str(&format!("<p class=\"note\">Note: {}</p>\n", esc(note)));
        }
        for f in findings {
            body.push_str("<article>\n");
            body.push_str(&format!("<h3>{}</h3>\n", esc(f.title)));
            if let Some(v) = &f.value {
                body.push_str(&format!(
                    "<p class=\"value\"><span>Value:</span> {}</p>\n",
                    esc(v)
                ));
            }
            if let Some(n) = f.count {
                body.push_str(&format!("<p class=\"value\"><span>Count:</span> {n}</p>\n"));
            }
            if !f.items.is_empty() {
                body.push_str("<ul>\n");
                for i in &f.items {
                    body.push_str(&format!(
                        "<li><span>{}</span>: {}</li>\n",
                        esc(&i.label),
                        esc(&i.value)
                    ));
                }
                if f.items_truncated {
                    body.push_str("<li>…more entries not listed</li>\n");
                }
                body.push_str("</ul>\n");
            }
            body.push_str(&format!("<p>{}</p>\n", esc(f.explanation)));
            let locs: Vec<String> = f
                .locations
                .iter()
                .map(|l| format!("<code>{}</code>", esc(l)))
                .collect();
            body.push_str(&format!(
                "<p class=\"rule\">Rule <code>{}</code>{}</p>\n",
                esc(f.id),
                if locs.is_empty() {
                    String::new()
                } else {
                    format!(" · found in {}", locs.join(", "))
                }
            ));
            body.push_str("</article>\n");
        }
        body.push_str("</section>\n");
    }
    body.push_str("<h2>Not inspected by this version</h2>\n<ul>\n");
    for n in &report.not_inspected {
        body.push_str(&format!("<li>{}</li>\n", esc(n.description)));
    }
    body.push_str("</ul>\n");

    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\">\n\
<meta name=\"referrer\" content=\"no-referrer\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<title>Privacy inspection: {}</title>\n<style>\n{}</style>\n</head>\n<body>\n<main>\n{}</main>\n</body>\n</html>\n",
        esc(&d.file_name),
        STYLE,
        body
    )
}

fn status_class(status: ReportStatus) -> &'static str {
    match status {
        ReportStatus::Complete => "complete",
        ReportStatus::Partial => "partial",
        ReportStatus::Unsupported => "unsupported",
        ReportStatus::Failed => "failed",
    }
}

const STYLE: &str = "body{font-family:system-ui,-apple-system,\"Segoe UI\",sans-serif;line-height:1.5;margin:0;color:#1b1f24;background:#fff}
main{max-width:52rem;margin:0 auto;padding:1.5rem}
h1{font-size:1.5rem;overflow-wrap:anywhere}h2{font-size:1.2rem;margin-top:2rem;border-bottom:1px solid #d0d7de}h3{font-size:1rem;margin:0 0 .25rem}
dl.meta{display:grid;grid-template-columns:max-content 1fr;gap:.25rem 1rem}dt{font-weight:600}dd{margin:0;overflow-wrap:anywhere}
.disclaimer{background:#f6f8fa;border-left:4px solid #57606a;padding:.75rem 1rem}
table{border-collapse:collapse;width:100%}th,td{text-align:left;padding:.3rem .5rem;border-bottom:1px solid #d0d7de}
article{border:1px solid #d0d7de;border-radius:6px;padding:.75rem 1rem;margin:.75rem 0}
.value span,li span{font-weight:600}.rule,.note{color:#57606a;font-size:.9rem}li,p{overflow-wrap:anywhere}
code{font-family:ui-monospace,Consolas,monospace;font-size:.9em}
@media (prefers-color-scheme:dark){body{background:#0d1117;color:#e6edf3}.disclaimer{background:#161b22;border-color:#8b949e}h2,th,td,article{border-color:#30363d}.rule,.note{color:#8b949e}}
";

/// Escapes text for HTML element content and attribute values.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_escaping() {
        assert_eq!(
            esc("<script>\"x\"&'y'"),
            "&lt;script&gt;&quot;x&quot;&amp;&#39;y&#39;"
        );
    }

    #[test]
    fn markdown_escaping() {
        assert_eq!(
            md("[x](javascript:alert(1)) | *b*"),
            "\\[x\\](javascript:alert(1)) \\| \\*b\\*"
        );
        assert_eq!(md("<img src=x> &amp;"), "\\<img src=x\\> \\&amp;");
        assert_eq!(md("a\nb"), "a b");
    }
}
