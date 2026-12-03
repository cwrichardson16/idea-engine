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

/** The events to write: all of them when card columns exist, else all but the card kinds. */
export function gateCardEvents<E extends [string, ...unknown[]]>(events: E[], cardsReady: boolean): E[] {
  return cardsReady ? events : events.filter((e) => !CARD_KINDS.has(e[0]));
}
