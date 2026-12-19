# Contributing

Thanks for helping. Issues and pull requests are welcome; for anything larger than a small fix,
please open an issue first to agree on the approach.

## Ground rules

- **Documents are read-only, always.** No code path may write to, rename or re-save an inspected
  document. Sanitised copies are a planned feature (see the README) and will only come with
  round-trip compatibility tests; do not add them piecemeal.
- **Never execute or parse active content.** Macros, scripts, ActiveX and embedded objects are
  detected by presence only. Do not decompress or decode their bytes.
- **No network access**, in the core or the app. Do not add Tauri plugins that grant the webview
  file system, shell, HTTP or updater access; file dialogs stay on the Rust side.
- **Untrusted values.** New values go through `Collector::value`/`listed`/`counted`, which clean
  them. In the UI, use `textContent` and DOM nodes only.
- **Findings are neutral.** A new rule gets an entry in
  [`crates/core/src/rules.rs`](crates/core/src/rules.rs) with an explanation that says what the
  item is, where it usually comes from and why it can matter, without rating severity or telling the
  reader what to do. Document it in [docs/finding-schema.md](docs/finding-schema.md) (a test
  checks this).
- **Mark what is not inspected.** If a check cannot run completely, record a note
  (`partial`) or a skip (`not_inspected`) instead of silently returning nothing.
- **Keep the layers apart.** `crates/core` has no UI dependency; `src-tauri` only wires dialogs,
  events and state; the TypeScript UI only presents.

## Development

Requires Rust 1.92 or newer and Node.js 22.12 or newer; on Linux also the
[Tauri system dependencies](https://tauri.app/start/prerequisites/) (WebKitGTK 4.1).

```console
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings      # core, fixtures, CLI
cargo test --locked
npm ci
npm run typecheck && npm run lint && npm test
npx tauri dev                                            # run the app
npx tauri build --no-bundle                              # build the app binary
cargo clippy --locked -p document-privacy-studio --all-targets -- -D warnings   # after a frontend build
```

Test documents are built in code by [`crates/fixtures`](crates/fixtures/src/lib.rs). Never add real
documents to the repository or to issues. After changing the fixtures or the report output, run
`UPDATE_EXAMPLES=1 cargo test -p document-privacy-core --test examples` to regenerate
`examples/documents/` and `examples/reports/`, and review the diff.

If you change dependencies, run `cargo deny check` and `npm run licenses`, and update
[docs/license-review.md](docs/license-review.md).

## Release builds

CI builds the CLI and the desktop bundles on every run and packages them, with `SHA256SUMS`, as
the `release-archives` artifact (`scripts/package-release.sh`). To build the bundles locally the
way CI does, generate the licence notices first (needs `cargo install --locked cargo-about
--version 0.9.3 --features cli`):

```console
npm ci
bash scripts/third-party-notices.sh target/notices
npx tauri build --config src-tauri/tauri.release.conf.json
```

## Changes to the report

Follow [docs/finding-schema.md](docs/finding-schema.md): minor schema versions only add optional
properties, enum values and rule ids; anything else is a new major version and a new schema file.
Update `schemas/`, `src/types.ts` and the CHANGELOG together.

## Commits and pull requests

Small, focused commits with a conventional prefix (`feat:`, `fix:`, `docs:`, `test:`, `build:`,
`ci:`). Update `CHANGELOG.md` under `[Unreleased]`. CI must pass on Linux, Windows and macOS.

Please report security issues privately; see [SECURITY.md](SECURITY.md).

By contributing you agree that your contribution is licensed under the [MIT licence](LICENSE).
