<p align="center">
  <img src="https://i.postimg.cc/SsgGLQQj/image-b8c88b84.jpg" alt="Velo" width="100%">
</p>

<h1 align="center">Velo</h1>
<p align="center">Customize your Windows desktop without keeping another app running.</p>

<p align="center">
  <a href="https://github.com/meetreloot/velo/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/meetreloot/velo?style=flat-square&color=4cc2ff"></a>
  <a href="https://github.com/meetreloot/velo/actions/workflows/check.yml"><img alt="CI status" src="https://img.shields.io/github/actions/workflow/status/meetreloot/velo/check.yml?style=flat-square&label=CI"></a>
  <img alt="Windows 10 and 11 x64" src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D4?style=flat-square">
  <img alt="Built with Rust" src="https://img.shields.io/badge/Built_with-Rust-CE422B?style=flat-square&logo=rust&logoColor=white">
  <img alt="WebAssembly extensions" src="https://img.shields.io/badge/Extensions-WebAssembly-654FF0?style=flat-square&logo=webassembly&logoColor=white">
</p>

<p align="center">
  <a href="#installation"><strong>Install</strong></a> ·
  <a href="https://github.com/meetreloot/velo/releases/latest">Download</a> ·
  <a href="DOCS.md">Extension guide</a> ·
  <a href="#for-developers">Developer guide</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://github.com/meetreloot/velo/issues">Report an issue</a>
</p>

## Installation

**Requirements:** Windows 10 or 11 (x64) and the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) (preinstalled on most up-to-date systems).

