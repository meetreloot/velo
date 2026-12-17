// init / build / pack / sign / verify commands.
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { unzipSync, zipSync } from "./zip";
import { validateManifest } from "./manifest";
import { getKeyOrThrow, loadKeys, signDigest, signedMessage, verifyDigest } from "./keys";

export const LIMIT = 8 * 1024 * 1024;
const ROOT_FILES = ["manifest.json", "main.rs", "main.wasm", "hooks.rs", "settings.rs", "signature.json"];

export function allowedName(name: string): boolean {
  if (ROOT_FILES.includes(name)) return true;
  return /^lib\/[A-Za-z0-9_-]+\.rs$/.test(name);
}

/// Reads only the files a .velo package may contain from a project directory.
export function collectFiles(dir: string): Map<string, Uint8Array> {
  const files = new Map<string, Uint8Array>();
  for (const name of ROOT_FILES) {
    const path = join(dir, name);
    if (existsSync(path)) files.set(name, new Uint8Array(readFileSync(path)));
  }
  const lib = join(dir, "lib");
  if (existsSync(lib)) {
    for (const entry of readdirSync(lib)) {
      if (entry.endsWith(".rs")) files.set(`lib/${entry}`, new Uint8Array(readFileSync(join(lib, entry))));
    }
  }
  return files;
}

function checkStructure(files: Map<string, Uint8Array>): any {
  if (files.size > 128) throw new Error("Too many files (max 128)");
  let total = 0;
  for (const [name, data] of files) {
    if (!allowedName(name)) throw new Error(`Disallowed file in package: ${name}`);
    const limit = name === "manifest.json" ? 65536
      : name === "main.wasm" ? 524288
      : name === "signature.json" ? 4096
      : LIMIT;
    if (data.length > limit) throw new Error(`${name} exceeds its size limit`);
    total += data.length;
    if (total > LIMIT) throw new Error("Unpacked data exceeds 8 MiB");
  }
  const manifest = files.get("manifest.json");
  if (!manifest) throw new Error("Missing manifest.json");
  const main = files.get("main.rs");
  if (!main || main.length === 0) throw new Error("Missing non-empty main.rs");
  const wasm = files.get("main.wasm");
  if (wasm) {
    const magic = Buffer.from([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);
    if (!Buffer.from(wasm.subarray(0, 8)).equals(magic)) throw new Error("Invalid main.wasm");
  }
  const m = JSON.parse(Buffer.from(manifest).toString("utf8"));
  validateManifest(m);
  return m;
}

export function init(dir: string, profile: boolean): void {
  const base = dir.split(/[\\/]/).pop() ?? "extension";
  const id = base.toLowerCase().replace(/[^a-z0-9_-]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 64);
  if (!id) throw new Error("Cannot derive a package id from the directory name");
  const name = id.charAt(0).toUpperCase() + id.slice(1);
  if (existsSync(join(dir, "manifest.json"))) throw new Error("manifest.json already exists here");
  mkdirSync(dir, { recursive: true });
  const manifest: any = { id, name, version: "1.0" };
  let source: string;
  if (profile) {
    manifest.desktop = { hide: true, tasks: false, dark: true };
    source = `// ${name} — a Velo profile. Recommendations live in manifest.json (desktop).\n// This file is required but never executed.\n`;
  } else {
    manifest.settings = [{ key: "number", type: "integer", default: 21 }];
    source = `// ${name} — a Velo compute module. Build it with \`velo build\`.\n#[link(wasm_import_module = "velo")]\nextern "C" { fn get(index: i32, offset: i32) -> i32; }\n\n#[no_mangle]\npub extern "C" fn velo_run() -> i32 {\n    unsafe { get(0, 0).saturating_mul(2) }\n}\n`;
  }
  writeFileSync(join(dir, "manifest.json"), JSON.stringify(manifest, null, 2) + "\n");
  writeFileSync(join(dir, "main.rs"), source);
}

/// Compiles main.rs to main.wasm. Returns false for profiles (nothing to build).
export function build(dir: string): boolean {
  const main = join(dir, "main.rs");
  if (!existsSync(main)) throw new Error("main.rs not found; run this inside a package directory");
  if (!readFileSync(main, "utf8").includes("velo_run")) return false;
  // Best effort: make sure the wasm standard library is installed.
  Bun.spawnSync(["rustup", "target", "add", "wasm32-unknown-unknown"], { stdout: "ignore", stderr: "ignore" });
  const out = join(dir, "main.wasm");
  const result = Bun.spawnSync([
    "rustc", "--edition=2021", "--target", "wasm32-unknown-unknown", "--crate-type", "cdylib",
    "-C", "opt-level=z", "-C", "strip=symbols", main, "-o", out,
  ], { stdout: "inherit", stderr: "inherit" });
  if (result.exitCode !== 0) throw new Error("rustc failed; is the wasm32-unknown-unknown target installed?");
  const wasm = new Uint8Array(readFileSync(out));
  if (!Buffer.from(wasm.subarray(0, 8)).equals(Buffer.from([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]))) {
    throw new Error("rustc produced an invalid wasm file");
  }
  if (wasm.length > 524288) throw new Error("main.wasm exceeds 512 KiB");
  return true;
}

export function pack(dir: string): string {
  const files = collectFiles(dir);
  const m = checkStructure(files);
  const needsWasm = Buffer.from(files.get("main.rs")!).toString("utf8").includes("velo_run");
  if (needsWasm && !files.has("main.wasm")) throw new Error("main.wasm is missing; run `velo build` first");
  const out = join(dir, `${m.id}.velo`);
  writeFileSync(out, zipSync(files));
  return out;
}

export function sign(dir: string, keyId: string | undefined, yes: boolean): string {
  const files = collectFiles(dir);
  checkStructure(files);
  const keys = loadKeys();
  const id = keyId ?? (Object.keys(keys).length === 1 ? Object.keys(keys)[0] : undefined);
  if (!id) throw new Error("Several keys exist; pass --key <id> (or create one with `velo keygen`)");
  const key = getKeyOrThrow(id);
  const names = [...files.keys()].filter((n) => n !== "signature.json").sort();
  console.log(`Key:      ${id} (${key.publicKey})`);
  console.log(`Signing:  ${names.join(", ")}`);
  if (!yes && !confirm(`Sign ${names.length} file(s) with key "${id}"?`)) {
    throw new Error("Signing declined");
  }
  const signature = signDigest(signedMessage(files), key.privateKey);
  const out = join(dir, "signature.json");
  writeFileSync(out, JSON.stringify({ keyId: id, publicKey: key.publicKey, signature: signature.toString("hex") }, null, 2) + "\n");
  return out;
}

export type VerifyResult = { status: "unsigned" | "valid" | "invalid"; keyId?: string; publicKey?: string };

export function verifyPackage(bytes: Uint8Array): VerifyResult {
  if (bytes.length > LIMIT) throw new Error("Archive exceeds 8 MiB");
  const files = unzipSync(bytes);
  checkStructure(files);
  const raw = files.get("signature.json");
  if (!raw) return { status: "unsigned" };
  let sig: any;
  try {
    sig = JSON.parse(Buffer.from(raw).toString("utf8"));
  } catch {
    return { status: "invalid" };
  }
  const ok = typeof sig?.keyId === "string" && typeof sig?.publicKey === "string" &&
    typeof sig?.signature === "string" &&
    verifyDigest(signedMessage(files), sig.signature, sig.publicKey);
  return ok
    ? { status: "valid", keyId: sig.keyId, publicKey: sig.publicKey }
    : { status: "invalid", keyId: sig?.keyId, publicKey: sig?.publicKey };
}