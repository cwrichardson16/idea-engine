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
  new Function("window", "setTimeout", source)(g, fast);
  return { g, calls };
}
const ok = (text) => Promise.resolve(new Response(text, { status: 200 }));

test("app.json carries tools/paint-fetch.js exactly (run bun tools/sync-device-check.mjs)", () => {
  expect(inline).toBe(source);
  expect(/<!--|<\/script/i.test(source)).toBe(false);
});

test("a painting's request drops the host's abort signal (for its own try timer) and reads its whole body", async () => {
  const { g, calls } = page(() => ok("painted"));
  const signal = AbortSignal.abort();
  const res = await g.fetch(new URL("https://x.test/assets/paint_keep_3.tex"), { signal });
  expect(await res.text()).toBe("painted");
  expect(calls.length).toBe(1);
  expect(calls[0].init.signal).not.toBe(signal);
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
