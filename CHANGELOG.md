# Changelog

## [0.2.1] - 2026-12-17

### Added

- **Package signatures (Ed25519).** Packages can carry a `signature.json`
  (up to 4 KiB) signing every other entry with the `velo-package-v1` scheme:
  SHA-256 over the domain prefix plus each entry's name and content digest,
  sorted by name. Velo verifies it on every load and shows a badge on the
  card: *Signed · trusted key*, *Signed · key not trusted yet*, or
  *Signature check failed · blocked*.
- **Trusted key pinning.** A "Trust this key" button pins the signing key
  after a confirmation; pins live in `trusted-keys.json` in the Velo data
  folder. Preferences → Extensions now has a **Trusted keys** section listing
  every pinned key, the packages that use it, and a per-key **Revoke** action.
- **Risk confirmation for unsigned packages.** Enabling or running an unsigned
  package opens a warning dialog ("author cannot be verified, continue at your
  own risk"). "Don't ask again" stores an acknowledgement next to the package;
  without it, unsigned modules never autostart.
- **Hard block for broken signatures.** Packages whose signature does not match
  their content cannot be enabled, edited or run — the controls are disabled
  and the backend rejects the actions.
- **Velo CLI (`@velo-cli-rust/cli`, Bun only — no npm).** New `cli/` toolchain:
  - `velo init <name> [--profile]` — scaffolds a compute module or a Windows
    profile with a ready manifest and `main.rs`;
  - `velo build` — compiles `main.rs` to `main.wasm` for
    `wasm32-unknown-unknown` (size-optimized, magic/size validated);
  - `velo keygen [id]` — creates an Ed25519 key pair; the private key stays in
    `~/.velo-cli` (or `$VELO_CLI_HOME`);
  - `velo sign [--key <id>] [--yes]` — shows exactly what will be signed and
    asks for consent before writing `signature.json` (`--yes` for CI);
  - `velo pack` — validates the manifest and structure, then writes `<id>.velo`
    using a built-in ZIP writer (no dependencies);
  - `velo verify <file.velo>` — offline structure and signature check.
  The required flow is `init → build → sign → pack`.
- **Persistent window layouts.** Layout snapshots are stored on disk
  (`layout.v1`) and survive restarts; restore matches windows by executable
  name and title and tolerates monitor changes.
- **Quarter-screen zones and Next monitor.** The Layout tab gained top-left,
  top-right, bottom-left, bottom-right quarters and a monitor-transfer action.
- **`velo.read(index, ptr, len)` host function.** Bulk-copies a string setting
  into the module's exported linear memory instead of calling `velo.get` per
  byte; returns the byte count or −1 on bad input/range.
- **Update checks.** Velo compares its version with the latest GitHub release
  (optional startup check plus a manual button) and links to the download.
- **Logging and fatal-error reporting.** Actions and failures are appended to
  a rotating `velo.log` (512 KiB, one backup); fatal startup errors show a
  message box instead of silently disappearing.
- **Single-instance activation.** A second launch signals the running instance
  via a named event, which restores and focuses its window.
- **CLI flags for the app.** `velo.exe --version` and `--help` work without
  WebView2 and are smoke-tested by the packaging script for both distributions.
- **Optional Authenticode signing** of the executable in `package.ps1` via
  `VELO_SIGN_THUMBPRINT`.
- **CI hardening.** Checks run on pushes to `main`; the release job waits for
  all test jobs (Linux, Windows, Bun CLI); cargo runs with `--locked`;
  Dependabot watches cargo and GitHub Actions weekly; a new Bun job runs
  `bun test` plus an end-to-end `init → build → keygen → sign → pack → verify`
  smoke. The README shows a CI badge.
- **Signed example.** `examples/focus.velo` is rebuilt and signed with the
  published `velo-examples` key
  (`b0e26fb5a77bd75589b4d17375f238e4ae34ce38b92e20b6864c4338c3771af7`);
  both the Rust and Bun test suites verify it, proving the CLI and the app
  implement the same signature scheme.

### Changed

- **English everywhere.** The whole app — UI, backend messages, installer,
  README, DOCS and release notes — is now English-only.
- **Non-blocking backend.** Registry work, package inspection and WASM runs
  execute on a worker thread; startup modules run concurrently in scoped
  threads, so the window and WebView never freeze.
- **In-place package updates.** Importing a `.velo` with an existing ID updates
  the package while keeping its settings (`.json`) and flags (`.options`).
- **Per-machine shell backups in Portable mode.** Backups are keyed by the
  machine's `MachineGuid`, so a portable stick restored on another PC cannot
  apply foreign original values.
- **DOCS/README rewritten** around the CLI flow, signature statuses, trusted
  key management and the unsigned-package confirmation rules.
- **Cross-platform core.** Preferences, geometry, manifest handling, package
  installation and trusted-key storage are OS-independent modules with unit
  tests that run on Linux CI.

### Fixed

- **Save no longer hangs.** The settings Save button has a watchdog: if the
  backend never answers, it recovers with a hint instead of staying on
  "Saving…" forever.
- **Shell checkboxes roll back.** When a Windows parameter change gets no
  response, the panel re-renders the last known state instead of showing a
  value that was never applied; restore errors are reported per parameter.
- **Flicker-free package toggles.** Toggles keep the user's choice visible
  (optimistic) and reconcile on the backend response or a watchdog, instead of
  bouncing back immediately; list re-renders preserve scroll position and
  keyboard focus.
- **Update button state.** "Open the latest release" hides correctly while a
  check is running and after up-to-date results.
- **Escape and dialogs.** The Escape shortcut ignores open dialogs, including
  the new risk confirmation.
- **CI test timeout.** The wasm build test allows 120 s for cold runners
  instead of bun's 5 s default.