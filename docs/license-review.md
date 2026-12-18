# Dependency and licence review

Reviewed on 2026-12-18 for the initial implementation, from `Cargo.lock` with `cargo deny list`
and `cargo tree --workspace` (cargo-deny, all targets) and from `package-lock.json` with
[`scripts/check-npm-licenses.mjs`](../scripts/check-npm-licenses.mjs). The project is
MIT-licensed.

**Result:** every dependency is compatible with distributing this project under MIT. Almost all are
permissive (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, CC0, Unlicense). The only copyleft
licences are **MPL-2.0** (file-level, weak copyleft) for five Rust crates and a few npm build tools,
and **LGPL-2.1-or-later** offered as one of three alternatives by `r-efi`, which is never built for
the supported platforms. None of them affects the licence of this project's own code. Binary
releases, when they exist, must ship the third-party notices (see [Binary releases](#binary-releases)).

This is a project-level review, not legal advice.

## Tauri

| Component | Licence | Notes |
| --- | --- | --- |
| `tauri`, `tauri-build`, `tauri-runtime`, `tauri-runtime-wry`, `tauri-utils`, `tauri-codegen`, `tauri-macros`, `tauri-plugin` | Apache-2.0 OR MIT | Tauri 2.13. MIT chosen. |
| `tauri-plugin-dialog` 2.9 (and its dependency `tauri-plugin-fs`) | Apache-2.0 OR MIT | Native open and save dialogs, used from Rust only. The webview is granted no dialog or file system permission. |
| `wry`, `tao`, `muda` | Apache-2.0 OR MIT | Webview and windowing. |
| `@tauri-apps/api` 2.13 (npm, bundled into the UI) | Apache-2.0 OR MIT | The only npm package in the app bundle. |
| `@tauri-apps/cli` 2.13 (npm, build tool) | Apache-2.0 OR MIT | Not distributed. |
| System webview | – | WebView2 (Windows), WKWebView (macOS), WebKitGTK (Linux, LGPL-2.1, dynamically linked system library, not distributed with the app). |

`tauri` declares `reqwest` only for Android and iOS targets; it is not built into the desktop app.

## Rust: inspection engine and CLI

| Crate | Version | Licence | Use |
| --- | --- | --- | --- |
| `zip` | 9.10 | MIT | ZIP central directory and decompression (features: `deflate-flate2-zlib-rs` only). |
| `flate2`, `zlib-rs` | 1.1, 0.6 | MIT OR Apache-2.0; Zlib | Deflate decompression, pure Rust. |
| `quick-xml` | 0.42 | MIT | XML parsing; DTDs are rejected by this project. |
| `serde`, `serde_json` | 1 | MIT OR Apache-2.0 | Report model and JSON output. |
| `sha2` | 0.11 | MIT OR Apache-2.0 | SHA-256 of the inspected file. |

The CLI adds no dependencies. The fixtures crate (tests and demo generation only) uses `zip` for
writing.

## Rust: transitive dependencies

390 crates in the locked graph across all targets (including this project's four), most of them from Tauri and its platform
layers (GTK, WebKitGTK and soup bindings on Linux, `objc2-*` on macOS, `windows-*` and
`webview2-com` on Windows). By licence expression (a dual-licensed crate counts under each option):

| Licence | Count | Notes |
| --- | --- | --- |
| MIT | 358 | Permissive. |
| Apache-2.0 | 252 | Permissive; keep NOTICE files where present. |
| Zlib | 21 | Permissive (`zlib-rs`, `miniz_oxide`, `objc2-*`, `foldhash`, ...). |
| Unicode-3.0 | 19 | `icu_*`, `zerovec`, ... (via `url`/`idna`). Permissive. |
| BSD-3-Clause | 6 | `brotli`, `alloc-*`, `num_enum`. Permissive; keep the notice in binary distributions. |
| Unlicense | 6 | Always offered with MIT; MIT chosen. |
| Apache-2.0 WITH LLVM-exception | 4 | WASI/wasm crates only. |
| CC0-1.0, MIT-0 | 2 | `dunce`, `constant_time_eq`. Public-domain-like. |
| 0BSD | 1 | `adler2` (also MIT or Apache-2.0). |
| **MPL-2.0** | 5 | See below. |
| **LGPL-2.1-or-later** | 2 | `r-efi` 5 and 7, as `MIT OR Apache-2.0 OR LGPL-2.1-or-later`; only built for UEFI targets. MIT or Apache-2.0 chosen. |

### MPL-2.0 crates

| Crate | Where | Notes |
| --- | --- | --- |
| `selectors`, `cssparser`, `cssparser-macros`, `dtoa-short` | Build time only: `tauri-codegen` (proc macro) → `tauri-utils` → `dom_query`, used to process `index.html` while compiling. | Not linked into the app binary. |
| `option-ext` | Runtime: `tauri` → `dirs` → `dirs-sys`. | Linked, unmodified. |

MPL-2.0 is a file-level copyleft licence. Using unmodified MPL-2.0 crates in an MIT-licensed
program is permitted; the obligation is to keep the MPL-2.0 files under MPL-2.0 and, when
distributing binaries, to tell recipients where the source of those files can be obtained (it is
published on crates.io) and include the licence notice. No MPL-2.0 file is modified or copied into
this repository.

## npm

Runtime (bundled into the app): `@tauri-apps/api` only (Apache-2.0 OR MIT).

Development only (never distributed): 171 packages for TypeScript, Vite, Vitest, ESLint,
typescript-eslint, Ajv and the Tauri CLI. Licences: MIT 116, Apache-2.0 15, Apache-2.0 OR MIT 12,
MPL-2.0 12 (`lightningcss` and its platform packages, Vite's CSS tool), ISC 6, BSD-2-Clause 5,
BSD-3-Clause 3, BlueOak-1.0.0 2. `npm run licenses` fails on any licence outside the allow-list
and on MPL-2.0 in a runtime package.

## Enforcement

- [`deny.toml`](../deny.toml) allows exactly the Rust licences above and denies unknown registries
  and git sources. CI runs `cargo deny check advisories bans licenses sources`. On 2026-12-18 the
  check reported `advisories ok, bans ok, licenses ok, sources ok`.
- CI runs `npm run licenses` on `package-lock.json`.

## Binary releases

Release archives and installers include `LICENSE` and a `THIRD-PARTY-LICENSES.html` generated by
[`scripts/third-party-notices.sh`](../scripts/third-party-notices.sh) with cargo-about 0.9.3
([`about.toml`](../about.toml), [`about.hbs`](../about.hbs)) from `Cargo.lock`, for the three
release targets, without build-script and dev dependencies. The CLI archives get the notices of
the crates linked into `document-privacy-inspect`; the desktop bundles get those of the crates
linked into the app, the licence texts of `@tauri-apps/api` (read from `node_modules`) and the
statement that the MPL-2.0 crates (`option-ext` and the build-time `cssparser`/`selectors` crates,
which cargo-about cannot tell apart from linked ones) are used unmodified and that their source is
on crates.io. The accepted licences in `about.toml` match `deny.toml`. CI generates the notices
once and bundles them into the installers through
[`src-tauri/tauri.release.conf.json`](../src-tauri/tauri.release.conf.json). Builds are unsigned.

## CI-only tools (not distributed)

| Tool | Licence |
| --- | --- |
| `actions/checkout`, `actions/setup-node`, `actions/upload-artifact`, `actions/download-artifact` | MIT |
| `cargo-about` (installed with `cargo install --locked`) | MIT OR Apache-2.0 |
| `EmbarkStudios/cargo-deny-action` | MIT OR Apache-2.0 |

## Repository content

- Source code, tests, documentation and the app icon: original work under MIT.
- Demo documents (`examples/documents/`) and example reports: synthetic, generated in code by
  `crates/fixtures`. The people are historical figures (Ada Lovelace, Charles Babbage, Grace
  Hopper, Alan Turing, Katherine Johnson, Dorothy Vaughan, Mary Somerville) used as obviously
  fictional sample data; organisations, hosts and e-mail addresses use reserved `example` names.
