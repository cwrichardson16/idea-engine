// Engine tests (pure, no database): `deno test village/supabase/functions/anki/engine_test.ts`.
// The daily limits from the owner's 2026-12-02 design: 90 counted minutes free from day one, 180 Pro.
import { type Card, capMin, DAY_CAP_MIN, DAY_MS, EARLY_MAX_MS, type Input, linkDayStart, PRO_DAY_CAP_MIN, type Row, run } from "./engine.ts";

function eq(a: unknown, b: unknown, msg: string) {
  const x = JSON.stringify(a), y = JSON.stringify(b);
  if (x !== y) throw new Error(`${msg}: expected ${y}, got ${x}`);
}

const DAY0 = 20_400;
const at = (day: number, hour: number, min = 0) => day * DAY_MS + (hour * 60 + min) * 60_000; // offset 0, rollover 0

// Realistic answer times (s): varied, few at the 30 s cap, so no pattern flag fires; mean 18 s.
const CYCLE = [8, 10, 12, 14, 16, 20, 22, 24, 26, 28];

/** `n` review rows (times from CYCLE) on fresh snapshot cards due that day, with 6-minute breaks every 25. */
function study(day: number, n: number, startHour = 8, tag = "a") {
  const rows: Row[] = [];
  const cards = new Map<string, Card>();
  let t = at(day, startHour);
  for (let i = 0; i < n; i++) {
    const card = (tag + day.toString(16) + i.toString(16)).padStart(32, "0").slice(-32);
    const sec = CYCLE[i % CYCLE.length];
    t += sec * 1000;
    rows.push({ id: t, card, type: 1, ease: i % 10 === 9 ? 1 : 3, time_ms: sec * 1000, ivl: i % 10 === 9 ? 1 : 30,
      last_ivl: 10, factor: 2500, day, received_ms: t, batch: 1, credited_ms: 0, reason: null });
    cards.set(card, { card, origin: "snapshot", snap_type: 2, snap_queue: 2, snap_ivl: 10, snap_due: day, first_day: null });
    if ((i + 1) % 25 === 0) t += 6 * 60_000;
  }
  return { rows, cards };
}

function input(pairDay: number, today: number, rows: Row[], cards: Map<string, Card>, pro = false, budgetUsed = 0): Input {
  return { pairDay, today, rows, cards, due: new Map(), days: new Map(), budgetUsed, weeks: new Set(), lastStreak: 0, pro };
}
const knowledge = (ev: [string, number, number][], day?: number) =>
  ev.filter((e) => e[0] === "knowledge" && (day === undefined || e[2] === day)).reduce((a, e) => a + e[1], 0);
const chests = (ev: [string, number, number][], day: number) => ev.filter((e) => e[0] === "chest" && e[2] === day).map((e) => e[1]);

Deno.test("limits are 90 free and 180 Pro", () => {
  eq([DAY_CAP_MIN, PRO_DAY_CAP_MIN, capMin(), capMin(false), capMin(true)], [90, 180, 90, 90, 180], "caps");
});

Deno.test("free: 90 counted minutes on the very first day (no ramp), all four chests", () => {
  const { rows, cards } = study(DAY0, 400); // 400 x 18 s = 120 raw minutes
  const out = run(input(DAY0, DAY0, rows, cards));
  const d = out.days.find((x) => x.day === DAY0)!;
  eq(d.ramp_min, 90, "day limit stored");
  eq(Math.floor(d.earned_ms / 60_000), 90, "earned minutes");
  eq(knowledge(out.events, DAY0), 90, "1 Knowledge per counted minute");
  eq(chests(out.events, DAY0), [1, 2, 3, 4], "chests at 10/30/60/90");
  eq(out.events.find((e) => e[0] === "power")?.[1], 3, "3 power hours at 90 minutes");
});

Deno.test("Pro: 180 counted minutes on the first day", () => {
  const { rows, cards } = study(DAY0, 700); // 210 raw minutes
  const out = run(input(DAY0, DAY0, rows, cards, true));
  const d = out.days.find((x) => x.day === DAY0)!;
  eq([d.ramp_min, Math.floor(d.earned_ms / 60_000), knowledge(out.events, DAY0)], [180, 180, 180], "Pro day");
  eq(out.events.find((e) => e[0] === "power")?.[1], 4, "power hours stay at most 4");
});

Deno.test("the 24 h window holds the same limit (free 90)", () => {
  // 90 minutes late on day 0, then more early on day 1 inside 24 h of them: nothing more counts until they age out.
  const a = study(DAY0, 320, 20, "a"); // 20:00 onwards: 96 raw minutes, capped at 90 before midnight
  const b = study(DAY0 + 1, 100, 2, "b"); // 02:00 next day, inside the window
  const cards = new Map([...a.cards, ...b.cards]);
  const out = run(input(DAY0, DAY0 + 1, [...a.rows, ...b.rows], cards));
  const d1 = out.days.find((x) => x.day === DAY0 + 1)!;
  eq(Math.floor(out.days.find((x) => x.day === DAY0)!.earned_ms / 60_000), 90, "day 0 at the limit");
  eq(d1.earned_ms, 0, "day 1 rows inside 24 h of day 0's 90 minutes earn 0");
});

Deno.test("Pro's 24 h window is 180", () => {
  const a = study(DAY0, 620, 14, "a"); // 14:00 onwards: 186 raw minutes, 180 by ~18:10 with breaks
  const b = study(DAY0 + 1, 100, 2, "b");
  const out = run(input(DAY0, DAY0 + 1, [...a.rows, ...b.rows], new Map([...a.cards, ...b.cards]), true));
  eq(Math.floor(out.days.find((x) => x.day === DAY0)!.earned_ms / 60_000), 180, "Pro day 0");
  eq(out.days.find((x) => x.day === DAY0 + 1)!.earned_ms, 0, "Pro window full");
});

