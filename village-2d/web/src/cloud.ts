/**
 * Cloud save and matchmaking, shaped like the Supabase RPCs
 * (`put_save`, `get_state`, `find_match`, `begin_raid`, `finish_raid`).
 *
 * `CLOUD_SYNC` stays false. Nothing in this module opens a socket or
 * fetches a URL. `RemoteCloud` throws if something tries to turn it on.
 */

export const CLOUD_SYNC = false;

export type SaveRow = {
  playerId: string;
  contract: number;
  text: string;
  version: number;
};

export type EventRow = {
  id: number;
  playerId: string;
  kind: string;
  n: number;
  applied: boolean;
};

export type PutResult =
  | { ok: true; version: number }
  | { ok: false; conflict: true; version: number; text?: string };

export type PlanBuilding = {
  kind: string;
  level: number;
  x: number;
  z: number;
  gold: number;
  grain: number;
};

export type Opponent = {
  id: string;
  name: string;
  keep: number;
  trophies: number;
  pvpOn: boolean;
  shieldUntil: number | null;
  lastSeen: number;
  plan: PlanBuilding[];
};

export type Match = {
  ok: true;
  raid: string;
  name: string;
  keep: number;
  trophies: number;
  plan: PlanBuilding[];
  offerWin: number;
  offerLose: number;
  cost: number;
  gold: number;
  grain: number;
};

export type MatchMiss = { ok: false; reason: "none" | "no base"; cost: number };

const SEARCH_COST: Record<number, number> = {
  1: 5,
  2: 10,
  3: 50,
  4: 100,
  5: 150,
  6: 250,
  7: 350,
  8: 550,
};

const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;

/** Postgres `round` of a numeric: half away from zero. */
export function roundHalfAway(n: number): number {
  return Math.sign(n) * Math.round(Math.abs(n));
}

/** `pvp_offer(att, def)` in migration 010. */
export function pvpOffer(att: number, def: number): { win: number; lose: number } {
  const d = Math.min(600, Math.max(-600, def - att));
  const win = Math.min(44, Math.max(1, 22 + roundHalfAway((21 * d) / 600)));
  const lose = Math.min(14, Math.max(1, 7 - roundHalfAway((6 * d) / 600)));
  return { win, lose };
}

/** `pvp_star_gain`. */
export function starGain(stars: number, win: number): number {
  if (stars === 1) return win >= 30 ? 2 : 1;
  if (stars === 2) return roundHalfAway(win / 3);
  if (stars === 3) return win;
  return 0;
}

export class MemoryCloud {
  saves = new Map<string, SaveRow>();
  events: EventRow[] = [];
  private nextEvent = 1;

  addEvent(playerId: string, kind: string, n: number): EventRow {
    const row: EventRow = { id: this.nextEvent++, playerId, kind, n, applied: false };
    this.events.push(row);
    return row;
  }

  getState(playerId: string): { save: { version: number; text: string; contract: number } | null; events: EventRow[] } {
    const save = this.saves.get(playerId);
    return {
      save: save ? { version: save.version, text: save.text, contract: save.contract } : null,
      events: this.events.filter((e) => e.playerId === playerId && !e.applied),
    };
  }

  /** `put_save`: the caller's base version must be the row's version. */
  putSave(playerId: string, text: string, contract: number, base: number, eventIds: number[] = []): PutResult {
    const cur = this.saves.get(playerId);
    if (!cur) {
      if (base !== 0) return { ok: false, conflict: true, version: 0 };
      this.saves.set(playerId, { playerId, contract, text, version: 1 });
      this.apply(playerId, eventIds);
      return { ok: true, version: 1 };
    }
    if (cur.version !== base) {
      return { ok: false, conflict: true, version: cur.version, text: cur.text };
    }
    cur.text = text;
    cur.contract = contract;
    cur.version = base + 1;
    this.apply(playerId, eventIds);
    return { ok: true, version: cur.version };
  }

  private apply(playerId: string, ids: number[]) {
    const want = new Set(ids);
    for (const e of this.events) {
      if (e.playerId === playerId && want.has(e.id)) e.applied = true;
    }
  }
}

type RaidStatus = "scouting" | "fighting" | "done" | "void";

