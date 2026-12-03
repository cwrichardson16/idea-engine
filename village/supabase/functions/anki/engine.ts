// Stonehaven Anki link: the v3 rule engine (ANTICHEAT.md Design B + "v3").
// Pure: given everything stored for one player plus the new batch, it
// recomputes every day since pairing and says what to store and pay.
// No I/O here, so it can be tested locally with `deno test`.

export const DAY_MS = 86_400_000;
export const CARD_CAP_MS = 30_000; // each review is worth at most 30 s
export const FLOOR_MS = 1_500; // reviews under 1.5 s are worth nothing
// Daily limits (owner decision 2026-12-02 18:30, ROADMAP "study limits and Anki linking"):
// free players count 90 minutes a day from day one (no ramp); Pro counts 180.
// 1 counted minute = 1 Knowledge. Pro is anki_links.pro (default false; nothing sets it yet).
export const DAY_CAP_MIN = 90;
export const PRO_DAY_CAP_MIN = 180;
export const WINDOW_MS = DAY_MS; // no 24 h window may hold more than the day's limit
export const NEW_PER_DAY = 50;
export const TIERS_MIN = [10, 30, 60, 90];
export const QC_BIT = 1 << 4;
export const STREAK_MIN_MS = 10 * 60_000;
// Cards -> Lore + XP (owner decision 2026-12-02 19:00, ROADMAP "cards -> Lore + uncapped XP").
// Daily card tier chests, counted per Anki day: Bronze 100, Silver 300, Gold 600 (the top free tier),
// Diamond 1,000 and Mythic 1,200 (Pro only). Lore comes ONLY from these chests. 1 counted card = 1 XP, uncapped.
// A card counts when its answer passes the same rules the minutes use (raw filter: types 0-2, answered,
// >= 1.5 s; plus order, early, stuck, tampered, the 50 new cards a day and the per-card-per-day limit)
// EXCEPT the two lapse rules: an honest "Again" counts. No minute limit, no 24 h window, no backfill budget.
// A day a pattern flag halves counts half its cards too.
// "no_gap" (3 h+ without a 5-minute break) halves a day only when that stretch's answer times have a
// spread (standard deviation / mean) under this: a robot's. People's answer times spread far more.
export const NO_GAP_CV = 0.4;
/** Spread of times: standard deviation / mean (0 for none). */
export function cv(times: number[]): number {
  if (times.length === 0) return 0;
  const mean = times.reduce((a, b) => a + b, 0) / times.length;
  if (mean <= 0) return 0;
  return Math.sqrt(times.reduce((a, b) => a + (b - mean) ** 2, 0) / times.length) / mean;
}
export const CARD_TIERS = [100, 300, 600, 1000, 1200];
export const CARD_LORE = [20, 40, 80, 70, 70];
export const CARD_TIER_NAMES = ["Bronze", "Silver", "Gold", "Diamond", "Mythic"];
export const FREE_CARD_TIERS = 3;
/** How many card tiers a player can open: 3 free (up to Gold), 5 Pro. */
export const cardTiers = (pro = false) => (pro ? CARD_TIERS.length : FREE_CARD_TIERS);
/** Player level from total XP: level L to L+1 costs 50 x L cards, so level L starts at 25 L (L - 1) XP. */
export const levelOf = (xp: number) => {
  let l = 1;
  while (25 * (l + 1) * l <= xp) l++;
  return l;
};

