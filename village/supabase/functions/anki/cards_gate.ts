// Card rewards (xp, card_chest) need migration 012's anki_days columns: without them the commit can't
// remember what it paid (paid_cards, paid_card_chests), so every batch would pay the same XP and chests
// again. This function may be deployed before 012, and 012 may be rolled back while it stays deployed
// (rollback/012_cards_lore_xp_down.sql drops the columns), so it asks on EVERY batch whether the columns
// exist (one tiny select) and, when they don't, drops every card event (minutes, Knowledge and chests are
// unaffected). Never cached: a warm instance that saw the columns must notice them gone.
// deno-lint-ignore no-explicit-any
type Any = any;

export const CARD_KINDS = new Set(["xp", "card_chest"]);

/** True when anki_days has the 012 columns now. A failed probe counts as "not ready" (pay nothing). */
export async function cardColumnsReady(admin: Any): Promise<boolean> {
  try {
    const { error } = await admin.from("anki_days").select("prior_cards, cards, paid_cards, paid_card_chests").limit(1);
    return !error;
  } catch {
    return false;
  }
}

/** The batch's card payout when the columns may be missing: when not ready, drop the card events AND put
 *  every day's paid_cards / paid_card_chests back to what was loaded (0 for a new day), so nothing records
 *  a payment that wasn't written. A probe that fails for a moment while 012 IS present then only delays
 *  the payout: the next batch pays those XP and chests, once. Changes `out` in place. */
export function gateCardPayout<E extends [string, ...unknown[]]>(
  out: { events: E[]; days: { day: number; paid_cards: number; paid_card_chests: number }[] },
  loaded: Map<number, { paid_cards?: number; paid_card_chests?: number }>,
  cardsReady: boolean,
): void {
  out.events = gateCardEvents(out.events, cardsReady);
  if (cardsReady) return;
  for (const d of out.days) {
    const prev = loaded.get(d.day);
    d.paid_cards = Number(prev?.paid_cards ?? 0);
    d.paid_card_chests = Number(prev?.paid_card_chests ?? 0);
  }
}

/** The events to write: all of them when card columns exist, else all but the card kinds. */
export function gateCardEvents<E extends [string, ...unknown[]]>(events: E[], cardsReady: boolean): E[] {
  return cardsReady ? events : events.filter((e) => !CARD_KINDS.has(e[0]));
}
