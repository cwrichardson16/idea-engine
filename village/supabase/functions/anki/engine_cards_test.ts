// Cards -> Lore chests + uncapped XP (owner decision 2026-12-02 19:00, ROADMAP "cards -> Lore + uncapped XP").
// Pure engine tests: `deno test village/supabase/functions/anki/engine_cards_test.ts`.
import {
  type Card, CARD_LORE, CARD_TIERS, cardTiers, DAY_MS, type DayIn, FREE_CARD_TIERS, type Input, levelOf, type Row, run,
} from "./engine.ts";

function eq(a: unknown, b: unknown, msg: string) {
  const x = JSON.stringify(a), y = JSON.stringify(b);
  if (x !== y) throw new Error(`${msg}: expected ${y}, got ${x}`);
}

const DAY0 = 20_400;
const at = (day: number, hour: number, min = 0) => day * DAY_MS + (hour * 60 + min) * 60_000;
const CYCLE = [8, 10, 12, 14, 16, 20, 22, 24, 26, 28];

/** `n` honest review rows (varied times, 1 in 10 an Again) on snapshot cards due that day, 6-minute breaks every 25. */
function study(day: number, n: number, startHour = 0, tag = "a") {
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
function input(rows: Row[], cards: Map<string, Card>, pro = false, days = new Map<number, DayIn>()): Input {
  return { pairDay: DAY0, today: DAY0, rows, cards, due: new Map(), days, budgetUsed: 0, weeks: new Set(), lastStreak: 0, pro };
}
type Ev = [string, number, number][];
const xp = (ev: Ev) => ev.filter((e) => e[0] === "xp").reduce((a, e) => a + e[1], 0);
const knowledge = (ev: Ev) => ev.filter((e) => e[0] === "knowledge").reduce((a, e) => a + e[1], 0);
const chests = (ev: Ev) => ev.filter((e) => e[0] === "card_chest").map((e) => e[1]);
/** The days as the database holds them after `out` was committed (what the next batch loads). */
const stored = (out: ReturnType<typeof run>) => new Map<number, DayIn>(out.days.map((d) => [d.day, { ...d }]));

Deno.test("cards: the tier table and Lore amounts are the owner's", () => {
  eq([CARD_TIERS, CARD_LORE, FREE_CARD_TIERS, cardTiers(false), cardTiers(true)],
    [[100, 300, 600, 1000, 1200], [20, 40, 80, 70, 70], 3, 3, 5], "tiers");
});

Deno.test("cards: every free tier boundary (99/100, 299/300, 599/600) and no Pro tiers when free", () => {
  const cases: [number, number[]][] = [
    [99, []], [100, [1]], [299, [1]], [300, [1, 2]], [599, [1, 2]], [600, [1, 2, 3]], [1000, [1, 2, 3]], [1250, [1, 2, 3]],
  ];
  for (const [n, want] of cases) {
    const { rows, cards } = study(DAY0, n);
    const out = run(input(rows, cards));
    eq(out.days[0].flags, [], `no pattern flag at ${n}`);
    eq(chests(out.events), want, `free ${n} cards`);
    eq(xp(out.events), n, `free ${n} cards = ${n} XP`);
  }
});

Deno.test("cards: Pro tiers at 1,000 and 1,200 (999/1000, 1199/1200)", () => {
  const cases: [number, number[]][] = [[600, [1, 2, 3]], [999, [1, 2, 3]], [1000, [1, 2, 3, 4]], [1199, [1, 2, 3, 4]], [1200, [1, 2, 3, 4, 5]]];
  for (const [n, want] of cases) {
    const { rows, cards } = study(DAY0, n);
    eq(chests(run(input(rows, cards, true)).events), want, `Pro ${n} cards`);
  }
});

Deno.test("cards: XP is uncapped (the 90-minute limit doesn't touch it)", () => {
  const { rows, cards } = study(DAY0, 700); // ~210 raw minutes
  const out = run(input(rows, cards));
  eq([knowledge(out.events), xp(out.events)], [90, 700], "Knowledge capped, XP not");
});

Deno.test("cards: an honest Again counts (the lapse rules don't apply to cards)", () => {
  const rows: Row[] = [];
  const cards = new Map<string, Card>();
  for (let i = 0; i < 30; i++) {
    const card = ("f" + i.toString(16)).padStart(32, "0");
    const t = at(DAY0, 9) + i * 20_000;
    rows.push({ id: t, card, type: 1, ease: 1, time_ms: 9_000 + (i % 9) * 1000, ivl: 1, last_ivl: 1, factor: 2500, day: DAY0,
      received_ms: t, batch: 1, credited_ms: 0, reason: null });
    cards.set(card, { card, origin: "snapshot", snap_type: 2, snap_queue: 2, snap_ivl: 1, snap_due: DAY0, first_day: null });
  }
  const out = run(input(rows, cards));
  eq(rows.every((r) => out.status.get(r.id)!.reason === "lapse_short"), true, "minutes refuse young lapses");
  eq(xp(out.events), 30, "every Again counts as a card");
});

Deno.test("cards: too fast, past the per-card limit, filtered and manual rows don't count", () => {
  const one = "a".padStart(32, "0");
  const t0 = at(DAY0, 9);
  const mk = (i: number, type: number, ease: number, time_ms: number): Row => ({
    id: t0 + i * 60_000, card: i < 6 ? one : i.toString(16).padStart(32, "b"), type, ease, time_ms, ivl: 30, last_ivl: 10,
    factor: 2500, day: DAY0, received_ms: t0, batch: 1, credited_ms: 0, reason: null,
  });
  // One card 6 times: review x1 (counts), relearn x2 (1 counts), learn x3 (2 count) = 4; then a 0.9 s answer,
  // a filtered-deck row and a Manual row on other cards: none.
  const rows = [mk(0, 1, 3, 8000), mk(1, 2, 3, 8000), mk(2, 2, 3, 8000), mk(3, 0, 1, 8000), mk(4, 0, 3, 8000), mk(5, 0, 3, 8000),
    mk(6, 1, 3, 900), mk(7, 3, 3, 8000), mk(8, 4, 0, 8000)];
  const cards = new Map<string, Card>();
  for (const r of rows) cards.set(r.card, { card: r.card, origin: "snapshot", snap_type: 2, snap_queue: 2, snap_ivl: 10, snap_due: DAY0, first_day: null });
  eq(run(input(rows, cards)).days[0].cards, 4, "4 counted cards");
});

Deno.test("cards: new cards past the 50 a day don't count (same rule as minutes)", () => {
  const rows: Row[] = [];
  for (let i = 0; i < 60; i++) {
    const t = at(DAY0, 8) + i * 20_000;
    rows.push({ id: t, card: ("e" + i.toString(16)).padStart(32, "0"), type: 0, ease: 3, time_ms: 10_000 + (i % 7) * 1000, ivl: 1,
      last_ivl: 0, factor: 2500, day: DAY0, received_ms: t, batch: 1, credited_ms: 0, reason: null });
  }
  eq(run(input(rows, new Map())).days[0].cards, 50, "50 new cards count");
});

Deno.test("cards: no double pay across batches; the same rows again pay nothing", () => {
  const a = study(DAY0, 150);
  const first = run(input(a.rows, a.cards));
  eq([xp(first.events), chests(first.events)], [150, [1]], "first batch");
  const again = run(input(a.rows, a.cards, false, stored(first)));
  eq([xp(again.events), chests(again.events)], [0, []], "same rows again: nothing");
  const b = study(DAY0, 350); // the first 150 (same ids) plus 200 more
  const second = run(input(b.rows, b.cards, false, stored(first)));
  eq([xp(second.events), chests(second.events)], [200, [2]], "only the difference and only the new chest");
});

Deno.test("cards: a re-pair keeps the day's count (prior_cards) and never pays twice", () => {
  const days = new Map<number, DayIn>([[DAY0, { day: DAY0, released_ms: 0, prior_ms: 0, paid_knowledge: 0, paid_chests: 0,
    paid_power: 0, prior_cards: 80, paid_cards: 80, paid_card_chests: 0 }]]);
  const { rows, cards } = study(DAY0, 30, 12, "r");
  const out = run(input(rows, cards, false, days));
  eq([out.days[0].cards, xp(out.events), chests(out.events)], [110, 30, [1]], "80 before + 30 after: Bronze, 30 XP");
});

Deno.test("cards: Pro gating (free at 1,200 gets 3; after going Pro the same day pays only chests 4 and 5)", () => {
  const { rows, cards } = study(DAY0, 1200);
  const free = run(input(rows, cards));
  eq(chests(free.events), [1, 2, 3], "free");
  const pro = run(input(rows, cards, true, stored(free)));
  eq([chests(pro.events), xp(pro.events)], [[4, 5], 0], "Pro adds the two Pro chests, no XP again");
});

Deno.test("cards: a pattern-flagged day counts half its cards", () => {
  const rows: Row[] = [];
  const cards = new Map<string, Card>();
  let t = at(DAY0, 8);
  for (let i = 0; i < 200; i++) { // every answer 10 s: the metronome flag
    const card = ("9" + i.toString(16)).padStart(32, "0");
    t += 10_000;
    rows.push({ id: t, card, type: 1, ease: 3, time_ms: 10_000, ivl: 30, last_ivl: 10, factor: 2500, day: DAY0, received_ms: t, batch: 1, credited_ms: 0, reason: null });
    cards.set(card, { card, origin: "snapshot", snap_type: 2, snap_queue: 2, snap_ivl: 10, snap_due: DAY0, first_day: null });
    if ((i + 1) % 25 === 0) t += 6 * 60_000;
  }
  const out = run(input(rows, cards));
  eq(out.days[0].flags.includes("metronome"), true, "flagged");
  eq([xp(out.events), chests(out.events)], [100, [1]], "half of 200 cards");
});

Deno.test("XP: level L to L+1 costs 50 x L cards", () => {
  eq([0, 49, 50, 149, 150, 299, 300, 2249, 2250].map(levelOf), [1, 1, 2, 2, 3, 3, 4, 9, 10], "levels");
});

// Fairness (skeptic #4): a long honest day must pay in full; only robotic patterns are halved.
/** A deterministic 0..1 stream (no Math.random: the same rows every run). */
function rng(seed: number) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
}
/** `n` review rows with answer times from `time(i)` ms, a `breakMin`-minute pause every `every` cards (0: none). */
function day(n: number, time: (i: number) => number, every: number, breakMin: number, tag: string) {
  const rows: Row[] = [];
  const cards = new Map<string, Card>();
  let t = at(DAY0, 6);
  for (let i = 0; i < n; i++) {
    const card = (tag + i.toString(16)).padStart(32, "0");
    const ms = time(i);
    t += ms;
    const again = i % 10 === 9;
    rows.push({ id: t, card, type: 1, ease: again ? 1 : 3, time_ms: ms, ivl: again ? 1 : 30, last_ivl: 10, factor: 2500,
      day: DAY0, received_ms: t, batch: 1, credited_ms: 0, reason: null });
    cards.set(card, { card, origin: "snapshot", snap_type: 2, snap_queue: 2, snap_ivl: 10, snap_due: DAY0, first_day: null });
    if (every && (i + 1) % every === 0) t += breakMin * 60_000;
  }
  return { rows, cards, hours: (t - at(DAY0, 6)) / 3_600_000 };
}

