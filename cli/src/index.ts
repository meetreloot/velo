#!/usr/bin/env bun
// @velo-cli-rust/cli — the Velo extension toolchain. Runs on Bun only, no npm.
import { readFileSync } from "node:fs";
import { build, init, pack, sign, verifyPackage } from "./commands";
import { keygen } from "./keys";

const HELP = `Velo extension CLI (Bun only)

Usage: velo <command> [options]

Commands:
  init <name> [--profile]   Scaffold a package (compute module by default)
  build                     Compile main.rs to main.wasm (wasm32-unknown-unknown)
  sign [--key <id>] [--yes] Sign the package with an Ed25519 key (asks first)
  pack                      Validate and write <id>.velo
  verify <file.velo>        Check structure and signature offline
  keygen [id]               Create a signing key (default id: default)

Flow: init -> build -> sign -> pack. Keys live in ~/.velo-cli (or $VELO_CLI_HOME).`;

const args = process.argv.slice(2);
const cmd = args[0];
const flag = (name: string) => args.includes(name);
const option = (name: string) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : undefined;
};
const positional = args.slice(1).filter((a) => !a.startsWith("--") && a !== option("--key"));

function fail(message: string): never {
  console.error(`error: ${message}`);
  process.exit(1);
}

try {
  switch (cmd) {
    case "init": {
      const name = positional[0];
      if (!name) fail("usage: velo init <name> [--profile]");
      init(name, flag("--profile"));
      console.log(`Created ${name}. Next: cd ${name} && velo build && velo sign && velo pack`);
      break;
    }
    case "build":
      console.log(build(".") ? "Built main.wasm" : "Profile package: nothing to build");
      break;
    case "sign": {
      const out = sign(".", option("--key"), flag("--yes"));
      console.log(`Wrote ${out}`);
      break;
    }
    case "pack":
      console.log(`Wrote ${pack(".")}`);
      break;
    case "verify": {
      const file = positional[0];
      if (!file) fail("usage: velo verify <file.velo>");
      const result = verifyPackage(new Uint8Array(readFileSync(file)));
      if (result.status === "invalid") fail(`${file}: signature check failed`);
      console.log(result.status === "valid"
        ? `${file}: valid signature, key ${result.keyId} (${result.publicKey})`
        : `${file}: structurally valid, unsigned`);
      break;
    }
    case "keygen": {
      const id = positional[0] ?? "default";
      const publicKey = keygen(id);
      console.log(`Created key "${id}".`);
      console.log(`Public key (pin it in Velo or trusted-keys.json): ${publicKey}`);
      break;
    }
    default:
      console.log(HELP);
      if (cmd && cmd !== "help" && cmd !== "--help") process.exit(1);
  }
} catch (e: any) {
  fail(e?.message ?? String(e));
}