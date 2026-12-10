// The early start (tools/warm-assets.js, inlined in app.json's host.web.head):
// `bun test tools/warm-assets.test.mjs` from village/. It checks app.json carries the file, that its
// lists are the game's own (logic/src/lib.rs ANIMATED and the texture those models use), and drives it
// over a fake page: nothing before app.wasm is in, then one preload each, the texture in this GPU's
// family, and nothing at all without WebGPU. The real-browser measure (each file fetched once, the
// village ~2 s sooner on Fast 4G) is in scratchpad/qa/wave4/perf.
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const village = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const source = readFileSync(resolve(village, "tools/warm-assets.js"), "utf8");
const app = JSON.parse(readFileSync(resolve(village, "app.json"), "utf8"));
const inline = (app.host?.web?.head ?? []).map(t => t.script?.text).find(t => typeof t === "string" && t.includes("Stonehaven's early start"));
const lib = readFileSync(resolve(village, "logic/src/lib.rs"), "utf8");

test("app.json carries tools/warm-assets.js exactly (run bun tools/sync-device-check.mjs)", () => {
  expect(inline).toBe(source);
  expect(/<!--|<\/script/i.test(source)).toBe(false);
});

test("its models are Game::ASSETS (ANIMATED) and its textures are theirs", () => {
  const animated = [...lib.match(/pub const ANIMATED: &\[&str\] = &\[([^\]]*)\]/)[1].matchAll(/"([a-z0-9_]+)\.model"/g)].map(m => m[1]);
  const mine = JSON.parse(source.match(/var MODELS = (\[[^\]]*\]);/)[1]);
  expect(mine.sort()).toEqual(animated.sort());
  const tex = JSON.parse(source.match(/var TEXTURES = (\[[^\]]*\]);/)[1]);
  const all = new Set();
  for (const m of animated) {
    const glb = readFileSync(resolve(village, "art", `${m}.glb`)).toString("latin1");
    const used = [...new Set([...glb.matchAll(/textures\/([a-z0-9_]+)\.png/g)].map(x => x[1]))];
    expect(used.length, m).toBe(1);
    expect(tex, m).toContain(used[0]);
    all.add(used[0]);
  }
  expect([...all].sort()).toEqual([...tex].sort());
});

function page({ gpu = true, features = ["texture-compression-bc"], wasmIn = false } = {}) {
  const links = [];
  let observer = null;
  const timers = [];
  const document = { head: { appendChild: l => links.push(l) }, createElement: () => ({}) };
  const window = {
    navigator: gpu ? { gpu: { requestAdapter: async () => ({ features: new Set(features) }) } } : {},
    performance: { getEntriesByType: () => (wasmIn ? [{ name: "http://x.test/app.wasm?v=1" }] : []) },
    PerformanceObserver: function (cb) { observer = cb; this.observe = () => {}; this.disconnect = () => { observer = null; }; },
  };
  new Function("window", "document", "setTimeout", source)(window, document, (fn, ms) => timers.push([fn, ms]));
  const wasmArrives = () => observer && observer({ getEntries: () => [{ name: "http://x.test/app.wasm?v=1" }] });
  return { links, wasmArrives, timers };
}
const settle = () => new Promise(r => setTimeout(r, 5));

test("nothing is asked for before app.wasm is in; then gpu_bg, the seven models and the BC textures, once each", async () => {
  const p = page();
  await settle();
  expect(p.links.length).toBe(0);
  p.wasmArrives();
  await settle();
  const hrefs = p.links.map(l => l.href);
  expect(hrefs).toEqual(["gpu_bg.wasm", "assets/knight.model", "assets/bowman.model", "assets/lancer.model", "assets/cutpurse.model", "assets/sapper.model", "assets/wizard.model", "assets/t1a.model", "assets/knight_texture.bc.tex", "assets/t1a.bc.tex"]);
  for (const l of p.links) { expect(l.rel).toBe("preload"); expect(l.as).toBe("fetch"); expect(l.crossOrigin).toBe("anonymous"); }
  p.wasmArrives();
  p.timers.forEach(([fn]) => fn());
  await settle();
  expect(p.links.length).toBe(10);
});

test("the texture follows the GPU's family: ASTC, else plain", async () => {
  const a = page({ features: ["texture-compression-astc"], wasmIn: true });
  await settle();
  expect(a.links.slice(-2).map(l => l.href)).toEqual(["assets/knight_texture.astc.tex", "assets/t1a.astc.tex"]);
  const plain = page({ features: [], wasmIn: true });
  await settle();
  expect(plain.links.slice(-2).map(l => l.href)).toEqual(["assets/knight_texture.tex", "assets/t1a.tex"]);
});

test("no WebGPU: nothing is fetched", async () => {
  const p = page({ gpu: false, wasmIn: true });
  p.timers.forEach(([fn]) => fn());
  await settle();
  expect(p.links.length).toBe(0);
});
