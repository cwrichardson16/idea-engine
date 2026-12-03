// The function deployed before migration 012 must pay no card rewards (else every batch pays them again).
import { assertEquals } from "jsr:@std/assert@1";
import { _resetCardGate, cardColumnsReady, gateCardEvents } from "./cards_gate.ts";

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
  _resetCardGate();
  const calls = { n: 0 };
  const ok = await cardColumnsReady(stub({ code: "42703", message: 'column anki_days.prior_cards does not exist' }, calls));
  assertEquals(ok, false);
  assertEquals(gateCardEvents(events, ok), [["knowledge", 12, 5], ["chest", 1, 5]]);
});

Deno.test("a probe that throws counts as not ready", async () => {
  _resetCardGate();
  // deno-lint-ignore no-explicit-any
  const broken: any = { from: () => { throw new Error("network"); } };
  assertEquals(await cardColumnsReady(broken), false);
});

Deno.test("with 012's columns: every event kept, and the answer is cached", async () => {
  _resetCardGate();
  const calls = { n: 0 };
  const admin = stub(null, calls);
  assertEquals(await cardColumnsReady(admin), true);
  assertEquals(await cardColumnsReady(admin), true);
  assertEquals(calls.n, 1);
  assertEquals(gateCardEvents(events, true), events);
});
