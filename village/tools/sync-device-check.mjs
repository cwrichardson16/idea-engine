// Writes tools/device-check.js into app.json's host.web.head as an inline script.
// Run after editing device-check.js: `bun tools/sync-device-check.mjs` (the test checks they match).
import { readFileSync, writeFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const appPath = resolve(here, "../app.json");
const MARK = "Stonehaven's device check";
const text = readFileSync(resolve(here, "device-check.js"), "utf8");
if (/<!--|<\/script/i.test(text)) throw new Error("device-check.js may not contain <!-- or </script (the head's HTML parser would read it)");
const app = JSON.parse(readFileSync(appPath, "utf8"));
app.host ??= {};
app.host.web ??= {};
const head = (app.host.web.head ?? []).filter(t => !(t.script && typeof t.script.text === "string" && t.script.text.includes(MARK)));
head.unshift({ script: { text } });
app.host.web.head = head;
writeFileSync(appPath, JSON.stringify(app, null, 2) + "\n");
console.log(`app.json: device check written (${text.length} chars)`);
