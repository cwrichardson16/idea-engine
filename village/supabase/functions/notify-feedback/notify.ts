// notify-feedback's logic (index.ts wires it to Deno, the database and Telegram).
// Called only by the database (014_feedback.sql, pg_net), with the shared secret header:
//   {mode: "alert", id}  a 'broken' report: one Telegram message now (then notified_at is set)
//   {mode: "digest"}     the daily job: every report not yet sent from the last 7 days (ideas,
//                        "could be better", and any alert that failed), in one or more messages
//   {mode: "test"}       one test message (FEEDBACK-LAUNCH.md "Send one test alert")
//   {mode: "saves"}      the daily save-check digest (017_save_sanity.sql): every save_flags
//                        row not yet sent from the last 7 days, refused uploads first
// Secrets: NOTIFY_FEEDBACK_SECRET (the header's value), TELEGRAM_BOT_TOKEN, TELEGRAM_CHAT_ID.
// Missing any: nothing is sent and the reply says which is missing (by name, never a value).
// Telegram gets plain text (no parse mode), so a player's words can't format or link anything.

// deno-lint-ignore no-explicit-any
type Any = any;

export type Row = { id: number; kind: string; text: string; meta: Any; at: string; notified_at: string | null };
export interface Store {
  get(id: number): Promise<Row | null>;
  /** Not yet sent, made after `sinceIso`, oldest first. */
  unsent(sinceIso: string): Promise<Row[]>;
  mark(ids: number[]): Promise<void>;
  /** Save-check flags not yet sent, last seen after `sinceIso`, oldest first. */
  unsentFlags?(sinceIso: string): Promise<Flag[]>;
  markFlags?(ids: number[]): Promise<void>;
}
/** A save_flags row (017_save_sanity.sql). */
export type Flag = { id: number; player_id: string; day: string; reason: string; refused: boolean; detail: Any; n: number };
export interface Deps {
  env: (name: string) => string | undefined;
  fetch: typeof fetch;
  store: Store;
  now: () => number;
  log: (msg: string) => void;
}

const TELEGRAM = "https://api.telegram.org";
/** Telegram's limit is 4,096 characters a message; stay under it. */
export const MAX_MESSAGE = 3900;
const DIGEST_DAYS = 7;

function json(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });
}
function same(a: string, b: string) {
  if (a.length !== b.length) return false;
  let x = 0;
  for (let i = 0; i < a.length; i++) x |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return x === 0;
}

/** One line, at most `n` characters (an ellipsis when cut). */
export function excerpt(s: unknown, n: number): string {
  const one = String(s ?? "").replace(/\s+/g, " ").trim();
  return one.length <= n ? one : one.slice(0, n - 1).trimEnd() + "…";
}

const KIND: Record<string, [string, string]> = {
  broken: ["🔴", "Something's broken"],
  idea: ["💡", "Idea"],
  better: ["🛠", "Could be better"],
};
const label = (k: string) => KIND[k] ?? ["•", k];

function str(v: unknown, max = 40): string | null {
  if (v === null || v === undefined || v === "") return null;
  if (typeof v !== "string" && typeof v !== "number" && typeof v !== "boolean") return null;
  return excerpt(String(v), max);
}

/** The context line(s) from a report's meta: Keep, screen, device, build. */
export function context(meta: Any): string[] {
  const m = meta && typeof meta === "object" ? meta : {};
  if (m.source === "anki-addon") {
    const out = [`From the Anki add-on v${str(m.addon_version) ?? "?"}`];
    const err = str(m.last_error, 200);
    if (err) out.push(`Last error: ${err}`);
    return out;
  }
  const a = [
    str(m.keep) !== null ? `Keep ${str(m.keep)}` : null,
    str(m.screen) !== null ? `screen ${str(m.screen)}` : null,
    str(m.screen_size),
    str(m.gpu_tier) !== null ? `GPU ${str(m.gpu_tier)}` : null,
  ].filter(Boolean);
  const srv = m.server && typeof m.server === "object" ? m.server : null;
  const anki = srv
    ? (srv.anki_linked ? `Anki linked${str(srv.addon_version) ? ` (add-on v${str(srv.addon_version)})` : ""}` : "Anki not linked")
    : null;
  const b = [
    str(m.build) !== null ? `build ${str(m.build)}` : null,
    str(m.save_contract) !== null ? `save v${str(m.save_contract)}` : null,
    anki,
  ].filter(Boolean);
  return [a.join(" · "), b.join(" · ")].filter((l) => l.length > 0);
}