Deno.test("backfill budget is 2 x the day's limit per arrival day", () => {
  // Five old days of 90 minutes arrive at once on day 10: days older than yesterday release at most 180.
  let rows: Row[] = [];
  const cards = new Map<string, Card>();
  for (let d = DAY0; d < DAY0 + 5; d++) {
    const s = study(d, 340, 8, "c" + d); // 102 raw minutes
    rows = rows.concat(s.rows);
    for (const [k, v] of s.cards) cards.set(k, v);
  }
  const out = run(input(DAY0, DAY0 + 10, rows, cards));
  eq(knowledge(out.events), 180, "free backfill budget 180");
  const pro = run(input(DAY0, DAY0 + 10, rows, cards, true));
  eq(knowledge(pro.events), 360, "Pro backfill budget 360 (old days capped at 90 each, 4 x 90 = 360 wanted)");
});

Deno.test("a second day earns the same 90 (no ramp to wait for)", () => {
  const a = study(DAY0, 320, 5, "a");
  const b = study(DAY0 + 1, 320, 8, "b");
  const out = run(input(DAY0, DAY0 + 1, [...a.rows, ...b.rows], new Map([...a.cards, ...b.cards])));
  eq([knowledge(out.events, DAY0), knowledge(out.events, DAY0 + 1)], [90, 90], "two full days");
});

Deno.test("link day: rows from before pairing are judged by their own state, not the later snapshot", () => {
  // Reviewed at 09:00, linked at 12:00: the snapshot already shows the card due in 30 days (ivl 30).
  const pairedMs = at(DAY0, 12);
  const mk = (i: number, type: number, ease: number, last_ivl: number, ivl: number): Row => ({
    id: at(DAY0, 9, i), card: i.toString(16).padStart(32, "0"), type, ease, time_ms: 15_000, ivl, last_ivl, factor: 2500,
    day: DAY0, received_ms: pairedMs, batch: 1, credited_ms: 0, reason: null,
  });
  const rows = [mk(1, 1, 3, 10, 30), mk(2, 1, 1, 10, 1), mk(3, 0, 3, 0, 1)];
  const snapAfter = new Map<string, Card>([
    [rows[0].card, { card: rows[0].card, origin: "snapshot", snap_type: 2, snap_queue: 2, snap_ivl: 30, snap_due: DAY0 + 30, first_day: null }],
    [rows[1].card, { card: rows[1].card, origin: "snapshot", snap_type: 3, snap_queue: 1, snap_ivl: 1, snap_due: DAY0, first_day: null }],
    [rows[2].card, { card: rows[2].card, origin: "snapshot", snap_type: 1, snap_queue: 1, snap_ivl: 0, snap_due: DAY0, first_day: null }],
  ]);
  const old = run(input(DAY0, DAY0, rows, snapAfter));
  eq(rows.map((r) => old.status.get(r.id)!.reason), ["early", "lapse_short", null], "without pairedMs the snapshot judges them");
  // Four more on-time Good answers keep the one lapse under the 20% lapse share.
  const more = [4, 5, 6, 7].map((i) => mk(i, 1, 3, 10, 30));
  for (const r of more) snapAfter.set(r.card, { ...snapAfter.get(rows[0].card)!, card: r.card });
  const out = run({ ...input(DAY0, DAY0, [...rows, ...more], snapAfter), pairedMs });
  eq(rows.map((r) => out.status.get(r.id)!.credited_ms), [15_000, 15_000, 15_000], "with pairedMs all three count");
});

Deno.test("link day: cards first learned before pairing use the 50 new cards a day", () => {
  const pairedMs = at(DAY0, 23);
  const rows: Row[] = [];
  const cards = new Map<string, Card>();
  for (let i = 0; i < 60; i++) {
    const card = ("e" + i.toString(16)).padStart(32, "0");
    rows.push({ id: at(DAY0, 8) + i * 20_000, card, type: 0, ease: 3, time_ms: 10_000 + (i % 7) * 1000, ivl: 1, last_ivl: 0,
      factor: 2500, day: DAY0, received_ms: pairedMs, batch: 1, credited_ms: 0, reason: null });
    cards.set(card, { card, origin: "snapshot", snap_type: 2, snap_queue: 2, snap_ivl: 1, snap_due: DAY0 + 1, first_day: null });
  }
  const out = run({ ...input(DAY0, DAY0, rows, cards), pairedMs });
  const counted = rows.filter((r) => out.status.get(r.id)!.credited_ms > 0).length;
  const uncounted = rows.filter((r) => out.status.get(r.id)!.reason === "uncounted").length;
  eq([counted, uncounted], [50, 10], "50 counted, 10 past the daily new-card limit");
});

Deno.test("link day: the window is at most 12 h before pairing, whatever offset the add-on reported", () => {
  const H = 3_600_000;
  const now = at(DAY0, 23);
  eq(EARLY_MAX_MS, 12 * H, "12 hours");
  eq(linkDayStart(now, at(DAY0, 4)), at(DAY0, 11), "a day start 19 h back (faked offset) is capped at 12 h");
  eq(linkDayStart(now, at(DAY0, 0) - 14 * H), now - 12 * H, "a 14 h-east offset can't stretch it");
  eq(linkDayStart(now, at(DAY0, 15)), at(DAY0, 15), "a day start 8 h back stays");
  eq(linkDayStart(now, now + H), now, "never after pairing");
});