Deno.test("fairness: an honest 3 h, 1,200-card day with only 4-minute breaks pays in full (Pro: all five chests)", () => {
  // Human answer times: log-normal around 7 s (spread ~0.6 of the mean), 2-40 s.
  const r = rng(7);
  const human = () => {
    const z = Math.sqrt(-2 * Math.log(1 - r())) * Math.cos(2 * Math.PI * r());
    return Math.round(Math.min(40_000, Math.max(2_000, 6_000 * Math.exp(0.6 * z))));
  };
  const { rows, cards, hours } = day(1200, human, 100, 4, "h");
  eq(hours > 3 && hours < 3.6, true, `about 3 h (${hours.toFixed(2)} h)`);
  const out = run(input(rows, cards, true));
  eq(out.days[0].flags, [], "no halving flag");
  eq(out.days[0].info.includes("long_session"), true, "noted as a long session only");
  eq([xp(out.events), chests(out.events)], [1200, [1, 2, 3, 4, 5]], "full XP and every chest");
});

Deno.test("fairness: a metronome bot (same answer time, no breaks) is halved", () => {
  const { rows, cards, hours } = day(1200, () => 9_500, 0, 0, "m");
  eq(hours > 3, true, "over 3 h without a break");
  const out = run(input(rows, cards, true));
  eq(out.days[0].flags.includes("metronome"), true, "metronome");
  eq([xp(out.events), chests(out.events)], [600, [1, 2, 3]], "half: 600 XP, up to Gold");
});

Deno.test("fairness: a jittered bot (times within 50% either way, never a break) trips no_gap and is halved", () => {
  const r = rng(11);
  const { rows, cards, hours } = day(1200, () => Math.round(9_500 * (0.5 + r())), 0, 0, "j");
  eq(hours > 3, true, "over 3 h without a break");
  const out = run(input(rows, cards, true));
  eq([out.days[0].flags.includes("metronome"), out.days[0].flags.includes("no_gap")], [false, true], "no_gap only");
  eq([xp(out.events), chests(out.events)], [600, [1, 2, 3]], "half");
});