type Raid = {
  id: string;
  attacker: string;
  defender: string;
  status: RaidStatus;
  plan: PlanBuilding[];
  offerWin: number;
  offerLose: number;
  cost: number;
  keep: number;
  trophies: number;
  name: string;
};

export class MemoryMatchmaker {
  private raids: Raid[] = [];
  private seq = 1;
  private me: { id: string; keep: number; trophies: number };
  private opponents: Opponent[];
  private now: number;

  constructor(me: { id: string; keep: number; trophies: number }, opponents: Opponent[], now: number) {
    this.me = me;
    this.opponents = opponents;
    this.now = now;
  }

  /** Nearest legal opponent. Filters follow `find_match`; the pick is the closest, not random. */
  findMatch(skip: string[] = []): Match | MatchMiss {
    const cost = SEARCH_COST[this.me.keep] ?? 0;
    if (!this.me.keep) return { ok: false, reason: "no base", cost };
    if (this.raids.some((r) => r.attacker === this.me.id && r.status === "fighting")) {
      throw new Error("finish your raid first");
    }
    for (const r of this.raids) {
      if (r.attacker === this.me.id && r.status === "scouting") r.status = "void";
    }
    const skipped = new Set(skip);
    const legal = this.opponents.filter((o) => this.legal(o, skipped));
    legal.sort((a, b) => Math.abs(a.keep - this.me.keep) - Math.abs(b.keep - this.me.keep) || Math.abs(a.trophies - this.me.trophies) - Math.abs(b.trophies - this.me.trophies));
    const c = legal[0];
    if (!c) return { ok: false, reason: "none", cost };
    const offer = pvpOffer(this.me.trophies, c.trophies);
    const raid: Raid = {
      id: `raid-${this.seq++}`,
      attacker: this.me.id,
      defender: c.id,
      status: "scouting",
      plan: c.plan,
      offerWin: offer.win,
      offerLose: offer.lose,
      cost,
      keep: c.keep,
      trophies: c.trophies,
      name: c.name,
    };
    this.raids.push(raid);
    const gold = c.plan.reduce((s, b) => s + b.gold, 0);
    const grain = c.plan.reduce((s, b) => s + b.grain, 0);
    return {
      ok: true,
      raid: raid.id,
      name: c.name,
      keep: c.keep,
      trophies: c.trophies,
      plan: c.plan,
      offerWin: offer.win,
      offerLose: offer.lose,
      cost,
      gold,
      grain,
    };
  }

  beginRaid(id: string): { ok: true; status: "fighting" } {
    const r = this.own(id);
    if (r.status !== "scouting") throw new Error("no such raid");
    r.status = "fighting";
    return { ok: true, status: "fighting" };
  }

  finishRaid(id: string, result: { stars: number; percent: number; gold: number; grain: number; drops: number }): { ok: boolean; void?: boolean; stars?: number; trophies?: number; repeat?: boolean } {
    const r = this.own(id);
    if (r.status === "done") return { ok: true, repeat: true, stars: result.stars };
    if (r.status === "void") return { ok: false, void: true };
    if (r.status === "scouting" && result.drops === 0) {
      r.status = "void";
      return { ok: true, void: true };
    }
    r.status = "done";
    return { ok: true, stars: result.stars, trophies: starGain(result.stars, r.offerWin) };
  }

  private own(id: string): Raid {
    const r = this.raids.find((x) => x.id === id && x.attacker === this.me.id);
    if (!r) throw new Error("no such raid");
    return r;
  }

  private legal(o: Opponent, skip: Set<string>): boolean {
    if (o.id === this.me.id || !o.pvpOn || skip.has(o.id)) return false;
    if (o.shieldUntil != null && o.shieldUntil > this.now) return false;
    const age = this.now - o.lastSeen;
    if (age < 3 * MINUTE || age > 7 * DAY) return false;
    if (Math.abs(o.trophies - this.me.trophies) > 600) return false;
    if (this.raids.some((r) => (r.defender === o.id || r.attacker === o.id) && (r.status === "scouting" || r.status === "fighting"))) return false;
    return true;
  }
}

/** The live client. It is not constructed while `CLOUD_SYNC` is false, and it never fetches. */
export function remoteCloud(): never {
  throw new Error("cloud sync is off");
}