export function alertText(r: Row): string {
  const [icon, name] = label(r.kind);
  return [
    `${icon} Stonehaven: ${name.toLowerCase()}`,
    `"${excerpt(r.text, 300)}"`,
    ...context(r.meta),
    `Report #${r.id}`,
  ].join("\n");
}

/** The digest as messages under Telegram's limit, and the ids each one carries. */
export function digestTexts(rows: Row[]): { text: string; ids: number[] }[] {
  if (rows.length === 0) return [];
  const count = (k: string) => rows.filter((r) => r.kind === k).length;
  const parts = [
    count("idea") ? `${count("idea")} idea${count("idea") === 1 ? "" : "s"}` : null,
    count("better") ? `${count("better")} could be better` : null,
    count("broken") ? `${count("broken")} broken (alert missed)` : null,
  ].filter(Boolean);
  const head = `📬 Stonehaven feedback digest: ${parts.join(", ")}`;
  const out: { text: string; ids: number[] }[] = [];
  let cur = { text: head, ids: [] as number[] };
  for (const r of rows) {
    const [icon] = label(r.kind);
    const keep = r.meta && typeof r.meta === "object" && str(r.meta.keep) !== null ? ` · Keep ${str(r.meta.keep)}` : "";
    const line = `\n\n${icon} #${r.id}${keep}: ${excerpt(r.text, 280)}`;
    if (cur.text.length + line.length > MAX_MESSAGE && cur.ids.length > 0) {
      out.push(cur);
      cur = { text: "📬 Stonehaven feedback digest (continued)", ids: [] };
    }
    cur.text += line;
    cur.ids.push(r.id);
  }
  out.push(cur);
  return out;
}

const REASON: Record<string, string> = {
  size: "too big",
  shape: "not a readable village",
  keep_count: "not exactly one Keep",
  contract_newer: "save contract newer than the server",
  older_client: "old game build over a newer save",
  gold_over_cap: "Gold over every cap",
  grain_over_cap: "Grain over every cap",
  crowns_high: "Crowns over 100,000",
  level_over_max: "levels over the Keep's max",
  count_over_keep: "more buildings than the Keep allows",
  hero_over_cap: "hero over the Keep's cap",
  shrink: "village shrank 80%+ (old save kept)",
  keep_down: "Keep level went down (old save kept)",
};

/** The save-check digest as messages under Telegram's limit, and the ids each carries. */
export function flagTexts(rows: Flag[]): { text: string; ids: number[] }[] {
  if (rows.length === 0) return [];
  const sorted = [...rows].sort((a, b) => Number(b.refused) - Number(a.refused) || a.id - b.id);
  const players = new Set(rows.map((r) => r.player_id)).size;
  const refused = rows.filter((r) => r.refused).length;
  const head = `🛡 Stonehaven save checks: ${players} player${players === 1 ? "" : "s"}, ` +
    `${refused} refused, ${rows.length - refused} flagged (BACKUPS.md "Save checks")`;
  const out: { text: string; ids: number[] }[] = [];
  let cur = { text: head, ids: [] as number[] };
  for (const r of sorted) {
    const what = REASON[r.reason] ?? r.reason;
    const times = r.n > 1 ? ` ×${r.n}` : "";
    const detail = r.detail && typeof r.detail === "object" ? excerpt(JSON.stringify(r.detail), 160) : "";
    const line = `\n\n${r.refused ? "⛔ refused:" : "🚩"} ${what}${times} · player ${String(r.player_id).slice(0, 8)} · ${r.day}` +
      (detail && detail !== "{}" ? `\n${detail}` : "");
    if (cur.text.length + line.length > MAX_MESSAGE && cur.ids.length > 0) {
      out.push(cur);
      cur = { text: "🛡 Stonehaven save checks (continued)", ids: [] };
    }
    cur.text += line;
    cur.ids.push(r.id);
  }
  out.push(cur);
  return out;
}

