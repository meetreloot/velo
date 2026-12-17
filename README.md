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
  <a href="https://github.com/meetreloot/velo/releases/latest"><strong>Download</strong></a> ·
  <a href="DOCS.md">Extension guide</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://github.com/meetreloot/velo/issues">Report an issue</a>
</p>

## Features

- **Taskbar & desktop** — adjust icon alignment, grouping, clock seconds, transparency, and more.
- **File Explorer** — show file extensions, change the start folder, or switch to compact view.
- **Window layouts** — pin, center, and tile windows. Save a layout snapshot and restore it across sessions.
- **Extensions** — import `.velo` profiles or run sandboxed WebAssembly modules. Signed packages show their key status, you can pin and revoke trusted keys, and unsigned packages ask for a risk confirmation before they run.
- **Undo changes** — filter modified settings and restore their original values individually or all at once.

## Get started

Choose a package from the [latest release](https://github.com/meetreloot/velo/releases/latest):

| Package | How to use it |
| --- | --- |
| **Setup x64** | Run the installer for your Windows account. |
| **Portable x64** | Extract the ZIP to a writable folder and run `velo.exe`. Keep `portable.flag` beside it. |

Both editions require the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

> **Before uninstalling:** Windows settings persist after Velo closes. To undo them, use **Restore all** before removing Velo or its data folder.

## Extensions

Try the [Focus profile](examples/focus.velo) to hide the taskbar automatically, simplify its buttons, and switch to a dark theme. Import it under **Extensions → Profile** and choose which changes to apply.

Velo uses its own package format. Windhawk mods are not compatible. Build yours with the Bun-based CLI in [`cli`](cli) (`velo init → build → sign → pack`) — see the [extension guide](DOCS.md) and the [changelog](CHANGELOG.md) for what shipped in 0.2.1.
