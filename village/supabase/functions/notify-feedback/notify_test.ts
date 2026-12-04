// notify-feedback with Telegram and the database mocked: `deno test village/supabase/functions/notify-feedback`.
import { assert, assertEquals, assertStringIncludes } from "jsr:@std/assert@1";
import { alertText, type Deps, digestTexts, excerpt, type Flag, flagTexts, handle, MAX_MESSAGE, type Row } from "./notify.ts";

const TOKEN = "123456:FAKE-token-for-tests";
const SECRET = "shared-secret-for-tests";
const ENV: Record<string, string> = { NOTIFY_FEEDBACK_SECRET: SECRET, TELEGRAM_BOT_TOKEN: TOKEN, TELEGRAM_CHAT_ID: "42" };

const row = (id: number, kind: string, text: string, meta: unknown = {}, notified_at: string | null = null): Row =>
  ({ id, kind, text, meta, at: "2026-12-03T10:00:00Z", notified_at });
const GAME_META = {
  source: "game", build: "abc1234", keep: 4, screen: "village", screen_size: "844x390", gpu_tier: "mid", save_contract: 20,
  actions: ["play", "buy", "place"], server: { anki_linked: true, addon_version: "4" },
};

type Sent = { url: string; body: { chat_id: string; text: string } };
function setup(opts: { env?: Record<string, string>; rows?: Row[]; status?: number; throws?: boolean } = {}) {
  const sent: Sent[] = [];
  const marked: number[] = [];
  const logs: string[] = [];
  const rows = opts.rows ?? [];
  const env = opts.env ?? ENV;
  const d: Deps = {
    env: (k) => env[k],
    fetch: ((url: string, init: RequestInit) => {
      if (opts.throws) return Promise.reject(new TypeError(`error sending request for url (${url})`));
      sent.push({ url, body: JSON.parse(String(init.body)) });
      const status = opts.status ?? 200;
      return Promise.resolve(new Response(JSON.stringify(status === 200 ? { ok: true } : { ok: false, description: "Bad Request: chat not found" }), { status }));
    }) as typeof fetch,
    store: {
      get: (id) => Promise.resolve(rows.find((r) => r.id === id) ?? null),
      unsent: () => Promise.resolve(rows.filter((r) => !r.notified_at && !marked.includes(r.id))),
      mark: (ids) => {
        marked.push(...ids);
        return Promise.resolve();
      },
    },
    now: () => Date.parse("2026-12-03T15:00:00Z"),
    log: (m) => logs.push(m),
  };
  return { d, sent, marked, logs };
}
const call = (d: Deps, body: unknown, secret = SECRET, method = "POST") =>
  handle(new Request("http://x/notify-feedback", {
    method,
    headers: { "x-notify-secret": secret, "content-type": "application/json" },
    body: method === "POST" ? JSON.stringify(body) : undefined,
  }), d);

Deno.test("a broken report goes to Telegram at once, with its context, then is marked", async () => {
  const s = setup({ rows: [row(7, "broken", "The shop froze when I tapped Buy\nand nothing worked", GAME_META)] });
  const res = await call(s.d, { mode: "alert", id: 7 });
  assertEquals(res.status, 200);
  assertEquals(await res.json(), { ok: true, sent: 1 });
  assertEquals(s.sent.length, 1);
  assertEquals(s.sent[0].url, `https://api.telegram.org/bot${TOKEN}/sendMessage`);
  assertEquals(s.sent[0].body.chat_id, "42");
  assertEquals(s.sent[0].body.text, [
    "🔴 Stonehaven: something's broken",
    "\"The shop froze when I tapped Buy and nothing worked\"",
    "Keep 4 · screen village · 844x390 · GPU mid",
    "build abc1234 · save v20 · Anki linked (add-on v4)",
    "Report #7",
  ].join("\n"));
  assertEquals(s.marked, [7]);
});

