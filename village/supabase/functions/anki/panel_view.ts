// The Anki panel's numbers (village/anki-addon/stonehaven/panel.py `cache_from_reply`), sent with every
// `reviews` reply. Read-only: it reads the player's name and shield, their last cloud save, their event
// rows and their last 7 Anki days, and writes nothing. Every read is filtered to the paired player.
// The wallet is the last cloud save (the server holds no other) plus the rewards still waiting in `events`
// (not yet applied by the game); XP and Lore the same way. Gold and grain take the waiting raid events as
// the game applies them (economy.rs apply_raid), in event order: loot_* / refund_* add, lost_* / clawback_*
// take down to 0. (Storage caps aren't in the panel's view of the save, so a credit isn't capped; study and
// week chests, whose gold depends on the Keep, streak and caps, show once the game opens them.)
// Field names are panel.py's: player {name, level, xp, xp_into, xp_need, dragon_knight_level},
// wallet {gold, grain, crowns, knowledge_total, lore}, builder_free (bool), builders_free (count),
// builders (count), streak {days, week: 7 bools, oldest first, today last} and news (a list, most
// important first, at most NEWS_MAX):
//   {kind: "raided", gold, grain}       lost to raids and not yet seen in the game (the save's open
//                                       "You were raided" plus unapplied lost_* minus refund_* events)
//   {kind: "shield", hours}             my shield, whole hours left (rounded up)
//   {kind: "chests", n}                 card chests waiting to be opened (unapplied card_chest events)
//   {kind: "upgrade", k, name, left_min} a building job from the save: k = economy.rs KINDS index,
//                                       left_min 0 = done while the game was closed
//   {kind: "army", left_min}            the training queue from the save (0 = ready)
import { CARD_LORE, levelOf } from "./engine.ts";

// deno-lint-ignore no-explicit-any
type Any = any;

/** Kind index of the Mason's Lodge in the save (economy.rs KINDS[5]). */
const BUILDER_HUT = 5;
const LEVEL_STEP = 50; // level L -> L+1 costs 50 x L XP (heroes.rs player_level, engine.ts levelOf)
/** economy.rs KINDS, in order, by the names players see (Kind::name). */
export const KIND_NAMES = [
  "Keep", "Mint", "Farm", "Treasury", "Granary", "Mason's Lodge", "Barracks", "Muster Ground", "Ballista",
  "Watchtower", "Wall", "Trebuchet", "Powder Keg", "Snare", "Great Keg", "Scholar's Hall", "Skyguard",
  "Mage Tower", "Chapel", "Sky Keg",
];
/** economy.rs Troop::train_secs per TROOPS index. A power hour halves it; the panel ignores that, so its
 *  "army ready" is never early (at worst it says ready a little late). */
const TRAIN_SECS = [20, 24, 120, 30, 60, 120, 120];
export const NEWS_MAX = 5;
const MIN = 60_000;

export type Job = { k: number; left_ms: number };
export type SaveView = {
  gold: number; grain: number; crowns: number; knowledge: number; lore: number; xp: number;
  builders: number; builders_busy: number; dragon_knight_level: number;
  jobs: Job[]; army_left_ms: number | null; raided_gold: number; raided_grain: number;
};

/** The numbers the panel shows from a kept save `v2|<village ms>|<town>@<wall ms>`; null if unreadable.
 *  A builder counts as busy while its job's end (village ms) is still ahead at `nowMs` (village time runs
 *  with the wall clock while the game is closed). */