1. Download a package from the [latest release](https://github.com/meetreloot/velo/releases/latest):

   | Package | How to use it |
   | --- | --- |
   | **Setup x64** (`Velo-<version>-Setup-x64.exe`) | Run the installer — it installs for your Windows account, no admin rights needed. |
   | **Portable x64** (`Velo-<version>-Portable-x64.zip`) | Extract the ZIP to a writable folder and run `velo.exe`. Keep `portable.flag` beside the executable — it switches Velo to portable mode. |

2. Launch Velo. Settings are stored in `%LOCALAPPDATA%\Velo` (or in `data` next to the executable in portable mode).
3. Optional: verify the download against the SHA-256 checksums listed in the release notes.

Velo does not run in the background: once you close it, it stops. Windows settings you applied stay in effect.

> **Before uninstalling:** Windows settings persist after Velo closes. To undo them, use **Restore all** before removing Velo or its data folder.

**CLI for extension developers** (optional): install [Bun](https://bun.sh), then

```sh
bun install -g @velo-cli-rust/cli
```

This registers the `velo` command (`init → build → sign → pack`). See the [extension guide](DOCS.md).

## Features

- **Taskbar & desktop** — adjust icon alignment, grouping, clock seconds, transparency, and more, with a schematic **desktop preview** of your changes.
- **App themes** — built-in Dark, Light and Midnight palettes plus your own themes with a live editor; export and import themes as JSON files.
- **File Explorer** — show file extensions, change the start folder, or switch to compact view.
- **Window layouts** — pin, center, and tile windows. Save a layout snapshot and restore it across sessions.
- **Extensions** — import `.velo` profiles or run sandboxed WebAssembly modules. Signed packages show their key status, you can pin and revoke trusted keys, and unsigned packages ask for a risk confirmation before they run.
- **Undo changes** — filter modified settings and restore their original values individually or all at once.

## Extensions

Try the [Focus profile](examples/focus.velo) to hide the taskbar automatically, simplify its buttons, and switch to a dark theme. Import it under **Extensions → Profile** and choose which changes to apply.

Velo uses its own package format. Windhawk mods are not compatible. Build yours with the Bun-based CLI in [`cli`](cli) (`velo init → build → sign → pack`) — see the [extension guide](DOCS.md) and the [changelog](CHANGELOG.md) for what shipped in 0.3.0.

## For developers

### Prerequisites

- **Rust** (stable, MSVC toolchain on Windows) — the app itself runs only on Windows, but the platform-independent logic (manifest validation, WASM runtime, geometry, preferences) builds and tests on any OS.
- **[Bun](https://bun.sh) ≥ 1.1** — the CLI in `cli/` is Bun-only, with zero dependencies. No npm tooling.
- **Node.js** — only for the UI smoke tests (`tests/ui.cjs`).
- **`wasm32-unknown-unknown` target** — for `velo build` and the CLI build tests: `rustup target add wasm32-unknown-unknown`.
- **Inno Setup 6** — only for building the installer locally; CI installs it automatically.

### Build and run

```sh
cargo build --release --locked   # optimized executable (size-optimized, LTO)
cargo run --release              # Windows only: launches the app
```

The UI is plain HTML/CSS/JS in [`ui`](ui), loaded by WebView2 (wry) — no bundler or frontend build step.

### Project structure

| Path | What it is |
| --- | --- |
| `src/main.rs`, `src/desktop.rs` | Entry point, window, WebView2 bridge, worker thread |
| `src/shell.rs` | Applying and undoing Windows shell settings (registry, taskbar) |
| `src/install.rs` | Package file acceptance and installation |
| `src/manifest.rs` | `.velo` manifest validation (mirrored by the CLI) |
| `src/packages.rs`, `src/trust.rs` | Package import/storage, Ed25519 signatures, trusted keys, risk acknowledgements |
| `src/runtime.rs` | Sandboxed wasmi runtime (fuel + memory limits, `velo.*` host API) |
| `src/layout.rs`, `src/geometry.rs` | Persistent window layouts, tiling math |
| `src/prefs.rs`, `src/log.rs`, `src/updates.rs` | Preferences, logging, update checks |
| `src/theme.rs` | App themes: built-in palettes, custom theme validation, CSS generation |
| `ui/` | Frontend: `index.html`, `app.js`, `style.css` |
| `cli/` | Bun CLI: `src/` (commands, keys, manifest, zip), `tests/` |
| `tests/ui.cjs` | Node smoke tests for the UI logic |
| `installer/` | Inno Setup script, `package.ps1` (builds Setup.exe + Portable.zip and smoke-tests both) |
| `examples/` | `focus` sources and the signed `focus.velo` package |

### Tests and lint

Run before opening a pull request:

```sh
cargo test --locked                                    # platform-independent Rust tests
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings     # on Windows also: --target x86_64-pc-windows-msvc
node --check ui/app.js && node tests/ui.cjs            # UI smoke tests
cd cli && bun test                                     # CLI tests (includes a real wasm build)
```

### CLI development

The CLI lives in [`cli`](cli) and has no dependencies — everything (ZIP, Ed25519, manifest validation) is implemented on Node/Bun built-ins. Run it from a checkout with `bun cli/src/index.ts <command>`, or `bun link` inside `cli/` to register `velo` globally. Signing keys are stored in `~/.velo-cli` (override with `VELO_CLI_HOME`).

Publishing to npm (maintainers): bump `version` in `cli/package.json`, then from `cli/` run `bun publish --access public`. The package is [`@velo-cli-rust/cli`](https://www.npmjs.com/package/@velo-cli-rust/cli).

### CI and releases

[`.github/workflows/check.yml`](.github/workflows/check.yml) runs on every push and PR:

- **Linux** — UI smoke tests + platform-independent Rust tests.
- **Bun** — CLI unit tests plus an end-to-end smoke (`init → build → keygen → sign → pack → verify`).
- **Windows** — fmt/clippy, tests, release build, then `installer/package.ps1` packages and smoke-tests both distributions.

Releases are published **manually**: run the workflow from the Actions tab on `main` (`workflow_dispatch`). The publish job uploads `Setup.exe` and `Portable.zip` with SHA-256 checksums to a `v<version>` release. Publishing the same version twice is blocked — bump `version` in `Cargo.toml` first. Optional Authenticode signing: set `VELO_SIGN_THUMBPRINT` to a certificate in the CurrentUser store when running `package.ps1`.

### Contributing

- All code, UI strings, comments and docs are in English.
- Keep changes covered by the existing test suites; add tests for new behavior.
- `cargo fmt`, `cargo clippy -D warnings` and the UI/CLI tests must pass.
- Security-sensitive areas (package validation, signatures, the WASM sandbox) deserve extra care — when in doubt, open an issue first.

## License

[MIT](LICENSE)