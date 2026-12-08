// Stonehaven: the Anki link (v3: minutes + queue cleared; ANTICHEAT.md Design B).
//  make     game, bearer token          → {code}: one-time 8-letter pairing code, 10 minutes (a new one replaces the old)
//  pair     add-on, {code, utc_offset_min, rollover_hour, snapshot, baseline, coll?}
//                                       → {device_key, paired_ms, pair_day, count_from_ms}: long-lived key (only a salted
//                                         hash is stored); revokes older keys, resets the card ledger. count_from_ms is the
//                                         start of pair_day on the player's FIRST link when no other player ever linked this
//                                         collection (`coll`, a hash the add-on sends), else paired_ms (re-pairs, relinks)
//  qr_start add-on (not linked)         → {token, poll, expires_ms}: a one-time QR token (5 minutes) and a poll secret
//  qr_claim game, bearer token, {token} → {ok}: the phone's account claims the QR token (single use, after the game asks)
//  qr_poll  add-on, {poll}              → {waiting} | {code}: once claimed, a pairing code for that account (the
//                                         add-on then pairs as with a typed code); the QR row is deleted
//  snapshot add-on, {key, snapshot}     → more snapshot cards, only before the first review batch
//  reviews  add-on, {key, anki_day, utc_offset_min, rollover_hour, reviews, due_list, held_list, past_due}
//                                       → stores ledger rows (idempotent on revlog id), applies every v3 rule,
//                                         recomputes the touched days and writes `events` rows the game applies;
//                                         the reply also carries the Anki panel's player, wallet and builders
//                                         (panel_view.ts: read-only, from the last cloud save + unapplied events)
//  state    game, bearer token          → today's credited minutes, "counted X of Y minutes", chests, queue, streak,
//                                         today's counted cards and card chests (card_tiers: the thresholds this
//                                         player can open, 3 free / 5 Pro; card_chests: those opened today)
//  report   add-on, {key, text, last_error?, addon_version?}
//                                       → {ok, id}: a "Report a problem" from Anki's Tools menu, filed in
//                                         bug_reports as 'broken' (014_feedback.sql caps it at 5 a day)
// Every add-on call may carry addon_version (v4+); pair, snapshot, reviews and report record it, with
// the time, in anki_links.info (addon_version, addon_seen_ms). Unset means v3 or older.
// Wrong codes/keys: 10 per hour per address. One batch per device every 20 s, at most 2,000 rows.
// Test mode (only where public.anki_config holds 'test_secret'): header x-anki-test lets the caller set the
// server clock (x-anki-now), the rate-limit address (x-anki-ip) and skip the 20 s gap (x-anki-norate);
// action test_cleanup deletes the given test players. Never put a test_secret row on production.
import { createClient } from "npm:@supabase/supabase-js@2";
import {
  type Card, type DayIn, type Row, capMin, CARD_TIERS, cardTiers, DAY_MS, EARLY_MAX_MS, linkDayStart, run, TIERS_MIN,
} from "./engine.ts";
import { cardColumnsReady, gateCardPayout } from "./cards_gate.ts";
import { loadPanel } from "./panel_view.ts";

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "authorization, apikey, content-type, x-client-info",
  "Access-Control-Allow-Methods": "POST, OPTIONS",
};
const LETTERS = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";
const WRONG_PER_HOUR = 10;
const CODE_MS = 10 * 60_000;
const QR_MS = 5 * 60_000; // a QR token lives 5 minutes; the add-on shows a fresh one after that
const QR_PER_HOUR = 30; // QR tokens per address per hour
const BATCH_GAP_MS = 20_000;
const PANEL_GAP_MS = 60_000; // the panel refresh (v6+): at most one per device per minute
const MAX_ROWS = 2_000;
const MAX_DUE = 30_000;
const MAX_SNAPSHOT = 50_000;
const HEX32 = /^[0-9a-f]{32}$/;

function json(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), { status, headers: { ...CORS, "Content-Type": "application/json" } });
}
async function sha256(s: string) {
  const d = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s));
  return Array.from(new Uint8Array(d)).map((b) => b.toString(16).padStart(2, "0")).join("");
}
function pick(n: number) {
  const r = crypto.getRandomValues(new Uint8Array(n));
  return Array.from(r).map((b) => LETTERS[b % LETTERS.length]).join("");
}
function b64url(bytes: Uint8Array) {
  return btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}