export function readSave(kept: unknown, nowMs: number): SaveView | null {
  if (typeof kept !== "string") return null;
  const at = kept.lastIndexOf("@");
  if (at < 0) return null;
  const wall = Number(kept.slice(at + 1));
  const parts = kept.slice(0, at).split("|");
  if (parts.length < 3 || (parts[0] !== "v1" && parts[0] !== "v2")) return null;
  const then = Number(parts[1]);
  const town = parts.slice(2).join("|");
  if (!Number.isFinite(wall) || !Number.isFinite(then)) return null;
  const sections = town.split("#");
  const head = sections[0].split(";");
  const nums = head[0].split(",").map(Number);
  if (nums.length < 4 || nums.slice(0, 4).some((n) => !Number.isFinite(n) || n < 0)) return null;
  const villageNow = then + Math.max(0, nowMs - wall);
  let builders = 0, busy = 0;
  const jobs: Job[] = [];
  for (const b of head.slice(1)) {
    const f = b.split(",").map(Number);
    if (f.length < 6) continue;
    if (f[1] === BUILDER_HUT && f[2] >= 1) builders++;
    if (f[5] !== 0 && f[5] > villageNow) busy++;
    if (Number.isInteger(f[1]) && f[1] >= 0 && f[1] < KIND_NAMES.length && Number.isFinite(f[5]) && f[5] > 0) {
      jobs.push({ k: f[1], left_ms: Math.max(0, f[5] - villageNow) });
    }
  }
  // "#army counts,queue_start#queued troop indexes" (since v2).
  let armyLeft: number | null = null;
  const army = sections[1]?.split(",").map(Number) ?? [];
  const queue = (sections[2] ?? "").split(",").filter((s) => s !== "").map(Number);
  const start = army.length ? army[army.length - 1] : NaN;
  if (queue.length && Number.isFinite(start) && queue.every((t) => Number.isInteger(t) && t >= 0 && t < TRAIN_SECS.length)) {
    const end = start + queue.reduce((s, t) => s + TRAIN_SECS[t] * 1000, 0);
    armyLeft = Math.max(0, end - villageNow);
  }
  // v18: "#raid:kind,...[;gold.grain]": "You were raided" still open in the game.
  let raidedGold = 0, raidedGrain = 0;
  const r = sections[11]?.split(";")[1];
  if (r) {
    const [g, e] = r.split(".").map(Number);
    if (Number.isFinite(g) && g > 0) raidedGold = g;
    if (Number.isFinite(e) && e > 0) raidedGrain = e;
  }
  let lore = 0, xp = 0, dk = 0;
  const h = sections[12];
  if (h !== undefined) {
    const [numsPart, list = ""] = h.split(";");
    const [l, x] = numsPart.split(",").map(Number);
    if (Number.isFinite(l)) lore = l;
    if (Number.isFinite(x)) xp = x;
    for (const e of list.split(",")) {
      const [k, lv] = e.split(".");
      if (k === "dragonknight" && Number.isFinite(Number(lv))) dk = Number(lv);
    }
  }
  return {
    gold: nums[0], grain: nums[1], crowns: nums[2], knowledge: nums[3], lore, xp,
    builders, builders_busy: Math.min(busy, builders), dragon_knight_level: dk,
    jobs, army_left_ms: armyLeft, raided_gold: raidedGold, raided_grain: raidedGrain,
  };
}

type Ev = { kind: string; n: number; applied: boolean; id?: number };

/** The streak block from the last 7 Anki days' rows ({day, streak}) as of `today`. A day counts when its
 *  row's streak is above 0 (engine.ts: the run grows on a day that qualifies, resets to 0 on one that
 *  doesn't). The count is today's run, or yesterday's while today isn't stored yet (as `state`). */
export function streakBlock(rows: { day: number; streak: number }[], today: number) {
  const by = new Map(rows.map((r) => [Number(r.day), Number(r.streak) || 0]));
  const week = Array.from({ length: 7 }, (_, i) => (by.get(today - 6 + i) ?? 0) > 0);
  const days = by.has(today) ? by.get(today)! : (by.get(today - 1) ?? 0);
  return { days, week };
}

/** Village news, most important first: raids, shield, chests, then building jobs (done first, then the
 *  soonest), then the army. `shieldUntilMs` null: no shield. */
export function newsBlock(save: SaveView | null, events: Ev[], shieldUntilMs: number | null, nowMs: number) {
  const out: Any[] = [];
  let gold = save?.raided_gold ?? 0, grain = save?.raided_grain ?? 0, chests = 0;
  for (const e of events) {
    if (e.applied) continue;
    const n = Math.max(0, Number(e.n) || 0);
    if (e.kind === "lost_gold") gold += n;
    if (e.kind === "lost_grain") grain += n;
    if (e.kind === "refund_gold") gold -= n;
    if (e.kind === "refund_grain") grain -= n;
    if (e.kind === "card_chest") chests++;
  }
  gold = Math.max(0, gold);
  grain = Math.max(0, grain);
  if (gold > 0 || grain > 0) out.push({ kind: "raided", gold, grain });
  if (shieldUntilMs !== null && shieldUntilMs > nowMs) {
    out.push({ kind: "shield", hours: Math.ceil((shieldUntilMs - nowMs) / 3_600_000) });
  }
  if (chests > 0) out.push({ kind: "chests", n: chests });
  if (save) {
    const jobs = [...save.jobs].sort((a, b) => a.left_ms - b.left_ms);
    for (const j of jobs) out.push({ kind: "upgrade", k: j.k, name: KIND_NAMES[j.k], left_min: Math.ceil(j.left_ms / MIN) });
    if (save.army_left_ms !== null) out.push({ kind: "army", left_min: Math.ceil(save.army_left_ms / MIN) });
  }
  // Keep the army in view when building jobs would push it out.
  if (out.length > NEWS_MAX) {
    const army = out.find((n) => n.kind === "army");
    const kept = out.filter((n) => n.kind !== "army").slice(0, army ? NEWS_MAX - 1 : NEWS_MAX);
    return army ? [...kept, army] : kept;
  }
  return out;
}

