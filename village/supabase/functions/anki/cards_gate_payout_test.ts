// The skeptic's case: the column check fails for a moment while 012 IS present. That batch must record
// no card payment either (paid_cards / paid_card_chests stay as loaded), so the next batch pays the
// XP and the chest, exactly once. Each batch commits its days, and the next batch loads them (as
// anki_commit / anki_load do, paid_* only growing: greatest()).
import { assertEquals } from "jsr:@std/assert@1";
import { type Card, DAY_MS, type DayIn, type Row, run } from "./engine.ts";
import { gateCardPayout } from "./cards_gate.ts";

const DAY0 = 20400, CYC = [8, 10, 12, 14, 16, 20, 22, 24, 26, 28];

function batch150() {
  const rows: Row[] = [];
  const cards = new Map<string, Card>();
  let t = DAY0 * DAY_MS;
  for (let i = 0; i < 150; i++) {
    const card = ("a" + i.toString(16)).padStart(32, "0");
    const s = CYC[i % 10];
    t += s * 1000;
    rows.push({ id: t, card, type: 1, ease: 3, time_ms: s * 1000, ivl: 30, last_ivl: 10, factor: 2500, day: DAY0,
      received_ms: t, batch: 1, credited_ms: 0, reason: null });
    cards.set(card, { card, origin: "snapshot", snap_type: 2, snap_queue: 2, snap_ivl: 10, snap_due: DAY0, first_day: null });
    if ((i + 1) % 25 === 0) t += 360000;
  }
  return { rows, cards };
}

// deno-lint-ignore no-explicit-any
function commit(stored: Map<number, DayIn>, days: any[]) {
  for (const d of days) {
    const p = stored.get(d.day);
    stored.set(d.day, { ...d, paid_cards: Math.max(d.paid_cards, p?.paid_cards ?? 0),
      paid_card_chests: (d.paid_card_chests | (p?.paid_card_chests ?? 0)) });
  }
}

const cardEvents = (ev: [string, number, number][]) => ev.filter((e) => e[0] === "xp" || e[0] === "card_chest");

Deno.test("check fails for batch 1, works for batch 2: 150 XP and the Bronze chest paid once", () => {
  const { rows, cards } = batch150();
  const stored = new Map<number, DayIn>();
  const input = () => ({ pairDay: DAY0, today: DAY0, rows, cards, due: new Map(), days: new Map(stored),
    budgetUsed: 0, weeks: new Set<number>(), lastStreak: 0, pro: false });
  const paid: [string, number, number][] = [];

  const o1 = run(input());
  gateCardPayout(o1, stored, false);
  assertEquals(cardEvents(o1.events), [], "batch 1 pays no card rewards");
  assertEquals([o1.days[0].paid_cards, o1.days[0].paid_card_chests], [0, 0], "and records none as paid");
  paid.push(...cardEvents(o1.events));
  commit(stored, o1.days);

  const o2 = run(input());
  gateCardPayout(o2, stored, true);
  assertEquals(cardEvents(o2.events), [["xp", 150, DAY0], ["card_chest", 1, DAY0]]);
  paid.push(...cardEvents(o2.events));
  commit(stored, o2.days);

  const o3 = run(input());
  gateCardPayout(o3, stored, true);
  assertEquals(cardEvents(o3.events), [], "batch 3 pays nothing again");
  assertEquals(paid, [["xp", 150, DAY0], ["card_chest", 1, DAY0]], "exactly once in all");
});

Deno.test("a day already paid keeps its loaded paid values when the check fails", () => {
  const out = { events: [["xp", 5, 1], ["knowledge", 2, 1]] as [string, number, number][],
    days: [{ day: 1, paid_cards: 155, paid_card_chests: 3 }, { day: 2, paid_cards: 40, paid_card_chests: 0 }] };
  gateCardPayout(out, new Map([[1, { paid_cards: 150, paid_card_chests: 1 }]]), false);
  assertEquals(out.events, [["knowledge", 2, 1]]);
  assertEquals(out.days.map((d) => [d.paid_cards, d.paid_card_chests]), [[150, 1], [0, 0]]);
});