Deno.test("the alert's text is a short excerpt, and actions or saves never go out", () => {
  const t = alertText(row(8, "broken", "x".repeat(5000), { ...GAME_META, save: "v2|SECRET-SAVE" }));
  assert(t.length < 600, `${t.length}`);
  assert(!t.includes("SECRET-SAVE") && !t.includes("place"));
  assertStringIncludes(t, "…");
});

Deno.test("an add-on report says so, with its last error", () => {
  const t = alertText(row(9, "broken", "sync fails", { source: "anki-addon", addon_version: 4, last_error: "timed out" }));
  assertStringIncludes(t, "From the Anki add-on v4");
  assertStringIncludes(t, "Last error: timed out");
});

Deno.test("ideas, improvements and already-sent alerts are not sent one by one", async () => {
  const s = setup({ rows: [row(1, "idea", "more walls"), row(2, "better", "bigger buttons"), row(3, "broken", "x", {}, "2026-12-03T10:01:00Z")] });
  for (const id of [1, 2, 3]) {
    const res = await call(s.d, { mode: "alert", id });
    assertEquals(res.status, 200);
    assertEquals((await res.json()).sent, 0);
  }
  assertEquals(s.sent.length, 0);
  assertEquals(s.marked, []);
});

Deno.test("the daily digest carries every unsent report, then marks them", async () => {
  const s = setup({ rows: [row(1, "idea", "more walls", { keep: 3 }), row(2, "better", "bigger buttons"), row(4, "broken", "alert that failed")] });
  const res = await call(s.d, { mode: "digest" });
  assertEquals(await res.json(), { ok: true, sent: 3 });
  assertEquals(s.sent.length, 1);
  const t = s.sent[0].body.text;
  assertStringIncludes(t, "📬 Stonehaven feedback digest: 1 idea, 1 could be better, 1 broken (alert missed)");
  assertStringIncludes(t, "💡 #1 · Keep 3: more walls");
  assertStringIncludes(t, "🛠 #2: bigger buttons");
  assertEquals(s.marked, [1, 2, 4]);
  // Nothing new: nothing sent the next day.
  const again = await call(s.d, { mode: "digest" });
  assertEquals(await again.json(), { ok: true, sent: 0 });
  assertEquals(s.sent.length, 1);
});

Deno.test("a long digest splits under Telegram's limit and every report appears once", () => {
  const rows = Array.from({ length: 60 }, (_, i) => row(i + 1, i % 2 ? "idea" : "better", "word ".repeat(80)));
  const parts = digestTexts(rows);
  assert(parts.length > 1);
  for (const p of parts) assert(p.text.length <= MAX_MESSAGE + 300, `${p.text.length}`);
  assertEquals(parts.flatMap((p) => p.ids), rows.map((r) => r.id));
});

Deno.test("missing Telegram secrets: nothing is sent, the reply names what's missing, never a value", async () => {
  const envs: Record<string, string>[] = [{ NOTIFY_FEEDBACK_SECRET: SECRET }, { NOTIFY_FEEDBACK_SECRET: SECRET, TELEGRAM_BOT_TOKEN: TOKEN }, { NOTIFY_FEEDBACK_SECRET: SECRET, TELEGRAM_CHAT_ID: "42" }];
  for (const env of envs) {
    const s = setup({ env, rows: [row(7, "broken", "x")] });
    const res = await call(s.d, { mode: "alert", id: 7 });
    assertEquals(res.status, 503);
    const body = JSON.stringify(await res.json());
    assertStringIncludes(body, "not set up");
    assert(!body.includes(TOKEN) && !s.logs.join().includes(TOKEN));
    assertEquals(s.sent.length, 0);
    assertEquals(s.marked, []);
  }
});

Deno.test("no shared secret configured, or the wrong one: refused before anything else", async () => {
  const unset = setup({ env: { TELEGRAM_BOT_TOKEN: TOKEN, TELEGRAM_CHAT_ID: "42" }, rows: [row(7, "broken", "x")] });
  assertEquals((await call(unset.d, { mode: "alert", id: 7 }, "")).status, 500);
  const wrong = setup({ rows: [row(7, "broken", "x")] });
  assertEquals((await call(wrong.d, { mode: "alert", id: 7 }, "nope")).status, 401);
  assertEquals((await call(wrong.d, { mode: "test" }, SECRET.slice(0, -1) + "X")).status, 401);
  assertEquals((await call(wrong.d, {}, SECRET, "GET")).status, 405);
  assertEquals(unset.sent.length + wrong.sent.length, 0);
});

