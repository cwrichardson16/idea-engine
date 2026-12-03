// The Anki panel's numbers (village/anki-addon/stonehaven/panel.py `cache_from_reply`), sent with every
// `reviews` reply. Read-only: it reads the player's name, their last cloud save and their event rows,
// and writes nothing. The wallet is the last cloud save (the server holds no other) plus the rewards
// still waiting in `events` (not yet applied by the game); XP and Lore the same way.
// Field names are panel.py's: player {name, level, xp, xp_into, xp_need, dragon_knight_level},
// wallet {gold, grain, crowns, knowledge_total, lore}, builder_free (bool) and builders_free (count).
import { CARD_LORE, levelOf } from "./engine.ts";

// deno-lint-ignore no-explicit-any
type Any = any;

/** Kind index of the Mason's Lodge in the save (economy.rs KINDS[5]). */
const BUILDER_HUT = 5;
const LEVEL_STEP = 50; // level L -> L+1 costs 50 x L XP (heroes.rs player_level, engine.ts levelOf)

export type SaveView = {
  gold: number; grain: number; crowns: number; knowledge: number; lore: number; xp: number;
  builders: number; builders_busy: number; dragon_knight_level: number;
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
  for (const b of head.slice(1)) {
    const f = b.split(",").map(Number);
    if (f.length < 6) continue;
    if (f[1] === BUILDER_HUT && f[2] >= 1) builders++;
    if (f[5] !== 0 && f[5] > villageNow) busy++;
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
  };
}

/** The panel block from the player's name, kept save (or null) and event rows ({kind, n, applied}). */
export function panelBlock(name: unknown, save: SaveView | null, events: { kind: string; n: number; applied: boolean }[]) {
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
    out.wallet = {
      gold: save.gold, grain: save.grain, crowns: save.crowns,
      knowledge_total: save.knowledge + waitingKnowledge, lore: save.lore + waitingLore,
    };
    out.builders_free = Math.max(0, save.builders - save.builders_busy);
    out.builder_free = out.builders_free > 0;
  }
  return out;
}

/** Reads what the panel needs for `player` (three selects, no writes). Never throws: {} on failure. */
export async function loadPanel(admin: Any, player: string, nowMs: number) {
  try {
    const [p, s, ev] = await Promise.all([
      admin.from("players").select("display_name").eq("id", player).maybeSingle(),
      admin.from("saves").select("text").eq("player_id", player).maybeSingle(),
      admin.from("events").select("kind, n, applied").eq("player_id", player).eq("applied", false).in("kind", ["xp", "knowledge", "card_chest"]),
    ]);
    return panelBlock(p.data?.display_name, readSave(s.data?.text, nowMs), ev.data ?? []);
  } catch {
    return {};
  }
}