export type Row = {
  id: number; card: string; type: number; ease: number; time_ms: number;
  ivl: number; last_ivl: number; factor: number; day: number;
  received_ms: number; batch: number; credited_ms: number; reason: string | null;
};
export type Card = {
  card: string; origin: "snapshot" | "new_counted" | "new_uncounted" | "unknown";
  snap_type: number | null; snap_queue: number | null; snap_ivl: number | null; snap_due: number | null;
  first_day: number | null;
};
export type DayIn = {
  day: number; released_ms: number; prior_ms: number; paid_knowledge: number;
  paid_chests: number; paid_power: number;
  // Cards (migration 012; absent on rows written before it = 0).
  prior_cards?: number; paid_cards?: number; paid_card_chests?: number;
};
export type DayOut = {
  day: number; raw_reviews: number; raw_ms: number; credited_reviews: number; earned_ms: number;
  released_ms: number; prior_ms: number; credited_ms: number; ramp_min: number; flags: string[]; info: string[];
  due_count: number; remaining: number; cleared: boolean; frozen: boolean; streak: number;
  paid_knowledge: number; paid_chests: number; paid_power: number;
  // Cards: counted that day (earlier pairings' count included), the XP paid, the card chest bits paid.
  prior_cards: number; cards: number; paid_cards: number; paid_card_chests: number;
};
export type Input = {
  pairDay: number; today: number; // today = the arrival day (server clock, player's Anki day)
  rows: Row[]; // all stored rows plus the new ones, any order
  cards: Map<string, Card>;
  due: Map<number, { due: Set<string>; held: Set<string> }>;
  days: Map<number, DayIn>;
  budgetUsed: number; // backfill budget already used on `today`
  weeks: Set<number>;
  lastStreak: number;
  pro?: boolean; // Pro: 180 counted minutes a day instead of 90
  // When the link was made. On a first link, rows from earlier that Anki day count too (index.ts
  // count_from_ms); the snapshot was taken AFTER them, so for a snapshot card whose first row is
  // before pairing, that row's own last_ivl is the card's state, and a first-ever learning answer
  // (type 0, last_ivl 0) makes it a new card of that day (the 50 new cards a day rule).
  pairedMs?: number;
};
export type Output = {
  newCards: Card[];
  status: Map<number, { credited_ms: number; reason: string | null }>;
  days: DayOut[];
  budgetUsed: number;
  newWeeks: number[];
  events: [string, number, number][]; // [kind, n, day]
  streak: number;
};

export const ivlDays = (ivl: number) => (ivl > 0 ? ivl : 0);
/** The day's limit in counted minutes: 90 free, 180 Pro, the same from the first day (no ramp). */
export const capMin = (pro = false) => (pro ? PRO_DAY_CAP_MIN : DAY_CAP_MIN);
/** The link day counts reviews from before pairing, but never more than 12 h before it: the add-on reports
 *  its own UTC offset at pairing, and a faked one could otherwise stretch "today" to almost a whole day. */
export const EARLY_MAX_MS = 12 * 3_600_000;
/** Where a first link starts counting: the start of the Anki day, but at most EARLY_MAX_MS before pairing. */
export const linkDayStart = (nowMs: number, dayStartMs: number) =>
  Math.min(nowMs, Math.max(dayStartMs, nowMs - EARLY_MAX_MS));
export const capMs = (t: number) => Math.min(t, CARD_CAP_MS);

type Status = {
  valid: boolean; // passes rules 1-4 and 6-8: can clear a due card
  eligible: boolean; // also passes rule 5 and the lapse rule: can earn
  reason: string | null;
  credit: number;
};

// A card's schedule changes: from the day AFTER `day`, the card is next due on `next` (null = unknown).
type Mark = { day: number; next: number | null; ivl: number };