function same(a: string, b: string) {
  if (a.length !== b.length) return false;
  let x = 0;
  for (let i = 0; i < a.length; i++) x |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return x === 0;
}
const isInt = (v: unknown, lo = -Number.MAX_SAFE_INTEGER, hi = Number.MAX_SAFE_INTEGER) =>
  typeof v === "number" && Number.isInteger(v) && v >= lo && v <= hi;
/** The player's Anki day of an epoch-ms time. */
export const ankiDay = (ms: number, off: number, roll: number) =>
  Math.floor((ms / 1000 + off * 60 - roll * 3600) / 86400);
/** First epoch ms of Anki day `day`. */
export const dayStartMs = (day: number, off: number, roll: number) => (day * 86400 - off * 60 + roll * 3600) * 1000;
const HEX64 = /^[0-9a-f]{64}$/;
const TOKEN = /^[A-Za-z0-9_-]{16,64}$/;

// deno-lint-ignore no-explicit-any
type Any = any;

Deno.serve(async (req) => {
  if (req.method === "OPTIONS") return new Response("ok", { headers: CORS });
  if (req.method !== "POST") return json({ error: "POST only" }, 405);
  const admin = createClient(Deno.env.get("SUPABASE_URL")!, Deno.env.get("SUPABASE_SERVICE_ROLE_KEY")!, {
    auth: { persistSession: false },
  });
  let body: Any = {};
  try { body = await req.json(); } catch { /* empty */ }
  if (typeof body !== "object" || body === null) body = {};

  // Test mode: only when the database holds a test secret and the header matches it.
  let test = false;
  const testHeader = req.headers.get("x-anki-test");
  if (testHeader) {
    const { data } = await admin.from("anki_config").select("value").eq("key", "test_secret").maybeSingle();
    test = !!data?.value && data.value.length >= 32 && same(data.value, testHeader);
    if (!test) return json({ error: "test mode is off" }, 403);
  }
  const fakeNow = Number(req.headers.get("x-anki-now"));
  const now = test && Number.isFinite(fakeNow) && fakeNow > 0 ? fakeNow : Date.now();
  const ip = "anki:" + (test && req.headers.get("x-anki-ip")
    ? req.headers.get("x-anki-ip")!
    : (req.headers.get("x-forwarded-for") ?? "unknown").split(",")[0].trim());
  const noRate = test && req.headers.get("x-anki-norate") === "1";

  const bearerUser = async () => {
    const token = (req.headers.get("authorization") ?? "").replace(/^Bearer\s+/i, "");
    const { data: who, error } = await admin.auth.getUser(token);
    return error || !who.user ? null : who.user.id;
  };
  const tooManyWrong = async () => {
    const since = new Date(Date.now() - 3_600_000).toISOString();
    const { count } = await admin.from("restore_attempts").select("id", { count: "exact", head: true })
      .eq("who", ip).gte("at", since);
    return (count ?? 0) >= WRONG_PER_HOUR;
  };
  const wrong = () => admin.from("restore_attempts").insert({ who: ip });
  // Device key "<uuid>.<secret>" → the device row, or null.
  const device = async (key: unknown) => {
    if (typeof key !== "string" || key.length > 200) return null;
    const [id, secret] = key.split(".");
    if (!id || !secret || !/^[0-9a-f-]{36}$/.test(id)) return null;
    const { data } = await admin.from("anki_devices").select("id, player_id, salt, key_hash, revoked, last_batch_ms")
      .eq("id", id).maybeSingle();
    if (!data || data.revoked) return null;
    return same(await sha256(data.salt + secret), data.key_hash) ? data : null;
  };

  // The add-on's version (v4+ sends it), recorded on the link; best effort, never fails a call.
  const addonVersion = isInt(body.addon_version, 1, 100_000) ? body.addon_version as number : null;
  const seenAddon = async (player: string) => {
    if (addonVersion === null) return;
    try {
      await admin.rpc("anki_addon_seen", { p_player: player, p_version: addonVersion, p_ms: Date.now() });
    } catch { /* 014 not applied yet: nothing recorded */ }
  };

  // A one-time 8-letter pairing code for a player (a new one replaces the old).
  const makeCode = async (player: string) => {
    const code = pick(8);
    const salt = pick(16);
    const { error } = await admin.from("anki_codes").upsert({
      player_id: player, salt, code_hash: await sha256(salt + code), expires_ms: now + CODE_MS,
    });
    return error ? null : code;
  };

  if (body.action === "make") {
    const me = await bearerUser();
    if (!me) return json({ error: "sign in first" }, 401);
    const code = await makeCode(me);
    if (!code) return json({ error: "could not make a code" }, 500);
    return json({ code, expires_ms: now + CODE_MS });
  }

  // Easy linking: Anki shows a QR code holding a game link with a one-time token; the phone's game
  // asks "Link this Anki to your village?" and claims it; the add-on's poll then gets a pairing code.
  if (body.action === "qr_start") {
    const { count } = await admin.from("anki_qr").select("id", { count: "exact", head: true })
      .eq("who", ip).gt("created_ms", now - 3_600_000);
    if ((count ?? 0) >= QR_PER_HOUR) return json({ error: "too many link codes, wait an hour" }, 429);
    await admin.from("anki_qr").delete().lt("expires_ms", now - 3_600_000);
    const token = b64url(crypto.getRandomValues(new Uint8Array(16)));
    const poll = b64url(crypto.getRandomValues(new Uint8Array(32)));
    const { error } = await admin.from("anki_qr").insert({
      token_hash: await sha256("t:" + token), poll_hash: await sha256("p:" + poll), who: ip,
      created_ms: now, expires_ms: now + QR_MS,
    });
    if (error) return json({ error: "could not make a link code" }, 500);
    return json({ token, poll, expires_ms: now + QR_MS });
  }

  if (body.action === "qr_claim") {
    const me = await bearerUser();
    if (!me) return json({ error: "sign in first" }, 401);
    if (await tooManyWrong()) return json({ error: "too many wrong link codes, wait an hour" }, 429);
    const token = String(body.token ?? "");
    let ok = false;
    if (TOKEN.test(token)) {
      const { data } = await admin.from("anki_qr").update({ player_id: me, claimed_ms: now })
        .eq("token_hash", await sha256("t:" + token)).is("player_id", null).gt("expires_ms", now).select("id");
      ok = (data ?? []).length === 1;
    }
    if (!ok) {
      await wrong();
      return json({ error: "That Anki link has expired or was already used. Scan the fresh QR code Anki shows." }, 404);
    }
    return json({ ok: true });
  }

  if (body.action === "qr_poll") {
    const poll = String(body.poll ?? "");
    if (!TOKEN.test(poll)) return json({ error: "bad poll" }, 400);
    const { data: q } = await admin.from("anki_qr").select("id, player_id, expires_ms")
      .eq("poll_hash", await sha256("p:" + poll)).maybeSingle();
    if (!q || (!q.player_id && Number(q.expires_ms) <= now)) return json({ expired: true }, 404);
    if (!q.player_id) return json({ waiting: true, expires_ms: Number(q.expires_ms) });
    // Single use: only the poll that deletes the row gets the code.
    const { data: gone } = await admin.from("anki_qr").delete().eq("id", q.id).select("id");
    if ((gone ?? []).length !== 1) return json({ expired: true }, 404);
    const code = await makeCode(q.player_id);
    if (!code) return json({ error: "could not make a code" }, 500);
    return json({ ok: true, code });
  }

  if (body.action === "state") {
    const me = await bearerUser();
    if (!me) return json({ error: "sign in first" }, 401);
    return json(await state(admin, me, now, body));
  }

  if (body.action === "test_cleanup") {
    if (!test) return json({ error: "test mode is off" }, 403);
    const ids: string[] = Array.isArray(body.players) ? body.players.filter((x: unknown) => typeof x === "string") : [];
    let gone = 0;
    for (const id of ids.slice(0, 100)) {
      const { data: u } = await admin.auth.admin.getUserById(id);
      if (!u.user?.email?.endsWith("@players.grandrounds.invalid")) continue;
      const { error } = await admin.auth.admin.deleteUser(id);
      if (!error) gone++;
    }
    await admin.from("restore_attempts").delete().eq("who", ip);
    return json({ ok: true, deleted: gone });
  }

  if (body.action === "pair") {
    if (await tooManyWrong()) return json({ error: "too many wrong codes, wait an hour" }, 429);
    const code = String(body.code ?? "").toUpperCase().replace(/[^A-Z0-9]/g, "");
    let player: string | null = null;
    if (code.length === 8) {
      const { data: rows } = await admin.from("anki_codes").select("player_id, salt, code_hash").gt("expires_ms", now);
      for (const r of rows ?? []) {
        if (same(await sha256(r.salt + code), r.code_hash)) { player = r.player_id; break; }
      }
    }
    if (!player) {
      await wrong();
      return json({ error: "that code isn't valid any more (get a new one in the game)" }, 404);
    }
    const off = isInt(body.utc_offset_min, -840, 840) ? body.utc_offset_min : 0;
    const roll = isInt(body.rollover_hour, 0, 23) ? body.rollover_hour : 4;
    const snap = cleanSnapshot(body.snapshot);
    if (snap === null) return json({ error: "bad snapshot" }, 400);
    const pairDay = ankiDay(now, off, roll);
    const coll = typeof body.coll === "string" && HEX64.test(body.coll) ? body.coll : null;
    const info: Record<string, unknown> = { snapshot_cards: snap.length };
    if (snap.length > 20_000) info.snapshot_big = true;
    const front = snap.filter((c) => (c[4] as number) < pairDay + 3).length;
    if (snap.length >= 20 && front / snap.length > 0.3) info.snapshot_front = true;
    const secretBytes = crypto.getRandomValues(new Uint8Array(32));
    const secret = b64url(secretBytes);
    const salt = pick(16);
    if (!coll) info.no_coll = true;
    if (addonVersion !== null) {
      info.addon_version = addonVersion;
      info.addon_seen_ms = Date.now();
    }
    const { data: res, error } = await admin.rpc("anki_pair_v2", {
      p_player: player, p_salt: salt, p_key_hash: await sha256(salt + secret), p_now: now, p_day: pairDay,
      p_offset: off, p_rollover: roll, p_baseline: cleanBaseline(body.baseline), p_cards: snap, p_info: info,
      p_coll: coll, p_day_start: linkDayStart(now, dayStartMs(pairDay, off, roll)),
    });
    if (error || !res?.device) return json({ error: "could not pair" }, 500);
    const countFrom = Number(res.count_from_ms);
    return json({ ok: true, device_key: `${res.device}.${secret}`, paired_ms: now, pair_day: pairDay, count_from_ms: countFrom, info });
  }

  if (body.action === "panel") {
    // The Anki panel's refresh (add-on v6+): village numbers and today's counts without sending reviews. Read-only
    // apart from the "add-on last seen" stamp, which is also its limiter. Never touches last_batch_ms.
    const dev = await device(body.key);
    if (!dev) {
      if (await tooManyWrong()) return json({ error: "too many wrong keys, wait an hour" }, 429);
      await wrong();
      return json({ error: "this add-on isn't paired any more (pair again from the game)" }, 401);
    }
    if (addonVersion === null) return json({ error: "addon_version required" }, 400);
    const { data: link } = await admin.from("anki_links").select("utc_offset_min, rollover_hour, info")
      .eq("player_id", dev.player_id).maybeSingle();
    if (!link) return json({ error: "this add-on isn't paired any more (pair again from the game)" }, 401);
    // Checked before seenAddon writes the stamp (a real send stamps it too: a refresh right after one is refused).
    const seen = Number(link.info?.addon_seen_ms ?? 0);
    const since = Date.now() - (Number.isFinite(seen) ? seen : 0);
    if (!noRate && since >= 0 && since < PANEL_GAP_MS) {
      return json({ error: "slow down: one refresh a minute", retry_ms: PANEL_GAP_MS - since }, 429);
    }
    await seenAddon(dev.player_id);
    const today = ankiDay(now, link.utc_offset_min, link.rollover_hour);
    const { data: t } = await admin.from("anki_days").select("*").eq("player_id", dev.player_id).eq("day", today)
      .maybeSingle();
    return json({
      ok: true, server_day: today, today: t ? summary(t) : null,
      ...(await loadPanel(admin, dev.player_id, now, today)),
    });
  }

  if (body.action === "snapshot" || body.action === "reviews") {
    // A valid key is never throttled by other people's wrong keys on the same address.
    const dev = await device(body.key);
    if (!dev) {
      if (await tooManyWrong()) return json({ error: "too many wrong keys, wait an hour" }, 429);
      await wrong();
      return json({ error: "this add-on isn't paired any more (pair again from the game)" }, 401);
    }
    await seenAddon(dev.player_id);
    if (body.action === "snapshot") {
      const snap = cleanSnapshot(body.snapshot);
      if (snap === null) return json({ error: "bad snapshot" }, 400);
      const { data: n, error } = await admin.rpc("anki_snapshot_more", { p_player: dev.player_id, p_cards: snap });
      if (error) return json({ error: "could not store" }, 500);
      if (n === -1) return json({ error: "snapshot is closed after the first reviews" }, 409);
      return json({ ok: true, added: n });
    }
    const real = Date.now();
    if (!noRate && real - Number(dev.last_batch_ms) < BATCH_GAP_MS) {
      return json({ error: "slow down: one batch every 20 seconds", retry_ms: BATCH_GAP_MS - (real - Number(dev.last_batch_ms)) }, 429);
    }
    await admin.from("anki_devices").update({ last_batch_ms: real }).eq("id", dev.id);
    for (let attempt = 0; attempt < 3; attempt++) {
      const res = await reviews(admin, dev.player_id, dev.id, now, body);
      if (res !== "conflict") return res;
    }
    return json({ error: "busy, try again" }, 503);
  }

  if (body.action === "report") {
    const dev = await device(body.key);
    if (!dev) {
      if (await tooManyWrong()) return json({ error: "too many wrong keys, wait an hour" }, 429);
      await wrong();
      return json({ error: "this add-on isn't linked any more (link it again from the game)" }, 401);
    }
    await seenAddon(dev.player_id);
    const text = typeof body.text === "string" ? body.text.replace(/\s+/g, " ").trim() : "";
    if (!text) return json({ error: "say what went wrong first" }, 400);
    if (text.length > 2000) return json({ error: "keep it under 2,000 characters" }, 400);
    const meta: Record<string, unknown> = { source: "anki-addon" };
    if (addonVersion !== null) meta.addon_version = addonVersion;
    if (typeof body.last_error === "string" && body.last_error.trim()) meta.last_error = body.last_error.trim().slice(0, 500);
    const { data, error } = await admin.from("bug_reports")
      .insert({ player_id: dev.player_id, text, kind: "broken", meta }).select("id").single();
    if (error) {
      // The 014 guard's limits read as sentences ("That's 5 reports from Anki today...").
      if (/reports (from Anki )?today/.test(error.message ?? "")) return json({ error: error.message }, 429);
      return json({ error: "could not file the report, try again later" }, 500);
    }
    return json({ ok: true, id: data.id });
  }

  return json({ error: "unknown action" }, 400);
});

