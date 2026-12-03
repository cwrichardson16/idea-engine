// Card rewards (xp, card_chest) need migration 012's anki_days columns: without them the commit can't
// remember what it paid (paid_cards, paid_card_chests), so every batch would pay the same XP and chests
// again. This function may be deployed before 012: it asks once per instance whether the columns exist
// and, until they do, drops every card event (minutes, Knowledge and chests are unaffected).
// deno-lint-ignore no-explicit-any
type Any = any;

export const CARD_KINDS = new Set(["xp", "card_chest"]);
let ready = false; // once true it stays true (columns are never dropped)

/** True when anki_days has the 012 columns. A failed probe counts as "not ready" (pay nothing). */
export async function cardColumnsReady(admin: Any): Promise<boolean> {
  if (ready) return true;
  try {
    const { error } = await admin.from("anki_days").select("prior_cards, cards, paid_cards, paid_card_chests").limit(1);
    ready = !error;
  } catch {
    ready = false;
  }
  return ready;
}

/** The events to write: all of them when card columns exist, else all but the card kinds. */
export function gateCardEvents<E extends [string, ...unknown[]]>(events: E[], cardsReady: boolean): E[] {
  return cardsReady ? events : events.filter((e) => !CARD_KINDS.has(e[0]));
}

/** For tests: forget the cached answer. */
export function _resetCardGate() {
  ready = false;
}
