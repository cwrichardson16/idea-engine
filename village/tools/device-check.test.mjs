// The device check (tools/device-check.js, inlined in app.json's host.web.head) in a real Chrome:
// `bun test tools/device-check.test.mjs` from village/. It serves a stand-in game page whose head
// carries app.json's script, then checks the full screen appears without a WebGPU adapter (Chrome
// with --disable-gpu, and navigator.gpu removed), when the engine shows its own refusal, and when
// the app never starts; and that it stays away when an adapter exists and the app starts.
// DEVICE_CHECK_SHOTS=<dir> also saves a screenshot of the screen there.
import { afterAll, beforeAll, expect, test } from "bun:test";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const village = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const source = readFileSync(resolve(village, "tools/device-check.js"), "utf8");
const app = JSON.parse(readFileSync(resolve(village, "app.json"), "utf8"));
const inline = (app.host?.web?.head ?? []).map(t => t.script?.text).find(t => typeof t === "string" && t.includes("Stonehaven's device check"));

const { chromium } = await import(resolve(village, ".exact/checkout/node_modules/playwright-core/index.mjs"));
const cache = resolve(homedir(), "Library/Caches/ms-playwright");
const full = () => {
  if (process.env.DEVICE_CHECK_CHROME) return process.env.DEVICE_CHECK_CHROME;
  const dirs = existsSync(cache) ? readdirSync(cache).filter(d => /^chromium-\d+$/.test(d)).sort().reverse() : [];
  for (const d of dirs) for (const sub of ["chrome-mac-arm64", "chrome-mac", "chrome-linux"]) {
    for (const exe of [`${sub}/Chromium.app/Contents/MacOS/Chromium`, `${sub}/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing`, `${sub}/chrome`]) {
      const p = resolve(cache, d, exe);
      if (existsSync(p)) return p;
    }
  }
  return undefined;
};

// A stand-in for the built shell: the head script first, then #exact-root (filled unless ?nostart).
const page = (body) => `<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><script>${inline}</script></head><body>${body}</body></html>`;
let server, base, browser;
beforeAll(async () => {
  server = Bun.serve({ port: 0, fetch(req) {
    const url = new URL(req.url);
    const started = url.searchParams.has("nostart") ? "" : "<main>Stonehaven title</main>";
    return new Response(page(`<div id="exact-root">${started}</div>`), { headers: { "content-type": "text/html" } });
  } });
  base = `http://127.0.0.1:${server.port}/`;
  browser = await chromium.launch({ executablePath: full(), args: ["--disable-gpu"] });
});
afterAll(async () => { await browser?.close(); server?.stop(true); });

const open = async (path = "", init) => {
  const ctx = await browser.newContext({ viewport: { width: 844, height: 390 } });
  await ctx.grantPermissions(["clipboard-read", "clipboard-write"], { origin: base });
  const p = await ctx.newPage();
  if (init) await p.addInitScript(init);
  return { ctx, p, go: () => p.goto(base + path) };
};
const reason = (p) => p.evaluate(() => document.getElementById("device-check")?.getAttribute("data-reason") ?? null);

test("app.json carries tools/device-check.js exactly (run bun tools/sync-device-check.mjs)", () => {
  expect(inline).toBe(source);
  expect(/<!--|<\/script/i.test(source)).toBe(false);
});

test("no WebGPU adapter (Chrome --disable-gpu): the full screen, Copy link, install guide", async () => {
  const { ctx, p, go } = await open();
  await go();
  await p.waitForSelector("#device-check", { timeout: 5000 });
  expect(["no-adapter", "no-webgpu"]).toContain(await reason(p));
  const text = await p.textContent("#device-check");
  expect(text).toContain("Stonehaven can't run in this browser");
  expect(text).toContain("Chrome or Edge");
  expect(await p.getAttribute("#device-check-install", "href")).toBe("/install/");
  // It covers the page (the game's root sits underneath).
  const box = await p.locator("#device-check").boundingBox();
  expect(box.width).toBe(844);
  expect(box.height).toBe(390);
  if (process.env.DEVICE_CHECK_SHOTS) await p.screenshot({ path: resolve(process.env.DEVICE_CHECK_SHOTS, "device-check-desktop.png") });
  await p.click("#device-check-copy");
  await p.waitForFunction(() => document.getElementById("device-check-copied").textContent !== "");
  expect(await p.textContent("#device-check-copied")).toContain("Link copied");
  expect(await p.evaluate(() => navigator.clipboard.readText())).toBe(base);
  await ctx.close();
});

test("a phone-sized screen fits the card without sideways scrolling", async () => {
  const ctx = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true });
  const p = await ctx.newPage();
  await p.goto(base);
  await p.waitForSelector("#device-check", { timeout: 5000 });
  expect(await p.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  if (process.env.DEVICE_CHECK_SHOTS) await p.screenshot({ path: resolve(process.env.DEVICE_CHECK_SHOTS, "device-check-phone.png") });
  await ctx.close();
});

test("navigator.gpu absent: the screen says no-webgpu", async () => {
  const { ctx, p, go } = await open("", () => { delete Navigator.prototype.gpu; });
  await go();
  await p.waitForSelector("#device-check", { timeout: 5000 });
  expect(await reason(p)).toBe("no-webgpu");
  await ctx.close();
});

test("requestAdapter throws: the screen shows", async () => {
  const { ctx, p, go } = await open("", () => { Object.defineProperty(Navigator.prototype, "gpu", { get: () => ({ requestAdapter: () => Promise.reject(new Error("boom")) }) }); });
  await go();
  await p.waitForSelector("#device-check", { timeout: 5000 });
  expect(await reason(p)).toBe("no-adapter");
  await ctx.close();
});

const withAdapter = () => { Object.defineProperty(Navigator.prototype, "gpu", { get: () => ({ requestAdapter: async () => ({ info: {} }) }) }); };

test("an adapter and a started app: no screen", async () => {
  const { ctx, p, go } = await open("", withAdapter);
  await go();
  await p.waitForTimeout(800);
  expect(await p.$("#device-check")).toBeNull();
  await ctx.close();
});

test("the engine's own refusal page (data-gpu-refusal) brings the full screen", async () => {
  const { ctx, p, go } = await open("", withAdapter);
  await go();
  await p.waitForTimeout(300);
  expect(await p.$("#device-check")).toBeNull();
  await p.evaluate(() => { const d = document.createElement("div"); d.dataset.gpuRefusal = ""; document.getElementById("exact-root").appendChild(d); });
  await p.waitForSelector("#device-check", { timeout: 5000 });
  expect(await reason(p)).toBe("engine-refused");
  await ctx.close();
});

test("the app never starts: after a minute the 'didn't start' screen, which goes if the game arrives late", async () => {
  const { ctx, p } = await open("", withAdapter);
  await p.clock.install();
  await p.goto(base + "?nostart");
  await p.clock.fastForward(59000);
  expect(await p.$("#device-check")).toBeNull();
  await p.clock.fastForward(2000);
  await p.waitForSelector("#device-check", { timeout: 5000 });
  expect(await reason(p)).toBe("no-start");
  expect(await p.textContent("#device-check h1")).toBe("Stonehaven didn't start");
  await p.evaluate(() => { document.getElementById("exact-root").innerHTML = "<main>late</main>"; });
  await p.clock.fastForward(1500);
  expect(await p.$("#device-check")).toBeNull();
  await ctx.close();
});