/** [card, type, queue, ivl, due_day] rows, or null when malformed. */
function cleanSnapshot(s: unknown): (string | number)[][] | null {
  if (s == null) return [];
  if (!Array.isArray(s) || s.length > MAX_SNAPSHOT) return null;
  const out: (string | number)[][] = [];
  for (const c of s as Any[]) {
    if (!c || typeof c !== "object" || typeof c.card !== "string" || !HEX32.test(c.card)) return null;
    if (!isInt(c.type, 0, 3) || !isInt(c.queue, -3, 4) || !isInt(c.ivl, -1e9, 100_000) || !isInt(c.due_day, 0, 1_000_000)) return null;
    out.push([c.card, c.type, c.queue, c.ivl, c.due_day]);
  }
  return out;
}
/** {day: {reviews, seconds}} for at most 31 days; analysis only. */
function cleanBaseline(b: unknown) {
  if (!b || typeof b !== "object") return null;
  const out: Record<string, { reviews: number; seconds: number }> = {};
  for (const [d, v] of Object.entries(b as Record<string, Any>).slice(0, 31)) {
    if (!isInt(Number(d), 0, 1_000_000) || !v || typeof v !== "object") continue;
    const reviews = Number(v.reviews), seconds = Number(v.seconds);
    if (!Number.isFinite(reviews) || !Number.isFinite(seconds)) continue;
    out[String(Number(d))] = { reviews: Math.max(0, Math.min(Math.floor(reviews), 20_000)), seconds: Math.max(0, Math.min(Math.floor(seconds), 86_400)) };
  }
  return out;
}

