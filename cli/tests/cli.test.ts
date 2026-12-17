import { expect, test } from "bun:test";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { build, init, pack, sign, verifyPackage } from "../src/commands";
import { keygen } from "../src/keys";
import { crc32, unzipSync, zipSync } from "../src/zip";

const work = mkdtempSync(join(tmpdir(), "velo-cli-"));
process.env.VELO_CLI_HOME = join(work, "home");

// The published key of examples/focus.velo (also pinned in the Rust test).
const EXAMPLE_KEY = "b0e26fb5a77bd75589b4d17375f238e4ae34ce38b92e20b6864c4338c3771af7";

test("crc32 matches the standard check vector", () => {
  expect(crc32(Buffer.from("123456789"))).toBe(0xcbf43926);
});

test("zip writer/reader roundtrip", () => {
  const files = new Map<string, Uint8Array>([
    ["manifest.json", Buffer.from('{"id":"x"}')],
    ["main.rs", Buffer.from("// hello\n")],
  ]);
  const unpacked = unzipSync(zipSync(files));
  expect([...unpacked.keys()]).toEqual([...files.keys()]);
  for (const [name, data] of files) expect(Buffer.from(unpacked.get(name)!)).toEqual(Buffer.from(data));
});

test("profile flow: init, pack, verify unsigned", () => {
  const dir = join(work, "demo-profile");
  init(dir, true);
  const out = pack(dir);
  expect(out.endsWith("demo-profile.velo")).toBe(true);
  expect(verifyPackage(new Uint8Array(readFileSync(out))).status).toBe("unsigned");
});

test("signing flow: keygen, sign, verify, tamper detection", () => {
  const publicKey = keygen("test-key");
  expect(() => keygen("test-key")).toThrow(/already exists/);
  const dir = join(work, "signed-profile");
  init(dir, true);
  sign(dir, "test-key", true);
  const out = pack(dir);
  const result = verifyPackage(new Uint8Array(readFileSync(out)));
  expect(result.status).toBe("valid");
  expect(result.keyId).toBe("test-key");
  expect(result.publicKey).toBe(publicKey);
  // Tampering with content while keeping signature.json must fail verification.
  const files = unzipSync(new Uint8Array(readFileSync(out)));
  files.set("main.rs", Buffer.from("// tampered"));
  expect(verifyPackage(zipSync(files)).status).toBe("invalid");
});

test("module flow: init, build, pack (requires wasm32-unknown-unknown)", () => {
  const dir = join(work, "demo-module");
  init(dir, false);
  expect(() => pack(dir)).toThrow(/velo build/);
  expect(build(dir)).toBe(true);
  const out = pack(dir);
  expect(verifyPackage(new Uint8Array(readFileSync(out))).status).toBe("unsigned");
}, 120000); // rustc can be slow on cold CI runners

test("pack rejects unknown desktop keys", () => {
  const dir = join(work, "bad-manifest");
  init(dir, true);
  const path = join(dir, "manifest.json");
  const m = JSON.parse(readFileSync(path, "utf8"));
  m.desktop.bogus = true;
  writeFileSync(path, JSON.stringify(m));
  expect(() => pack(dir)).toThrow(/unknown desktop key/);
});

test("focus example verifies with the published example key", () => {
  const bytes = new Uint8Array(readFileSync(join(import.meta.dir, "../../examples/focus.velo")));
  const result = verifyPackage(bytes);
  expect(result.status).toBe("valid");
  expect(result.keyId).toBe("velo-examples");
  expect(result.publicKey).toBe(EXAMPLE_KEY);
});