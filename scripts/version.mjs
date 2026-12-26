// Set the version of every package: node scripts/version.mjs 0.2.0
// With no version, check that they all match and print it.
import { readFileSync, writeFileSync } from "node:fs"

const FILES = {
  "js/package.json": /("version": ")([^"]+)/,
  "js/src/http.ts": /(VERSION = ")([^"]+)/,
  "python/pyproject.toml": /(^version = ")([^"]+)/m,
  "python/src/avero_api/_utils.py": /(VERSION = ")([^"]+)/,
  "rust/Cargo.toml": /(^version = ")([^"]+)/m
}

const root = new URL("../", import.meta.url)
const version = process.argv[2]
if (version && !/^\d+\.\d+\.\d+$/.test(version)) throw new Error("Use a version such as 0.2.0")

const found = new Set()
for (const [file, pattern] of Object.entries(FILES)) {
  const text = readFileSync(new URL(file, root), "utf8")
  found.add(pattern.exec(text)[2])
  if (version) writeFileSync(new URL(file, root), text.replace(pattern, `$1${version}`))
}
if (!version && found.size > 1) throw new Error(`Versions don't match: ${[...found].join(", ")}`)
console.log(version ?? [...found][0])
