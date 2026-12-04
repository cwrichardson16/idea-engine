// The patient paintings (tools/paint-fetch.js, inlined in app.json's host.web.head):
// `bun test tools/paint-fetch.test.mjs` from village/. It runs the script over a fake page fetch and
// checks that a painting's request ignores the host's abort, retries a failure after a backoff, and
// leaves every other request alone. A real-browser check of the slow case is in the session notes
// (the village on a 10 s-per-painting server shows its paintings without a reload).
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const village = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const source = readFileSync(resolve(village, "tools/paint-fetch.js"), "utf8");
const app = JSON.parse(readFileSync(resolve(village, "app.json"), "utf8"));
const inline = (app.host?.web?.head ?? []).map(t => t.script?.text).find(t => typeof t === "string" && t.includes("Stonehaven's patient paintings"));

// A page whose fetch answers from `answer(url, init, n)`; timers run fast.
function page(answer) {
  const calls = [];
  const g = {
    fetch(url, init) { calls.push({ url: String(url), init }); return answer(String(url), init, calls.length); },
    navigator: { onLine: true },
    addEventListener() {}, removeEventListener() {},
  };
  const fast = (fn) => setTimeout(fn, 1);
  // The page's clock: how long since the painting was asked for (the host's 5 s timer vs a cancel).
  const clock = { t: 0, now() { return this.t; } };
  new Function("window", "setTimeout", "Date", source)(g, fast, clock);
  return { g, calls, clock };
}
const ok = (text) => Promise.resolve(new Response(text, { status: 200 }));

test("app.json carries tools/paint-fetch.js exactly (run bun tools/sync-device-check.mjs)", () => {
  expect(inline).toBe(source);
  expect(/<!--|<\/script/i.test(source)).toBe(false);
});

test("a painting outlasts the host's 5 s timer (its own 30 s a try) and reads its whole body", async () => {
  let answer;
  const { g, calls, clock } = page(() => new Promise((done) => { answer = done; }));
  const host = new AbortController();
  const res = g.fetch(new URL("https://x.test/assets/paint_keep_3.tex"), { signal: host.signal });
  clock.t = 5000;
  host.abort(); // the host's timer, 5 s in
  answer(new Response("painted", { status: 200 }));
  expect(await (await res).text()).toBe("painted");
  expect(calls.length).toBe(1);
  expect(calls[0].init.signal).not.toBe(host.signal);
});

test("a cancelled painting (the host aborts before its timer) rejects at once and stops trying", async () => {
  const { g, calls, clock } = page((url, init) => new Promise((_, reject) => init.signal.addEventListener("abort", () => reject(new DOMException("aborted", "AbortError")))));
  const host = new AbortController();
  const res = g.fetch("https://x.test/assets/paint_keep_3.tex", { signal: host.signal });
  clock.t = 800;
  host.abort();
  await expect(res).rejects.toThrow("cancelled");
  expect(calls[0].init.signal.aborted).toBe(true); // its own request is aborted too
  await new Promise((r) => setTimeout(r, 30));
  expect(calls.length).toBe(1); // never tried again
  await expect(g.fetch("https://x.test/assets/paint_keep_3.tex", { signal: AbortSignal.abort() })).rejects.toThrow("cancelled");
  expect(calls.length).toBe(1);
});

test("a cancel while waiting between tries ends it too", async () => {
  const { g, calls, clock } = page(() => Promise.reject(new TypeError("network")));
  const host = new AbortController();
  const res = g.fetch("https://x.test/assets/paint_keep_3.tex", { signal: host.signal });
  await new Promise((r) => setTimeout(r, 0));
  clock.t = 1200;
  host.abort();
  await expect(res).rejects.toThrow("cancelled");
  const n = calls.length;
  await new Promise((r) => setTimeout(r, 30));
  expect(calls.length).toBe(n);
});

test("a stalled painting (no answer) times out its try and is tried again", async () => {
  const stall = (init) => new Promise((_, reject) => init.signal.addEventListener("abort", () => reject(new DOMException("stalled", "AbortError"))));
  const { g, calls } = page((url, init, n) => n === 1 ? stall(init) : ok("arrived"));
  const res = await g.fetch("https://x.test/assets/paint_lodge_1.bc.tex", {});
  expect(await res.text()).toBe("arrived");
  expect(calls.length).toBe(2);
});

test("a failed painting (network error, then a 503) is tried again until it arrives", async () => {
  const { g, calls } = page((url, init, n) => n === 1 ? Promise.reject(new TypeError("network")) : n === 2 ? Promise.resolve(new Response("", { status: 503 })) : ok("late"));
  const res = await g.fetch("https://x.test/game/assets/paint_mint_12.tex", {});
  expect(await res.text()).toBe("late");
  expect(calls.length).toBe(3);
});

test("a missing painting (404) is answered at once, not retried", async () => {
  const { g, calls } = page(() => Promise.resolve(new Response("", { status: 404 })));
  const res = await g.fetch("https://x.test/assets/paint_farm_1.tex");
  expect(res.status).toBe(404);
  expect(calls.length).toBe(1);
});

test("every other request is untouched: its signal kept, a failure passed straight on", async () => {
  const { g, calls } = page(() => Promise.reject(new TypeError("down")));
  const signal = new AbortController().signal;
  await expect(g.fetch("https://x.test/assets/keep_1.model", { signal })).rejects.toThrow("down");
  await expect(g.fetch("https://stonehaven.invalid/rest/v1/x")).rejects.toThrow("down");
  expect(calls.length).toBe(2);
  expect(calls[0].init.signal).toBe(signal);
});