export function run(inp: Input): Output {
  const rows = [...inp.rows].sort((a, b) => a.id - b.id);
  const byCard = new Map<string, Row[]>();
  for (const r of rows) {
    let l = byCard.get(r.card);
    if (!l) byCard.set(r.card, (l = []));
    l.push(r);
  }

  // Rule 2: an older row arriving after a newer answer of the same card is stored, never scored.
  const skipped = new Set<number>();
  for (const list of byCard.values()) {
    let minBatchAfter = Infinity; // smallest batch among later answers
    for (let i = list.length - 1; i >= 0; i--) {
      const r = list[i];
      if (r.batch > minBatchAfter) skipped.add(r.id);
      if (r.ease > 0 && r.type <= 2) minBatchAfter = Math.min(minBatchAfter, r.batch);
    }
  }

  // Rule 5: origin of cards not yet known. First rows in id order; 50 new cards per Anki day.
  const cards = new Map(inp.cards);
  const newCards: Card[] = [];
  const newPerDay = new Map<number, number>();
  for (const c of cards.values()) {
    if (c.origin === "new_counted" && c.first_day != null) newPerDay.set(c.first_day, (newPerDay.get(c.first_day) ?? 0) + 1);
  }
  const firsts = [...byCard.entries()].filter(([k]) => !cards.has(k)).map(([k, l]) => [k, l.find((r) => !skipped.has(r.id)) ?? l[0]] as const)
    .sort((a, b) => a[1].id - b[1].id);
  // Link-day snapshot cards first answered before pairing: state from that row (not stored; recomputed each run).
  const earlyFirst = new Set<string>();
  const effOrigin = new Map<string, Card["origin"]>();
  if (inp.pairedMs != null) {
    const early = [...byCard.entries()]
      .map(([k, l]) => [k, l.find((r) => !skipped.has(r.id))] as const)
      .filter(([k, r]) => r && r.id < inp.pairedMs! && cards.get(k)?.origin === "snapshot")
      .sort((a, b) => a[1]!.id - b[1]!.id);
    for (const [card, r] of early) {
      earlyFirst.add(card);
      if (r!.type === 0 && r!.last_ivl === 0) {
        const n = newPerDay.get(r!.day) ?? 0;
        if (n < NEW_PER_DAY) { effOrigin.set(card, "new_counted"); newPerDay.set(r!.day, n + 1); } else effOrigin.set(card, "new_uncounted");
      }
    }
  }
  for (const [card, r] of firsts) {
    let origin: Card["origin"] = "unknown";
    if (r.type === 0 && r.ease > 0) {
      const n = newPerDay.get(r.day) ?? 0;
      if (n < NEW_PER_DAY) { origin = "new_counted"; newPerDay.set(r.day, n + 1); } else origin = "new_uncounted";
    }
    const c: Card = { card, origin, snap_type: null, snap_queue: null, snap_ivl: null, snap_due: null, first_day: r.day };
    cards.set(card, c);
    newCards.push(c);
  }

  // Per-card rules 3, 4, 6, 7, 8, 9 (in id order).
  const st = new Map<number, Status>();
  const counted = new Set<number>(); // row ids that count as a card (XP and card chests)
  const marks = new Map<string, Mark[]>();
  const type4Days = new Map<number, Set<string>>(); // day -> cards with a Manual row
  const type5 = new Map<number, Map<string, number>>(); // day -> card -> new next-due day
  const goodEasy = new Map<number, { n: number; stuck: number }>();
  const chain = new Map<number, { n: number; broken: number }>();
  const add = <K, V>(m: Map<K, V>, k: K, f: () => V) => { let v = m.get(k); if (v === undefined) m.set(k, (v = f())); return v; };

  for (const [card, list] of byCard) {
    const c = cards.get(card)!;
    const mk: Mark[] = [];
    marks.set(card, mk);
    let tampered = false, tamperId = 0;
    let last: Row | null = null; // last answer (ease > 0, types 0-2)
    const early = earlyFirst.has(card);
    const origin = effOrigin.get(card) ?? c.origin;
    const first = early ? list.find((r) => !skipped.has(r.id))! : null;
    let expIvl = first ? ivlDays(first.last_ivl) : c.snap_ivl ?? 0; // expected interval in days
    let lastIvl = first ? ivlDays(first.last_ivl) : c.snap_ivl ?? 0; // last scored interval in days (lapse rule)
    let lastIvlRaw: number | null = first ? first.last_ivl : c.snap_ivl;
    let resched = false;
    const perDay = new Map<number, number[]>(); // day -> credited [t0, t1, t2]
    const perDayCards = new Map<number, number[]>(); // day -> counted cards [t0, t1, t2] (lapses included)
    for (const r of list) {
      if (skipped.has(r.id)) { st.set(r.id, { valid: false, eligible: false, reason: "order", credit: 0 }); continue; }
      if (r.type === 4) {
        tampered = true; tamperId = r.id;
        add(type4Days, r.day, () => new Set()).add(card);
        mk.push({ day: r.day, next: null, ivl: 0 });
        st.set(r.id, { valid: false, eligible: false, reason: "manual", credit: 0 });
        continue;
      }
      if (r.type === 5) {
        const d = ivlDays(r.ivl);
        expIvl = Math.max(d, 0.5 * lastIvl);
        resched = true;
        add(type5, r.day, () => new Map()).set(card, r.day + d);
        mk.push({ day: r.day, next: d >= 1 ? r.day + d : null, ivl: d });
        st.set(r.id, { valid: false, eligible: false, reason: "resched", credit: 0 });
        continue;
      }
      if (r.type === 3) { st.set(r.id, { valid: false, eligible: false, reason: "filtered", credit: 0 }); continue; }
      if (r.type > 5 || r.type < 0 || r.ease < 1 || r.ease > 4) {
        st.set(r.id, { valid: false, eligible: false, reason: "bad", credit: 0 });
        continue;
      }
      let valid = true;
      let reason: string | null = null;
      const no = (why: string) => { if (valid) { valid = false; reason = why; } };
      if (r.time_ms < FLOOR_MS) no("fast");
      let grows = true;
      if (r.type === 1) {
        // Rule 6: spacing from the last answer (Manual rows never reset it).
        if (last) {
          if (r.id - last.id < 0.8 * expIvl * DAY_MS - DAY_MS / 2) no("early");
        } else if (resched && expIvl > 0) {
          // Rescheduled before any answer: judged from the snapshot day, with the new interval.
          const base = c.snap_due != null && c.snap_ivl != null ? c.snap_due - c.snap_ivl : r.day;
          if (r.day < base + 0.8 * expIvl - 0.5) no("early");
        } else if (c.origin === "snapshot" && c.snap_due != null && !early) {
          if (r.day < c.snap_due - 1) no("early");
        }
        // Rule 7: Good/Easy must grow the interval (Hard may honestly stay at 1 day).
        if (r.ease >= 3) {
          const g = add(goodEasy, r.day, () => ({ n: 0, stuck: 0 }));
          g.n++;
          grows = ivlDays(r.ivl) >= 2 || r.ivl > r.last_ivl;
          if (!grows) { g.stuck++; no("stuck"); }
        }
      }
      // Rule 8: tampered cards earn nothing until a grown type 1 answer a day after the Manual row.
      if (tampered) {
        if (r.type === 1 && r.id - tamperId >= DAY_MS && grows && valid) tampered = false;
        no("tampered");
      }
      // Rule 10: chain check (logged only).
      if ((r.type === 1 || r.type === 2) && lastIvlRaw != null) {
        const ch = add(chain, r.day, () => ({ n: 0, broken: 0 }));
        ch.n++;
        if (r.last_ivl !== lastIvlRaw) ch.broken++;
      }
      let eligible = valid;
      if (eligible && (origin === "new_uncounted" || origin === "unknown")) { eligible = false; reason = "uncounted"; }
      // Cards: everything the minutes check except the lapse rules ("Again" counts), same per-card-per-day limit.
      if (eligible && r.time_ms >= FLOOR_MS) {
        const k = add(perDayCards, r.day, () => [0, 0, 0]);
        if (k[r.type] < [2, 1, 1][r.type]) { k[r.type]++; counted.add(r.id); }
      }
      if (eligible && r.type === 1 && r.ease === 1 && lastIvl < 2) { eligible = false; reason = "lapse_short"; }
      if (eligible) {
        const k = add(perDay, r.day, () => [0, 0, 0]);
        const lim = [2, 1, 1][r.type];
        if (k[r.type] >= lim) { eligible = false; reason = "per_day"; } else k[r.type]++;
      }
      st.set(r.id, { valid, eligible, reason, credit: eligible ? capMs(r.time_ms) : 0 });
      // The card's real schedule after this answer.
      last = r;
      lastIvlRaw = r.ivl;
      lastIvl = ivlDays(r.ivl);
      expIvl = lastIvl;
      resched = false;
      mk.push({ day: r.day, next: lastIvl >= 1 ? r.day + lastIvl : null, ivl: lastIvl });
    }
  }

  // Lapses may be at most 20% of a day's credited type 1 rows (latest lapses lose first).
  const rowsByDay = new Map<number, Row[]>();
  for (const r of rows) add(rowsByDay, r.day, () => [] as Row[]).push(r);
  for (const list of rowsByDay.values()) {
    const t1 = list.filter((r) => r.type === 1 && st.get(r.id)!.eligible);
    const lapses = t1.filter((r) => r.ease === 1);
    let n = t1.length, l = lapses.length;
    for (let i = lapses.length - 1; i >= 0 && l > 0.2 * n; i--) {
      const s = st.get(lapses[i].id)!;
      s.eligible = false; s.credit = 0; s.reason = "lapse_cap";
      n--; l--;
    }
  }

  // Days, in order: day limit, 24 h window, flags, queue cleared, streak.
  const capM = capMin(inp.pro);
  let maxRowDay = inp.pairDay;
  for (const r of rows) if (r.day > maxRowDay) maxRowDay = r.day; // no spread: ledgers can hold 100k+ rows
  const last = Math.max(inp.today, maxRowDay);
  const out: DayOut[] = [];
  const earnedBy = new Map<number, number>();
  const window: { id: number; c: number }[] = [];
  let winSum = 0, winHead = 0;
  const allCards = new Set<string>([...cards.keys()]);
  let streak = 0;
  const frozenDays: number[] = [];
  const weeks = new Set(inp.weeks);
  const newWeeks: number[] = [];
  const events: [string, number, number][] = [];
  const pending: { d: DayOut; prev: DayIn | undefined; flagged: boolean }[] = [];

  for (let D = inp.pairDay; D <= last; D++) {
    const prev = inp.days.get(D);
    const prior = prev?.prior_ms ?? 0;
    const ramp = capM; // stored as ramp_min (the column predates the flat limit)
    const cap = ramp * 60_000;
    const list = rowsByDay.get(D) ?? [];
    let total = prior, rawN = 0, rawMs = 0, credN = 0;
    let cardsN = prev?.prior_cards ?? 0;
    for (const r of list) {
      const s = st.get(r.id)!;
      if (counted.has(r.id)) cardsN++;
      if (r.type <= 2 && r.ease > 0 && r.time_ms >= FLOOR_MS) { rawN++; rawMs += capMs(r.time_ms); }
      if (!s.eligible) continue;
      while (winHead < window.length && window[winHead].id <= r.id - WINDOW_MS) { winSum -= window[winHead].c; winHead++; }
      const allowed = Math.max(0, Math.min(s.credit, cap - total, cap - winSum));
      if (allowed < s.credit) s.reason = "cap";
      s.credit = allowed;
      if (allowed > 0) { total += allowed; credN++; window.push({ id: r.id, c: allowed }); winSum += allowed; }
    }
    earnedBy.set(D, total);

    // Pattern flags (each halves the day; they don't stack).
    const flags: string[] = [];
    const info: string[] = [];
    const cred = list.filter((r) => st.get(r.id)!.eligible || st.get(r.id)!.reason === "cap");
    const times = cred.map((r) => capMs(r.time_ms));
    if (times.length >= 20) {
      const mean = times.reduce((a, b) => a + b, 0) / times.length;
      const sd = Math.sqrt(times.reduce((a, b) => a + (b - mean) ** 2, 0) / times.length);
      const sorted = [...times].sort((a, b) => a - b);
      let band = 0;
      for (let i = 0, j = 0; i < sorted.length; i++) {
        while (sorted[i] - sorted[j] > 200) j++;
        band = Math.max(band, i - j + 1);
      }
      if (sd / mean < 0.25 || band / times.length > 0.4) flags.push("metronome");
    }
    if (times.length >= 50 && times.filter((t) => t >= CARD_CAP_MS).length / times.length > 0.4) flags.push("idling");
    {
      let n = 0, again = 0;
      for (let x = D - 6; x <= D; x++) {
        for (const r of rowsByDay.get(x) ?? []) {
          if (r.type === 1 && r.ease > 0 && r.time_ms >= FLOOR_MS && !skipped.has(r.id)) { n++; if (r.ease === 1) again++; }
        }
      }
      if (n > 300 && again / n < 0.02) flags.push("low_again");
    }
    {
      const ans = list.filter((r) => r.type <= 2 && r.ease > 0);
      let start = 0;
      for (let i = 0; i < ans.length; i++) {
        if (i > 0 && ans[i].id - ans[i - 1].id > 5 * 60_000) start = i;
        if (ans[i].id - (ans[start].id - ans[start].time_ms) > 3 * 3_600_000) {
          // 3 h+ without a 5-minute break: on its own a long honest day (info only). It halves the day
          // only when that stretch's answer times are also near-constant (a robot's; see NO_GAP_CV).
          if (cv(ans.slice(start, i + 1).map((r) => capMs(r.time_ms))) < NO_GAP_CV) flags.push("no_gap");
          else info.push("long_session");
          break;
        }
      }
    }
    {
      const hist: number[] = [];
      for (let x = Math.max(inp.pairDay, D - 14); x < D; x++) hist.push(earnedBy.get(x) ?? 0);
      if (hist.length >= 7) {
        const s = [...hist].sort((a, b) => a - b);
        const med = s.length % 2 ? s[(s.length - 1) / 2] : (s[s.length / 2 - 1] + s[s.length / 2]) / 2;
        if (med > 15 * 60_000 && total > 3 * med) flags.push("spike");
      }
    }
    {
      const g = goodEasy.get(D);
      if (g && g.n > 0 && g.stuck / g.n > 0.05) flags.push("stuck");
      const ch = chain.get(D);
      if (ch && ch.n >= 20 && ch.broken / ch.n > 0.05) info.push("chain");
    }

    // Queue cleared.
    const dl = inp.due.get(D);
    const due = dl?.due ?? new Set<string>();
    const held = dl?.held ?? new Set<string>();
    const t4 = type4Days.get(D) ?? new Set<string>();
    const clearedCards = new Set<string>();
    for (const r of list) if (st.get(r.id)!.valid && !t4.has(r.card)) clearedCards.add(r.card);
    let remaining = 0;
    for (const c of due) if (!clearedCards.has(c)) remaining++;
    // The server's own "surely due" set, from rows before D (or the snapshot).
    const surely = new Set<string>();
    const t5 = type5.get(D) ?? new Map<string, number>();
    let reschedExcused = 0;
    for (const card of allCards) {
      const c = cards.get(card)!;
      let next: number | null = null, ivl = 0, known = false;
      if (c.origin === "snapshot" && c.snap_due != null && c.snap_queue !== 0) { next = c.snap_due; ivl = c.snap_ivl ?? 0; known = true; }
      for (const m of marks.get(card) ?? []) { if (m.day >= D) break; next = m.next; ivl = m.ivl; known = true; }
      if (!known || next == null) continue;
      if (next <= D - Math.max(1, 0.05 * ivl)) {
        const moved = t5.get(card);
        if (moved != null && moved > D) { reschedExcused++; continue; }
        surely.add(card);
      }
    }
    let missing = 0, heldDue = 0;
    for (const c of surely) {
      if (held.has(c)) { heldDue++; continue; }
      // Every day is judged on its own: a card missing yesterday still counts today (no carried-over excuse).
      if (due.has(c) || clearedCards.has(c)) continue;
      missing++;
      if (t4.has(c)) remaining++;
    }
    const omissionOk = missing <= Math.max(2, 0.05 * due.size);
    const heldOk = heldDue <= Math.max(2, 0.05 * surely.size);
    const reschedOk = reschedExcused === 0 || reschedExcused <= 0.2 * (surely.size + reschedExcused);
    if (!omissionOk) info.push("omission");
    if (!heldOk) info.push("held");
    if (!reschedOk) info.push("resched");
    const cleared = D <= inp.today && due.size >= 1 && remaining === 0 && omissionOk && heldOk && reschedOk;
    const frozen = !cleared && D <= inp.today && due.size === 0 && clearedCards.size === 0 && surely.size === 0;

    // Streak: queue cleared OR >= 10 credited minutes; frozen days at most 3 in any 7.
    if (D <= inp.today) {
      const qualifies = cleared || total >= STREAK_MIN_MS;
      if (qualifies) {
        streak++;
        if (streak % 7 === 0) {
          let near = false;
          for (const w of weeks) if (Math.abs(w - D) <= 6) near = true;
          if (!near) { weeks.add(D); newWeeks.push(D); events.push(["week_chest", streak, D]); }
        }
      } else if (frozen && frozenDays.filter((x) => x >= D - 6).length < 3) {
        frozenDays.push(D);
      } else if (D < inp.today || frozen) {
        streak = 0;
      }
    }

    const dayOut: DayOut = {
      day: D, raw_reviews: rawN, raw_ms: rawMs, credited_reviews: credN, earned_ms: total,
      released_ms: prev?.released_ms ?? 0, prior_ms: prior, credited_ms: 0, ramp_min: ramp, flags, info,
      due_count: due.size, remaining, cleared, frozen, streak: D <= inp.today ? streak : 0,
      paid_knowledge: prev?.paid_knowledge ?? 0, paid_chests: prev?.paid_chests ?? 0, paid_power: prev?.paid_power ?? 0,
      prior_cards: prev?.prior_cards ?? 0, cards: cardsN, paid_cards: prev?.paid_cards ?? 0,
      paid_card_chests: prev?.paid_card_chests ?? 0,
    };
    out.push(dayOut);
    pending.push({ d: dayOut, prev, flagged: flags.length > 0 });
  }

  // Backfill budget: days older than yesterday release at most 2 x the day's limit per arrival day, oldest first.
  const budget = 2 * capM * 60_000;
  let used = inp.budgetUsed;
  for (const p of pending) {
    const want = p.d.earned_ms;
    if (want <= p.d.released_ms) continue;
    if (p.d.day >= inp.today - 1) { p.d.released_ms = want; continue; }
    const give = Math.max(0, Math.min(want - p.d.released_ms, budget - used));
    p.d.released_ms += give;
    used += give;
  }
  // Rows waiting in the queue are marked as such (shown in the reasons).
  for (const p of pending) {
    if (p.d.released_ms < p.d.earned_ms) {
      let waiting = p.d.earned_ms - p.d.released_ms;
      const list = (rowsByDay.get(p.d.day) ?? []).filter((r) => st.get(r.id)!.credit > 0).reverse();
      for (const r of list) { if (waiting <= 0) break; st.get(r.id)!.reason = "budget"; waiting -= st.get(r.id)!.credit; }
    }
  }

  // Payouts: only ever upward; events carry the difference.
  for (const p of pending) {
    const d = p.d;
    const eff = p.flagged ? Math.floor(d.released_ms / 2) : d.released_ms;
    d.credited_ms = eff;
    const k = Math.floor(eff / 60_000);
    if (k > d.paid_knowledge) { events.push(["knowledge", k - d.paid_knowledge, d.day]); d.paid_knowledge = k; }
    let bits = 0;
    TIERS_MIN.forEach((m, i) => { if (eff >= m * 60_000) bits |= 1 << i; });
    if (d.cleared) bits |= QC_BIT;
    for (let i = 0; i < 5; i++) {
      const b = 1 << i;
      if (bits & b && !(d.paid_chests & b)) { events.push(["chest", i + 1, d.day]); d.paid_chests |= b; }
    }
    const pw = Math.min(4, Math.floor(eff / 1_800_000));
    if (pw > d.paid_power) { events.push(["power", pw - d.paid_power, d.day]); d.paid_power = pw; }
    // Cards: XP pays the difference (only ever upward); each card chest pays once (bits).
    const cards = p.flagged ? Math.floor(d.cards / 2) : d.cards;
    if (cards > d.paid_cards) { events.push(["xp", cards - d.paid_cards, d.day]); d.paid_cards = cards; }
    for (let i = 0; i < cardTiers(inp.pro); i++) {
      const b = 1 << i;
      if (cards >= CARD_TIERS[i] && !(d.paid_card_chests & b)) { events.push(["card_chest", i + 1, d.day]); d.paid_card_chests |= b; }
    }
  }
  const todayOut = out.find((x) => x.day === inp.today);
  const nowStreak = todayOut ? todayOut.streak : streak;
  if (nowStreak !== inp.lastStreak) events.unshift(["streak", nowStreak, inp.today]);

  const status = new Map<number, { credited_ms: number; reason: string | null }>();
  for (const [id, s] of st) status.set(id, { credited_ms: s.credit, reason: s.credit > 0 && s.reason === null ? null : s.reason });
  return { newCards, status, days: out, budgetUsed: used, newWeeks, events, streak: nowStreak };
}
