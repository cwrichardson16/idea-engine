// M-01: every font face app.contract declares is preloaded by the page's head (app.json
// host.web.head), so it arrives alongside app.wasm and is in memory before the engine's 100 ms
// font barrier (a face that misses it falls back to system-ui for the whole session).
// `bun test tools/font-preload.test.mjs` from village/. If a built page is given in
// STONEHAVEN_DIST (e.g. target/web-dist), its index.html must carry the same preloads.
import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const village = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const contract = readFileSync(resolve(village, "app.contract"), "utf8");
const app = JSON.parse(readFileSync(resolve(village, "app.json"), "utf8"));
const faces = [...contract.matchAll(/"(assets\/fonts\/[^"]+\.(?:ttf|otf|woff2?))"/g)].map(m => m[1]);
const preloads = (app.host?.web?.head ?? []).map(t => t.link).filter(l => l && l.rel === "preload" && l.as === "font");

test("app.contract declares the game's fonts", () => {
  expect(faces.length).toBeGreaterThanOrEqual(5);
});

test("every declared font face has one preload, crossorigin, typed", () => {
  for (const f of faces) {
    const mine = preloads.filter(l => l.href === f);
    expect(mine.length, f).toBe(1);
    expect(mine[0].crossorigin, f).toBe("");
    expect(mine[0].type, f).toBe("font/ttf");
    expect(existsSync(resolve(village, f)), f).toBe(true);
  }
  // And no preload for a font that is gone.
  for (const l of preloads) expect(faces, l.href).toContain(l.href);
});

test("a built page carries the preloads", () => {
  const dist = process.env.STONEHAVEN_DIST;
  if (!dist) return;
  const html = readFileSync(resolve(village, dist, "index.html"), "utf8");
  const links = html.match(/<link\b[^>]*>/g) ?? [];
  for (const f of faces) expect(links.some(l => l.includes(f) && /rel="?preload/.test(l) && /as="?font/.test(l)), f).toBe(true);
});
