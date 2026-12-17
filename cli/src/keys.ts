// Ed25519 keys and the velo-package-v1 signature scheme shared with the app.
import {
  createHash, createPrivateKey, createPublicKey, generateKeyPairSync, sign, verify,
} from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { identifier } from "./manifest";

export const cliHome = () => process.env.VELO_CLI_HOME ?? join(homedir(), ".velo-cli");
const keysFile = () => join(cliHome(), "keys.json");

type StoredKey = { publicKey: string; privateKey: string };

export function loadKeys(): Record<string, StoredKey> {
  try {
    return JSON.parse(readFileSync(keysFile(), "utf8"));
  } catch {
    return {};
  }
}

/// Creates a key pair; the private key never leaves the user's config directory.
export function keygen(keyId: string): string {
  if (!identifier(keyId)) throw new Error("key id must be 1-64 characters A-Z a-z 0-9 _ -");
  const keys = loadKeys();
  if (keys[keyId]) throw new Error(`key "${keyId}" already exists in ${keysFile()}`);
  const pair = generateKeyPairSync("ed25519");
  const raw = pair.publicKey.export({ type: "spki", format: "der" }).subarray(-32);
  keys[keyId] = {
    publicKey: raw.toString("hex"),
    privateKey: pair.privateKey.export({ type: "pkcs8", format: "pem" }).toString(),
  };
  mkdirSync(cliHome(), { recursive: true });
  writeFileSync(keysFile(), JSON.stringify(keys, null, 2));
  return keys[keyId].publicKey;
}

export function getKeyOrThrow(keyId: string): StoredKey {
  const key = loadKeys()[keyId];
  if (!key) throw new Error(`key "${keyId}" not found; create it with \`velo keygen ${keyId}\``);
  return key;
}

export function publicKeyFromHex(hex: string) {
  if (!/^[0-9a-fA-F]{64}$/.test(hex)) throw new Error("public key must be 64 hex characters");
  const der = Buffer.concat([
    Buffer.from("302a300506032b6570032100", "hex"),
    Buffer.from(hex, "hex"),
  ]);
  return createPublicKey({ key: der, format: "der", type: "spki" });
}

/// SHA-256 of "velo-package-v1\0" + sorted (name, 0, SHA-256(content)) for every
/// entry except signature.json. The app verifies the signature over this digest.
export function signedMessage(files: Map<string, Uint8Array>): Buffer {
  const names = [...files.keys()].filter((n) => n !== "signature.json").sort();
  const parts = [Buffer.from("velo-package-v1\0")];
  for (const name of names) {
    parts.push(Buffer.from(name), Buffer.from([0]), createHash("sha256").update(files.get(name)!).digest());
  }
  return createHash("sha256").update(Buffer.concat(parts)).digest();
}

export function signDigest(digest: Buffer, privateKeyPem: string): Buffer {
  return sign(null, digest, createPrivateKey(privateKeyPem));
}

export function verifyDigest(digest: Buffer, signatureHex: string, publicKeyHex: string): boolean {
  if (!/^[0-9a-fA-F]{128}$/.test(signatureHex)) return false;
  try {
    return verify(null, digest, publicKeyFromHex(publicKeyHex), Buffer.from(signatureHex, "hex"));
  } catch {
    return false;
  }
}