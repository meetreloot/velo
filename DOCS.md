# Velo extensions

`.velo` is a ZIP (Store or Deflate) with files at the root, no outer folder. [Ready-made example](examples/focus.velo) · [Sources](examples/focus).

Packages are built with the **Velo CLI** (`@velo-cli-rust/cli`, Bun only — no npm). The required flow is `init → build → sign → pack`; unsigned packages still install, but Velo asks for an explicit risk confirmation before enabling or running them.

## The CLI

Install [Bun](https://bun.sh), then run `bun install -g @velo-cli-rust/cli` — this registers the `velo` command globally. From a repository checkout, every command also works as `bun cli/src/index.ts <command>` without installing.

| Command | What it does |
|---|---|
| `velo init <name> [--profile]` | Scaffold a package: a compute module by default, or a Windows profile with `--profile` |
| `velo build` | Compile `main.rs` to `main.wasm` for `wasm32-unknown-unknown` (profiles skip this) |
| `velo keygen [id]` | Create an Ed25519 signing key; the private key stays in `~/.velo-cli` (or `$VELO_CLI_HOME`) |
| `velo sign [--key <id>] [--yes]` | Show what will be signed, ask for consent and write `signature.json` (`--yes` for CI) |
| `velo pack` | Validate everything and write `<id>.velo` |
| `velo verify <file.velo>` | Check structure and signature offline; exits non-zero on a broken signature |

`velo build` needs Rust with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`; the CLI also tries this automatically).

## Windows profile

A profile is a UTF-8 `manifest.json` plus a non-empty `main.rs` (a comment is enough). Example:

```json
{"id":"focus","name":"Focus","version":"1.0","desktop":{"hide":true,"tasks":false,"dark":true,"glass":false}}
```

| `desktop` key | What `true` means |
|---|---|
| `hide` | Auto-hide the taskbar |
| `left` | Icons on the left (Windows 11) |
| `tasks` | Show the task view button |
| `dark` | Dark shell mode |
| `glass` | Allow transparency effects |

Omitted parameters are not offered. Installing and running a module does not change Windows by itself. The **Profile** button shows recommendations; every change is confirmed with a separate click. Undo remains available even after the package is removed.

From the `examples/focus` directory:

```sh
velo sign --key velo-examples   # or your own key from `velo keygen`
velo pack                       # writes focus.velo
```

Import the file via **Customize Windows → Extensions**. Importing a package with the same ID updates it in place; individual settings and flags are kept. Removing a package from the library deletes its copy and individual settings from `%LOCALAPPDATA%\Velo\extensions`.

## Compute modules

Add `main.wasm` (up to 512 KiB) to enable the **Run** button. Velo does not compile sources on the user's machine — `velo build` does it on yours. Example `main.rs`:

```rust
#[link(wasm_import_module = "velo")]
extern "C" { fn get(index: i32, offset: i32) -> i32; }

#[no_mangle]
pub extern "C" fn velo_run() -> i32 {
    unsafe { get(0, 0).saturating_mul(2) }
}
```

```json
{"id":"double","name":"Double","version":"1","settings":[{"key":"number","type":"integer","default":21}]}
```

```sh
velo build   # rustc --target wasm32-unknown-unknown, optimized for size
velo sign
velo pack    # writes double.velo
```

Expected result on the card: `42`. Every run creates a fresh instance. Autostart is enabled in the module settings. No WASI, no access to Windows, files or the network. Budget: 500,000 wasmi fuel units and 4 MiB of linear memory.

- `velo.get(index, offset) -> i32`: zero-based index into `settings`. For `boolean` — 0/1, for `integer` — i32, for `string` — the UTF-8 byte at the offset, or −1 past the end of the string.
- `velo.read(index, ptr, len) -> i32`: copies up to `len` UTF-8 bytes of a `string` setting into the module's exported `memory` at `ptr` and returns the number of bytes written, or −1 if the setting is not a string or the range is out of bounds. Cheaper than calling `get` per byte.
- `velo.put(code: i32)` appends a Unicode character to the result text (about 2 KiB). If there is no text, the number returned by `velo_run` is shown.
- Settings are stored in `.json`, flags in `.options`. Run the module again after changing them.

## Limits

Up to 128 entries; the archive and the unpacked data are limited to 8 MiB each. Manifest up to 64 KiB. IDs and keys: 1–64 characters `A-Z a-z 0-9 _ -`. Up to 64 unique settings, strings up to 4096 bytes. `hooks.rs`, `settings.rs`, `lib/*.rs` are allowed. Source files are never executed. The `architecture`, `include`, `exclude`, `compilerOptions` fields are metadata only. Structural validation does not verify the package author unless the package is signed (see below).

## Package signatures

A package may include `signature.json` (up to 4 KiB) with an Ed25519 signature over every other entry:

```json
{"keyId":"my-key","publicKey":"<64 hex chars>","signature":"<128 hex chars>"}
```

The signed message is the SHA-256 of `velo-package-v1\0` followed by, for each entry except `signature.json` sorted by name, the file name, a zero byte and the SHA-256 digest of its contents. `velo sign` produces exactly this; Velo verifies it on every load and shows the status on the card:

- **Unsigned** — no `signature.json`. Enabling or running asks for a risk confirmation; "Don't ask again" stores an acknowledgement next to the package and also allows autostart. Without it, unsigned modules never run on startup.
- **Signed · trusted key** — the signature is valid and the key is pinned.
- **Signed · key not trusted yet** — the signature is valid but the key is not pinned. The **Trust this key** button pins it after a confirmation.
- **Signature check failed · blocked** — the signature or the signed content does not match. The package cannot be enabled, edited or run.

Pinned keys are managed under **Preferences → Extensions → Trusted keys** (revoke per key) and stored as a hex array in `trusted-keys.json` inside the Velo data folder (`%LOCALAPPDATA%\Velo`, or `data` in Portable mode). Trusting a key applies to every package signed with it.

The example package is signed with the published `velo-examples` key:

```
b0e26fb5a77bd75589b4d17375f238e4ae34ce38b92e20b6864c4338c3771af7
```

## Velo 0.2 additions

The manifest accepts `author`, `description`, `category` (strings) and `minBuild` (a Windows build number). If the build is too old, the installed package is shown with a warning; the profile and execution are unavailable. Search covers the author and category. Conflicts between boolean recommendations of enabled profiles are marked on the cards; the choice stays with the user.

Examples of additional fields in the `settings` array:

```json
[
  {"key":"scale","type":"slider","min":10,"max":100,"default":50,"title":"Size","description":"In percent"},
  {"key":"tone","type":"color","default":"#4cc2ff"},
  {"key":"mode","type":"select","options":["Compact","Normal"],"default":"Normal"}
]
```

`slider` — an i32 integer, `min < max`. `color` — a `#RRGGBB` string. `select` — one of at most 64 string values. The same rules as for numbers and strings apply to WASM. These fields are passed to the module and do not change Windows by themselves.

Additional `desktop` keys (value `true`):

| Group | Keys |
|---|---|
| Taskbar | `seconds` clock seconds, `badges` notification badges, `monitors` all displays, `animations` animations, `search` search icon, `labels` separate buttons |
| File Explorer | `files` extensions, `hidden` hidden files, `computer` This PC, `compact` compact view, `checks` check boxes, `thumbs` thumbnails, `separate` separate process, `status` status bar, `recent` recent files, `frequent` frequent folders |
| Desktop | `icons` show icons, `shadow` label shadows, `selection` translucent selection |
| Appearance | `apps` dark apps, `accent` taskbar accent |

Unknown keys are rejected. In Portable mode installed modules live in `data/extensions` next to the program.