Deno.test("Telegram failing: the alert stays unmarked (the digest retries it) and the token never leaks", async () => {
  for (const opts of [{ status: 400 }, { throws: true }]) {
    const s = setup({ ...opts, rows: [row(7, "broken", "x")] });
    const res = await call(s.d, { mode: "alert", id: 7 });
    assertEquals(res.status, 502);
    const body = JSON.stringify(await res.json());
    assert(!body.includes(TOKEN), body);
    assert(!s.logs.join("\n").includes(TOKEN), s.logs.join("\n"));
    assertEquals(s.marked, []);
  }
});

Deno.test("a test message, and bad requests", async () => {
  const s = setup();
  assertEquals(await (await call(s.d, { mode: "test" })).json(), { ok: true, sent: 1 });
  assertStringIncludes(s.sent[0].body.text, "test message");
  assertEquals((await call(s.d, { mode: "alert", id: "x" })).status, 400);
  assertEquals((await call(s.d, { mode: "alert", id: 999 })).status, 404);
  assertEquals((await call(s.d, { mode: "boom" })).status, 400);
  assertEquals(s.sent.length, 1);
});

Deno.test("excerpt keeps one line and cuts with an ellipsis", () => {
  assertEquals(excerpt("  a\n\tb  ", 10), "a b");
  assertEquals(excerpt("abcdefghij", 5), "abcd…");
  assertEquals(excerpt(null, 5), "");
});

// Save checks (017_save_sanity.sql): the daily "saves" digest.
const flag = (id: number, reason: string, refused: boolean, n = 1, detail: unknown = {}): Flag =>
  ({ id, player_id: `aaaa${id}bbbb-0000-4000-8000-000000000001`, day: "2026-12-04", reason, refused, detail, n });

Deno.test("the saves digest sends every unsent flag, refusals first, then marks them", async () => {
  const s = setup();
  const flags = [flag(1, "gold_over_cap", false, 3, { gold: 999999999, cap: 1450000, keep: 5 }), flag(2, "older_client", true)];
  const marked: number[] = [];
  s.d.store.unsentFlags = () => Promise.resolve(flags.filter((f) => !marked.includes(f.id)));
  s.d.store.markFlags = (ids) => {
    marked.push(...ids);
    return Promise.resolve();
  };
  const res = await call(s.d, { mode: "saves" });
  assertEquals(await res.json(), { ok: true, sent: 2 });
  assertEquals(s.sent.length, 1);
  const text = s.sent[0].body.text;
  assert(text.startsWith("🛡 Stonehaven save checks: 2 players, 1 refused, 1 flagged"), text);
  assert(text.indexOf("⛔ refused: old game build over a newer save") < text.indexOf("🚩 Gold over every cap ×3"), text);
  assertStringIncludes(text, '{"gold":999999999,"cap":1450000,"keep":5}');
  assertEquals(marked.sort(), [1, 2]);
  // Nothing new: nothing is sent.
  assertEquals(await (await call(s.d, { mode: "saves" })).json(), { ok: true, sent: 0 });
  assertEquals(s.sent.length, 1);
});

Deno.test("a long saves digest splits under Telegram's limit, each flag once", () => {
  const rows = Array.from({ length: 80 }, (_, i) => flag(i + 1, "level_over_max", false, 1, { barracks: 40, keep: 5, pad: "x".repeat(100) }));
  const msgs = flagTexts(rows);
  assert(msgs.length > 1);
  assert(msgs.every((m) => m.text.length <= MAX_MESSAGE));
  assertEquals(msgs.flatMap((m) => m.ids).sort((a, b) => a - b), rows.map((r) => r.id));
});
