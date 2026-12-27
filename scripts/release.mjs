// Builds a signed release into installer/<version>/: the installer, and latest.json, which tells every
// Glorp out there about it. `npm run release`, then publish both files with a GitHub release v<version>.
import { execSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const REPO = "https://github.com/xburrito64/glorp-auto-clicker";
// The key stays out of the project. Without it nobody can be updated anymore.
const key = process.env.TAURI_SIGNING_PRIVATE_KEY ?? join(homedir(), ".glorp-signing", "glorp-updates.key");

const { version, productName } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
for (const [file, found] of [
  ["package.json", JSON.parse(readFileSync("package.json", "utf8")).version],
  ["src-tauri/Cargo.toml", readFileSync("src-tauri/Cargo.toml", "utf8").match(/^version = "(.+)"/m)[1]],
]) {
  if (found !== version) throw new Error(`${file} says ${found}, tauri.conf.json says ${version}`);
}

const env = { ...process.env, TAURI_SIGNING_PRIVATE_KEY: key, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? "" };
execSync("npx tauri build", { stdio: "inherit", env });

const meta = JSON.parse(execSync("cargo metadata --format-version 1 --no-deps", { cwd: "src-tauri", env, maxBuffer: 1e8 }));
const built = join(meta.target_directory, "release", "bundle", "nsis", `${productName}_${version}_x64-setup.exe`);
if (!existsSync(`${built}.sig`)) throw new Error("the installer isn't signed");

const out = join("installer", version);
mkdirSync(out, { recursive: true });
// GitHub turns spaces into dots, so there are none.
const name = `${productName}_${version}_x64-setup.exe`.replaceAll(" ", "-");
copyFileSync(built, join(out, name));
const platform = { signature: readFileSync(`${built}.sig`, "utf8"), url: `${REPO}/releases/download/v${version}/${name}` };
writeFileSync(join(out, "latest.json"), JSON.stringify({ version, pub_date: new Date().toISOString(), platforms: { "windows-x86_64": platform } }, null, 2));
console.log(`\nReady in ${out}: ${name} and latest.json`);
