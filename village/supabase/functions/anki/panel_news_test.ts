// The Anki panel's streak and village news (panel_view.ts), and loadPanel's reads (only the paired
// player's rows, no writes, a failed read leaves its part out).
import { assertEquals } from "jsr:@std/assert@1";
import { loadPanel, NEWS_MAX, newsBlock, readSave, streakBlock } from "./panel_view.ts";

// deno-lint-ignore no-explicit-any
type Any = any;

// logic/tests/save.rs FROZEN v19 (as panel_view_test.ts): two Fighters queued at 61,000; "You were
// raided" open with 300 Gold and 100 Grain.
const V19 = "1900,1500,40,52,21;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,90000;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,40000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20000,260,3,2,0,1,20000,72000000,79200000,5#19,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,1,1,1,1;1,60000,3660000#1;5000;0.15000;1#aaaaaaaa-0000-4000-8000-000000000001:lost_gold,aaaaaaaa-0000-4000-8000-000000000001:trap;300.100#350,1234;dragonknight.3";
const kept = (town: string, then = 0, wall = 0) => `v2|${then}|${town}@${wall}`;
/** Building `id`'s job ends at village ms `end`. */
const job = (town: string, id: number, end: number) => town.replace(new RegExp(`;${id},(\\d+),(\\d+),(\\d+),(\\d+),0,`), `;${id},$1,$2,$3,$4,${end},`);
const closed = (town: string) => town.split("#").map((s, i) => (i === 11 ? s.split(";")[0] : s)).join("#");
const now = Date.UTC(2026, 11, 3, 12);

Deno.test("news: raids, shield, chests, jobs and the army, most important first", () => {
  // Barracks (id 2) ends at village 5,000, the Mint (id 4) at 3 h; village time 1,000 now.
  const save = readSave(kept(job(job(V19, 2, 5000), 4, 10_800_000), 1000, 0), 0)!;
  assertEquals(save.jobs, [{ k: 6, left_ms: 4000 }, { k: 1, left_ms: 10_799_000 }]);
  assertEquals(save.builders_busy, 1, "one Mason's Lodge: busy");
  const ev = [
    { kind: "lost_gold", n: 9100, applied: false }, { kind: "lost_grain", n: 50, applied: false },
    { kind: "refund_grain", n: 150, applied: false }, { kind: "lost_gold", n: 1, applied: true },
    { kind: "card_chest", n: 1, applied: false }, { kind: "card_chest", n: 2, applied: false },
    { kind: "card_chest", n: 3, applied: true },
  ];
  assertEquals(newsBlock(save, ev, now + 13.2 * 3_600_000, now), [
    { kind: "raided", gold: 9400, grain: 0 },
    { kind: "shield", hours: 14 },
    { kind: "chests", n: 2 },
    { kind: "upgrade", k: 6, name: "Barracks", left_min: 1 },
    { kind: "upgrade", k: 1, name: "Mint", left_min: 180 },
  ].slice(0, NEWS_MAX - 1).concat([{ kind: "army", left_min: 2 } as Any]));
});

Deno.test("news: finished while away reads 0 left; nothing to say is an empty list", () => {
  const later = readSave(kept(closed(job(V19, 2, 5000)), 1000, 0), 999_999)!;
  assertEquals(later.raided_gold + later.raided_grain, 0);
  assertEquals(newsBlock(later, [], now - 1, now), [
    { kind: "upgrade", k: 6, name: "Barracks", left_min: 0 },
    { kind: "army", left_min: 0 },
  ]);
  assertEquals(newsBlock(null, [], null, now), []);
  // An empty training queue says nothing about the army.
  const idle = readSave(kept(closed(V19).replace("#0,0#3,2,1", "##3,2,1")), 0)!;
  assertEquals([idle.army_left_ms, newsBlock(idle, [], null, now)], [null, []]);
});

Deno.test("news: at most 5, and the army stays in view", () => {
  let town = closed(V19);
  for (const id of [2, 3, 4, 5, 11, 12]) town = job(town, id, id * 100_000);
  const save = readSave(kept(town), 0)!;
  assertEquals(save.jobs.length, 6);
  const n = newsBlock(save, [], null, 0);
  assertEquals(n.length, NEWS_MAX);
  assertEquals(n.map((x: Any) => x.kind), ["upgrade", "upgrade", "upgrade", "upgrade", "army"]);
});

Deno.test("streak: today's run (or yesterday's) and 7 days, today last", () => {
  const rows = [{ day: 100, streak: 3 }, { day: 101, streak: 4 }, { day: 102, streak: 0 }, { day: 104, streak: 1 }, { day: 105, streak: 2 }];
  assertEquals(streakBlock(rows, 105), { days: 2, week: [false, true, true, false, false, true, true] });
  assertEquals(streakBlock(rows, 106), { days: 2, week: [true, true, false, false, true, true, false] });
  assertEquals(streakBlock([], 50), { days: 0, week: [false, false, false, false, false, false, false] });
});

/** A stand-in for the service client: records every query's filters, answers from fixed rows. Any
 *  write method would be missing, so a write throws (loadPanel then answers {}). */
function fakeAdmin(rows: Record<string, Any>, fail: string[] = []) {
  const calls: string[] = [];
  return {
    calls,
    from(table: string) {
      const f: string[] = [];
      const q: Any = {
        select(c: string) { f.push(`select ${c}`); return q; },
        eq(c: string, v: unknown) { f.push(`${c}=${v}`); return q; },
        gte(c: string, v: unknown) { f.push(`${c}>=${v}`); return q; },
        lte(c: string, v: unknown) { f.push(`${c}<=${v}`); return q; },
        in(c: string, v: unknown[]) { f.push(`${c} in ${v.join("|")}`); return q; },
        maybeSingle() { return q; },
        then(res: Any) {
          calls.push(`${table}: ${f.join(" ")}`);
          return res(fail.includes(table) ? { data: null, error: { message: "no" } } : { data: rows[table], error: null });
        },
      };
      return q;
    },
  };
}

Deno.test("loadPanel: only the paired player's rows, four reads, no writes", async () => {
  const admin = fakeAdmin({
    players: { display_name: "Ada", shield_until: new Date(now + 3_600_000).toISOString() },
    saves: { text: kept(V19) },
    events: [{ kind: "card_chest", n: 1, applied: false }],
    anki_days: [{ day: 200, streak: 5 }, { day: 199, streak: 4 }],
  });
  const out = await loadPanel(admin, "P1", now, 200);
  assertEquals(admin.calls.length, 4);
  for (const c of admin.calls) assertEquals(/\b(id|player_id)=P1\b/.test(c), true, c);
  assertEquals(admin.calls.every((c) => c.includes(" select ") || c.includes(": select ")), true);
  assertEquals(out.streak, { days: 5, week: [false, false, false, false, false, true, true] });
  assertEquals(out.news.map((n: Any) => n.kind), ["raided", "shield", "chests", "army"]);
  assertEquals([out.player.name, out.builders, out.builders_free, out.player.dragon_knight_level], ["Ada", 1, 1, 3]);
});

Deno.test("loadPanel: a failed read leaves its part out, the rest still shows", async () => {
  const half = await loadPanel(fakeAdmin({ players: null, saves: null }, ["events", "anki_days"]), "P1", now, 200);
  assertEquals([half.news, half.streak, half.player.level], [undefined, undefined, 1]);
  // No Anki day given (an older caller): no streak read at all.
  const admin = fakeAdmin({ players: null, saves: null, events: [] });
  const old = await loadPanel(admin, "P1", now);
  assertEquals([old.streak, admin.calls.length], [undefined, 3]);
});