/** Sends one message. Never lets the token reach a log or a reply. */
async function send(d: Deps, token: string, chat: string, text: string): Promise<string | null> {
  const scrub = (s: string) => s.split(token).join("***");
  try {
    const res = await d.fetch(`${TELEGRAM}/bot${token}/sendMessage`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ chat_id: chat, text, disable_web_page_preview: true }),
    });
    if (res.ok) return null;
    let why = "";
    try {
      why = String((await res.json())?.description ?? "");
    } catch { /* not json */ }
    return scrub(`telegram answered ${res.status}${why ? `: ${excerpt(why, 120)}` : ""}`);
  } catch (e) {
    return scrub(`telegram unreachable: ${excerpt((e as Error)?.message ?? e, 160)}`);
  }
}

export async function handle(req: Request, d: Deps): Promise<Response> {
  if (req.method !== "POST") return json({ error: "POST only" }, 405);
  const secret = d.env("NOTIFY_FEEDBACK_SECRET") ?? "";
  if (!secret) {
    d.log("NOTIFY_FEEDBACK_SECRET is not set; refusing every call");
    return json({ error: "not set up: NOTIFY_FEEDBACK_SECRET missing" }, 500);
  }
  if (!same(req.headers.get("x-notify-secret") ?? "", secret)) return json({ error: "who are you?" }, 401);
  let body: Any = {};
  try {
    body = await req.json();
  } catch { /* empty */ }
  if (typeof body !== "object" || body === null) body = {};

  const token = d.env("TELEGRAM_BOT_TOKEN") ?? "";
  const chat = d.env("TELEGRAM_CHAT_ID") ?? "";
  const missing = [!token && "TELEGRAM_BOT_TOKEN", !chat && "TELEGRAM_CHAT_ID"].filter(Boolean);
  if (missing.length) {
    d.log(`not sending: ${missing.join(" and ")} not set`);
    return json({ error: `not set up: ${missing.join(", ")} missing` }, 503);
  }

  if (body.mode === "test") {
    const err = await send(d, token, chat, "✅ Stonehaven feedback alerts work. (test message)");
    if (err) d.log(err);
    return err ? json({ error: err }, 502) : json({ ok: true, sent: 1 });
  }

  if (body.mode === "alert") {
    const id = Number(body.id);
    if (!Number.isSafeInteger(id) || id <= 0) return json({ error: "bad id" }, 400);
    const row = await d.store.get(id);
    if (!row) return json({ error: "no such report" }, 404);
    if (row.notified_at) return json({ ok: true, sent: 0, skipped: "already sent" });
    if (row.kind !== "broken") return json({ ok: true, sent: 0, skipped: "goes in the digest" });
    const err = await send(d, token, chat, alertText(row));
    if (err) {
      // Not marked: the daily digest carries it instead.
      d.log(`alert #${id}: ${err}`);
      return json({ error: err }, 502);
    }
    await d.store.mark([id]);
    return json({ ok: true, sent: 1 });
  }

  if (body.mode === "digest") {
    const since = new Date(d.now() - DIGEST_DAYS * 86_400_000).toISOString();
    const rows = await d.store.unsent(since);
    let sent = 0;
    for (const m of digestTexts(rows)) {
      const err = await send(d, token, chat, m.text);
      if (err) {
        d.log(`digest: ${err}`);
        return json({ error: err, sent }, 502);
      }
      await d.store.mark(m.ids);
      sent += m.ids.length;
    }
    return json({ ok: true, sent });
  }

  if (body.mode === "saves") {
    if (!d.store.unsentFlags || !d.store.markFlags) return json({ error: "no save flags store" }, 500);
    const since = new Date(d.now() - DIGEST_DAYS * 86_400_000).toISOString();
    const rows = await d.store.unsentFlags(since);
    let sent = 0;
    for (const m of flagTexts(rows)) {
      const err = await send(d, token, chat, m.text);
      if (err) {
        d.log(`saves digest: ${err}`);
        return json({ error: err, sent }, 502);
      }
      await d.store.markFlags(m.ids);
      sent += m.ids.length;
    }
    return json({ ok: true, sent });
  }

  return json({ error: "unknown mode" }, 400);
}