async function load(admin: Any, player: string) {
  const { data, error } = await admin.rpc("anki_load", { p_player: player });
  if (error) throw new Error("load: " + error.message);
  return data as Any;
}

async function reviews(admin: Any, player: string, deviceId: string, now: number, body: Any): Promise<Response | "conflict"> {
  const s = await load(admin, player);
  const link = s.link;
  if (!link) return json({ error: "not paired" }, 401);
  const reviewsIn: Any[] = Array.isArray(body.reviews) ? body.reviews : [];
  if (reviewsIn.length > MAX_ROWS) return json({ error: `at most ${MAX_ROWS} rows per batch` }, 413);

  // Offset: fixed at pairing, may change once every 7 days (travel).
  let off: number = link.utc_offset_min;
  const roll: number = link.rollover_hour;
  let offsetChanged: number | null = null;
  const batchInfo: Record<string, unknown> = {};
  if (isInt(body.utc_offset_min, -840, 840) && body.utc_offset_min !== off) {
    const since = Number(link.offset_changed_ms ?? link.paired_ms);
    if (now - since >= 7 * DAY_MS) { off = body.utc_offset_min; offsetChanged = now; batchInfo.offset_changed = off; }
    else batchInfo.offset_locked = true;
  }
  const today = ankiDay(now, off, roll);
  if (!isInt(body.anki_day) || Math.abs(body.anki_day - today) > 1) {
    return json({ error: "your Anki day doesn't match the server's clock", server_day: today }, 400);
  }

  const paired = Number(link.paired_ms);
  // Rows count from the start of the link day on a first link (count_from_ms), else from pairing.
  const countFrom = Math.min(paired, Math.max(paired - EARLY_MAX_MS, Number(link.count_from_ms ?? paired)));
  const pairDay: number = link.pair_day;
  const existing = new Set<number>();
  const rows: Row[] = (s.reviews as Any[]).map((r) => {
    existing.add(Number(r[0]));
    return { id: Number(r[0]), card: r[1], type: r[2], ease: r[3], time_ms: r[4], ivl: r[5], last_ivl: r[6], factor: r[7],
      day: r[8], received_ms: Number(r[9]), batch: r[10], credited_ms: r[11], reason: r[12] };
  });
  const oldStatus = new Map(rows.map((r) => [r.id, `${r.credited_ms}|${r.reason}`]));
  const batch = Number(link.version) + 1;
  const fresh: Row[] = [];
  const refused: Record<string, number> = {};
  let dupes = 0;
  const refuse = (why: string) => { refused[why] = (refused[why] ?? 0) + 1; };
  const seen = new Set<number>();
  for (const r of reviewsIn) {
    if (!r || typeof r !== "object" || !isInt(r.id, 1) || typeof r.card !== "string" || !HEX32.test(r.card) ||
        !isInt(r.type, 0, 5) || !isInt(r.ease, 0, 4) || !isInt(r.time_ms, 0, 3_600_000) ||
        !isInt(r.ivl, -1e9, 1e6) || !isInt(r.last_ivl, -1e9, 1e6) || !(r.factor == null || isInt(r.factor, -1e6, 1e6))) {
      refuse("malformed"); continue;
    }
    if (existing.has(r.id) || seen.has(r.id)) { dupes++; continue; }
    if (r.id > now + 120_000) { refuse("future"); continue; }
    if (r.id < countFrom) { refuse("before_pairing"); continue; }
    seen.add(r.id);
    fresh.push({ id: r.id, card: r.card, type: r.type, ease: r.ease, time_ms: r.time_ms, ivl: r.ivl, last_ivl: r.last_ivl,
      factor: r.factor ?? 0, day: ankiDay(r.id, off, roll), received_ms: now, batch, credited_ms: 0, reason: null });
  }

  // Link-day rows from before pairing: never if another player's ledger already holds the same revlog row
  // (the same collection linked to a second account; the add-on's collection hash is the first check).
  // "The same row" is the revlog id (ms) AND its type, ease, answer time and interval: another player who
  // merely answered in the same millisecond is a coincidence, not a copy, and never blocks this one.
  // anki_claims keeps every link-day row ever accepted (unique per player) and is never cleared by a re-pair,
  // so an account that re-pairs (which empties its own ledger) still holds them against other accounts,
  // whatever hash the other add-on sends.
  const early = fresh.filter((r) => r.id < paired);
  if (early.length) {
    const print = (x: Any) => `${Number(x.id)}|${Number(x.type)}|${Number(x.ease)}|${Number(x.time_ms)}|${Number(x.ivl)}`;
    const taken = new Set<string>();
    for (let i = 0; i < early.length; i += 500) {
      const ids = early.slice(i, i + 500).map((r) => r.id);
      const cols = "id,type,ease,time_ms,ivl";
      const [a, b] = await Promise.all([
        admin.from("anki_reviews").select(cols).neq("player_id", player).in("id", ids),
        admin.from("anki_claims").select(cols).neq("player_id", player).in("id", ids),
      ]);
      if (a.error || b.error) return json({ error: "could not check" }, 500);
      for (const x of [...(a.data ?? []), ...(b.data ?? [])]) taken.add(print(x));
    }
    for (let i = fresh.length - 1; i >= 0; i--) {
      if (fresh[i].id < paired && taken.has(print(fresh[i]))) { fresh.splice(i, 1); refuse("claimed"); }
    }
    const kept = fresh.filter((r) => r.id < paired);
    for (let i = 0; i < kept.length; i += 500) {
      const { error } = await admin.from("anki_claims").upsert(
        kept.slice(i, i + 500).map((r) => ({ player_id: player, id: r.id, coll: link.coll ?? "", type: r.type, ease: r.ease,
          time_ms: r.time_ms, ivl: r.ivl, claimed_ms: now })),
        { onConflict: "player_id,id", ignoreDuplicates: true },
      );
      if (error) return json({ error: "could not save" }, 500);
    }
  }

  // Due lists: today's (anki_day) plus rebuilt lists for late past days.
  const due = new Map<number, { due: Set<string>; held: Set<string> }>();
  for (const [day, card, held] of s.due as [number, string, boolean][]) {
    let e = due.get(day);
    if (!e) due.set(day, (e = { due: new Set(), held: new Set() }));
    (held ? e.held : e.due).add(card);
  }
  const newDue: [number, string, boolean][] = [];
  let dueSeen = 0;
  const addDue = (day: unknown, list: unknown, held: boolean) => {
    if (!isInt(day) || (day as number) < pairDay || (day as number) > today + 1 || !Array.isArray(list)) return;
    let e = due.get(day as number);
    if (!e) due.set(day as number, (e = { due: new Set(), held: new Set() }));
    for (const c of list) {
      if (++dueSeen > MAX_DUE) return;
      if (typeof c !== "string" || !HEX32.test(c)) continue;
      const set = held ? e.held : e.due;
      if (!set.has(c)) { set.add(c); newDue.push([day as number, c, held]); }
    }
  };
  addDue(body.anki_day, body.due_list, false);
  addDue(body.anki_day, body.held_list, true);
  if (Array.isArray(body.past_due)) {
    for (const p of body.past_due.slice(0, 60)) {
      if (p && typeof p === "object" && isInt(p.day) && p.day < body.anki_day) {
        addDue(p.day, p.due_list, false);
        addDue(p.day, p.held_list, true);
      }
    }
  }
  if (dueSeen > MAX_DUE) return json({ error: `at most ${MAX_DUE} due cards per batch` }, 413);

  // Backfill info flag: rows for 3+ past days the server had nothing for.
  const knownDays = new Set(rows.map((r) => r.day));
  const backDays = new Set(fresh.filter((r) => r.day < today && !knownDays.has(r.day)).map((r) => r.day));
  if (backDays.size >= 3) batchInfo.backfill_days = backDays.size;

  const cards = new Map<string, Card>();
  for (const c of s.cards as Any[]) {
    cards.set(c[0], { card: c[0], origin: c[1], snap_type: c[2], snap_queue: c[3], snap_ivl: c[4], snap_due: c[5], first_day: c[6] });
  }
  const days = new Map<number, DayIn>();
  for (const d of s.days as Any[]) days.set(d.day, d);
  const out = run({
    pairDay, today, rows: [...rows, ...fresh], cards, due, days,
    budgetUsed: Number(s.budget?.[String(today)] ?? 0), weeks: new Set(s.weeks as number[]), lastStreak: link.streak,
    pro: link.pro === true, pairedMs: paired,
  });
  // Before migration 012 the commit can't remember paid cards: pay no card rewards at all, and record none
  // as paid (cards_gate.ts), so a check that fails for a moment only delays the payout to the next batch.
  gateCardPayout(out, days, await cardColumnsReady(admin));
  if (batchInfo.backfill_days) {
    for (const d of out.days) if (backDays.has(d.day) && !d.info.includes("backfill")) d.info.push("backfill");
  }

  const status: [number, number, string | null][] = [];
  for (const r of rows) {
    const st = out.status.get(r.id)!;
    if (`${st.credited_ms}|${st.reason}` !== oldStatus.get(r.id)) status.push([r.id, st.credited_ms, st.reason]);
  }
  const payload = {
    streak: out.streak,
    utc_offset_min: offsetChanged ? off : null,
    offset_changed_ms: offsetChanged,
    cards: out.newCards.map((c) => [c.card, c.origin, c.first_day]),
    reviews: fresh.map((r) => {
      const st = out.status.get(r.id)!;
      return [r.id, r.card, r.type, r.ease, r.time_ms, r.ivl, r.last_ivl, r.factor, r.day, r.received_ms, st.credited_ms, st.reason];
    }),
    status,
    due: newDue,
    days: out.days,
    budget: [today, out.budgetUsed],
    weeks: out.newWeeks,
    events: out.events,
    device: deviceId,
    received_ms: now,
    rows: reviewsIn.length,
    accepted: fresh.length,
    duplicates: dupes,
    refused: Object.values(refused).reduce((a, b) => a + b, 0),
    batch_info: { ...batchInfo, refused },
  };
  const { data: c, error } = await admin.rpc("anki_commit", { p_player: player, p_version: link.version, p: payload });
  if (error) return json({ error: "could not store: " + error.message }, 500);
  if (!c?.ok) return "conflict";
  const t = out.days.find((d) => d.day === today);
  return json({
    ok: true, accepted: fresh.length, duplicates: dupes, refused, info: batchInfo, server_day: today,
    events: out.events.length,
    today: t ? summary(t) : null,
    // The Anki panel (panel_view.ts): player, wallet, builders, streak, village news. Read-only.
    ...(await loadPanel(admin, player, now, today)),
  });
}