/** The panel block from the player's name, kept save (or null) and event rows ({kind, n, applied}). */
export function panelBlock(name: unknown, save: SaveView | null, events: Ev[]) {
  // put_save marks events applied in the same transaction as the save it stores, so the save plus the
  // events still unapplied is exact.
  let waitingXp = 0, waitingKnowledge = 0, waitingLore = 0;
  for (const e of events) {
    if (e.applied) continue;
    const n = Number(e.n) || 0;
    if (e.kind === "xp") waitingXp += n;
    if (e.kind === "knowledge") waitingKnowledge += n;
    if (e.kind === "card_chest" && n >= 1 && n <= CARD_LORE.length) waitingLore += CARD_LORE[n - 1];
  }
  const xp = (save?.xp ?? 0) + waitingXp;
  const level = levelOf(xp);
  let into = xp;
  for (let l = 1; l < level; l++) into -= LEVEL_STEP * l;
  const out: Any = {
    player: {
      ...(typeof name === "string" && name.trim() ? { name: name.trim().slice(0, 24) } : {}),
      level, xp, xp_into: into, xp_need: LEVEL_STEP * level,
      dragon_knight_level: save?.dragon_knight_level ?? 0,
    },
  };
  if (save) {
    let gold = save.gold, grain = save.grain;
    for (const e of [...events].sort((a, b) => (Number(a.id) || 0) - (Number(b.id) || 0))) {
      if (e.applied) continue;
      const n = Math.max(0, Number(e.n) || 0);
      if (e.kind === "loot_gold" || e.kind === "refund_gold") gold += n;
      else if (e.kind === "loot_grain" || e.kind === "refund_grain") grain += n;
      else if (e.kind === "lost_gold" || e.kind === "clawback_gold") gold = Math.max(0, gold - n);
      else if (e.kind === "lost_grain" || e.kind === "clawback_grain") grain = Math.max(0, grain - n);
    }
    out.wallet = {
      gold, grain, crowns: save.crowns,
      knowledge_total: save.knowledge + waitingKnowledge, lore: save.lore + waitingLore,
    };
    out.builders_free = Math.max(0, save.builders - save.builders_busy);
    out.builder_free = out.builders_free > 0;
    out.builders = save.builders;
  }
  return out;
}

/** The event kinds the panel reads (unapplied rows only). */
export const PANEL_EVENT_KINDS = ["xp", "knowledge", "card_chest", "lost_gold", "lost_grain", "refund_gold", "refund_grain",
  "loot_gold", "loot_grain", "clawback_gold", "clawback_grain"];

/** Reads what the panel needs for `player` (four selects, no writes). Never throws: {} on failure; a
 *  part whose read fails is left out (the panel then doesn't show it). `today`: the player's Anki day. */
export async function loadPanel(admin: Any, player: string, nowMs: number, today?: number) {
  try {
    const [p, s, ev, days] = await Promise.all([
      admin.from("players").select("display_name, shield_until").eq("id", player).maybeSingle(),
      admin.from("saves").select("text").eq("player_id", player).maybeSingle(),
      admin.from("events").select("id, kind, n, applied").eq("player_id", player).eq("applied", false).in("kind", PANEL_EVENT_KINDS),
      today === undefined ? Promise.resolve({ data: null }) :
        admin.from("anki_days").select("day, streak").eq("player_id", player).gte("day", today - 6).lte("day", today),
    ]);
    const save = readSave(s.data?.text, nowMs);
    const evs = ev.data ?? [];
    const out = panelBlock(p.data?.display_name, save, evs);
    const shield = p.data?.shield_until ? Date.parse(p.data.shield_until) : NaN;
    if (!ev.error) out.news = newsBlock(save, evs, Number.isFinite(shield) ? shield : null, nowMs);
    if (today !== undefined && Array.isArray(days.data)) out.streak = streakBlock(days.data, today);
    return out;
  } catch {
    return {};
  }
}
