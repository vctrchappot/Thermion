// Builds the Windows downloads into release/. Run with `npm run dist:windows`.
//
// Rust embeds source paths in binaries, which would publish the builder's user
// folder. This remaps it away and refuses to finish if any trace is left.

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

if (process.platform !== "win32") throw new Error("Run this on Windows.");

const home = homedir();
const { version } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const build = spawnSync("npm run tauri build -- --bundles nsis", {
  stdio: "inherit",
  shell: true,
  env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: `--remap-path-prefix=${home}=~` },
});
if (build.status !== 0) process.exit(build.status ?? 1);

const target = "src-tauri/target/release";
const installer = readdirSync(join(target, "bundle/nsis")).find((f) => f.includes(`_${version}_`));
if (!installer) throw new Error(`No installer for version ${version}.`);

const exe = readFileSync(join(target, "thermion.exe"));
const traces = [home, home.replaceAll("\\", "/")].flatMap((path) =>
  ["utf8", "utf16le"].filter((encoding) => exe.includes(Buffer.from(path, encoding))),
);
if (traces.length) throw new Error("The binary still contains your user folder path; not packaging it.");

rmSync("release", { recursive: true, force: true });
mkdirSync("release");
// Fixed names keep the "latest download" links in the README valid.
const files = [
  [join(target, "bundle/nsis", installer), "Thermion-Setup.exe"],
  [join(target, "thermion.exe"), "Thermion-Portable.exe"],
];
const sums = files.map(([from, name]) => {
  copyFileSync(from, join("release", name));
  return `${createHash("sha256").update(readFileSync(from)).digest("hex")}  ${name}`;
});
writeFileSync("release/SHA256SUMS.txt", sums.join("\n") + "\n");

console.log(`\nThermion ${version} is in release/:\n${sums.join("\n")}`);
console.log(`\nPublish with:\n  gh release create v${version} release/* --title "Thermion ${version}" --generate-notes`);