function summary(d: Any) {
  const credited = Math.floor(Number(d.credited_ms) / 60_000);
  const raw = Math.floor(Number(d.raw_ms) / 60_000);
  return {
    day: d.day, credited_min: credited, raw_min: raw, earned_min: Math.floor(Number(d.earned_ms) / 60_000),
    released_min: Math.floor(Number(d.released_ms) / 60_000), raw_reviews: d.raw_reviews, credited_reviews: d.credited_reviews,
    counted: `counted ${credited} of ${raw} minutes`, ramp_min: Number(d.ramp_min),
    chests: TIERS_MIN.filter((_, i) => d.paid_chests & (1 << i)), queue_chest: !!(d.paid_chests & 16),
    power_hours: d.paid_power, knowledge: d.paid_knowledge,
    queue: { cleared: d.cleared, due: d.due_count, remaining: d.remaining, frozen: d.frozen },
    streak: d.streak, flags: d.flags, info: d.info,
    cards: Math.max(0, Number(d.paid_cards ?? 0)),
    card_chests: CARD_TIERS.filter((_, i) => Number(d.paid_card_chests ?? 0) & (1 << i)),
  };
}

async function state(admin: Any, player: string, now: number, body: Any) {
  const { data: link } = await admin.from("anki_links").select("paired_ms, pair_day, utc_offset_min, rollover_hour, streak, info, pro, count_from_ms")
    .eq("player_id", player).maybeSingle();
  if (!link) return { paired: false };
  const today = ankiDay(now, link.utc_offset_min, link.rollover_hour);
  const n = isInt(body.days, 1, 60) ? body.days : 7;
  const { data: days } = await admin.from("anki_days").select("*").eq("player_id", player)
    .gte("day", today - n + 1).lte("day", today).order("day");
  const t = (days ?? []).find((d: Any) => d.day === today);
  // Why minutes didn't count today: rows by reason.
  const { data: rs } = await admin.from("anki_reviews").select("reason, time_ms").eq("player_id", player).eq("day", today)
    .not("reason", "is", null).limit(5000);
  const reasons: Record<string, number> = {};
  for (const r of rs ?? []) reasons[r.reason] = (reasons[r.reason] ?? 0) + 1;
  // The day's limit: 90 counted minutes free, 180 Pro, from the first day (no ramp).
  const cap = capMin(link.pro === true);
  // The streak as of today: if today isn't stored yet, yesterday's run (unless it already broke).
  let streak = t ? t.streak : 0;
  if (!t) {
    const { data: y } = await admin.from("anki_days").select("streak").eq("player_id", player).eq("day", today - 1).maybeSingle();
    streak = y?.streak ?? 0;
  }
  return {
    paired: true, today, pair_day: link.pair_day, ramp_min: cap, cap_min: cap, pro: link.pro === true,
    card_tiers: CARD_TIERS.slice(0, cardTiers(link.pro === true)),
    count_from_ms: link.count_from_ms == null ? null : Number(link.count_from_ms),
    ...(t ? summary(t) : { credited_min: 0, raw_min: 0, counted: "counted 0 of 0 minutes", queue: { cleared: false, due: 0, remaining: 0, frozen: false },
      cards: 0, card_chests: [] }),
    streak, reasons, info: link.info,
    days: (days ?? []).map(summary),
  };
}
