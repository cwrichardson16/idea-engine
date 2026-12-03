// The function deployed before migration 012 must pay no card rewards (else every batch pays them again).
import { assertEquals } from "jsr:@std/assert@1";
import { cardColumnsReady, gateCardEvents } from "./cards_gate.ts";

const events: [string, number, number][] = [["knowledge", 12, 5], ["xp", 300, 5], ["chest", 1, 5], ["card_chest", 1, 5]];

// deno-lint-ignore no-explicit-any
const stub = (error: unknown, calls: { n: number }): any => ({
  from: (t: string) => ({
    select: (cols: string) => ({
      limit: () => {
        calls.n++;
        assertEquals([t, cols], ["anki_days", "prior_cards, cards, paid_cards, paid_card_chests"]);
        return Promise.resolve({ data: [], error });
      },
    }),
  }),
});

Deno.test("without 012's columns: card events are dropped, the rest kept", async () => {
  const calls = { n: 0 };
  const ok = await cardColumnsReady(stub({ code: "42703", message: 'column anki_days.prior_cards does not exist' }, calls));
  assertEquals(ok, false);
  assertEquals(gateCardEvents(events, ok), [["knowledge", 12, 5], ["chest", 1, 5]]);
});

Deno.test("a probe that throws counts as not ready", async () => {
  // deno-lint-ignore no-explicit-any
  const broken: any = { from: () => { throw new Error("network"); } };
  assertEquals(await cardColumnsReady(broken), false);
});

Deno.test("with 012's columns: every event kept", async () => {
  const calls = { n: 0 };
  assertEquals(await cardColumnsReady(stub(null, calls)), true);
  assertEquals(gateCardEvents(events, true), events);
});

// The skeptic's case: 012 rolled back while this function stays warm. The answer must follow the columns
// on every batch, else the stored days (no paid_cards) would pay the same XP and card chests again.
Deno.test("not cached: columns seen, then dropped by the 012 rollback -> card events stop", async () => {
  const calls = { n: 0 };
  let err: unknown = null;
  // deno-lint-ignore no-explicit-any
  const admin: any = { from: (t: string) => stub(err, calls).from(t) };
  assertEquals(await cardColumnsReady(admin), true);
  err = { code: "42703", message: "column anki_days.prior_cards does not exist" };
  const ok = await cardColumnsReady(admin);
  assertEquals(ok, false);
  assertEquals(calls.n, 2);
  assertEquals(gateCardEvents(events, ok), [["knowledge", 12, 5], ["chest", 1, 5]]);
});
