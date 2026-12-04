// Writes tools/device-check.js and tools/paint-fetch.js into app.json's host.web.head as inline
// scripts, in that order. Run after editing either: `bun tools/sync-device-check.mjs` (the tests
// tools/device-check.test.mjs and tools/paint-fetch.test.mjs check they match).
import { readFileSync, writeFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const appPath = resolve(here, "../app.json");
const SCRIPTS = [
  ["device-check.js", "Stonehaven's device check"],
  ["paint-fetch.js", "Stonehaven's patient paintings"],
];
const app = JSON.parse(readFileSync(appPath, "utf8"));
app.host ??= {};
app.host.web ??= {};
const ours = t => t.script && typeof t.script.text === "string" && SCRIPTS.some(([, mark]) => t.script.text.includes(mark));
const head = (app.host.web.head ?? []).filter(t => !ours(t));
const written = SCRIPTS.map(([file, mark]) => {
  const text = readFileSync(resolve(here, file), "utf8");
  if (!text.includes(mark)) throw new Error(`${file} must carry its mark "${mark}"`);
  if (/<!--|<\/script/i.test(text)) throw new Error(`${file} may not contain <!-- or </script (the head's HTML parser would read it)`);
  console.log(`app.json: ${file} written (${text.length} chars)`);
  return { script: { text } };
});
app.host.web.head = [...written, ...head];
writeFileSync(appPath, JSON.stringify(app, null, 2) + "\n");
