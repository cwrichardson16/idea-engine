# Friends board

A friends leaderboard: add friends by a short code, accept or remove them, and race them
on two tabs.

- **Friends**: you and your friends, ranked by trophies (PvP trophies, `players.trophies`).
- **Study this week**: counted Anki minutes over each player's last 7 Anki days
  (`anki_days.credited_ms`, their own day boundary). These are the minutes the game
  already pays for, so the server has them for every linked player.

Each row: rank (ties share a rank), a tiny Keep, name, Keep level, trophies (and minutes on
the study tab). Your own row has an amber ring.

## Where things are

| Part | File |
|---|---|
| Server: tables, RLS, functions | `supabase/migrations/019_friends_board.sql` |
| Rollback | `supabase/rollback/019_friends_board_down.sql` |
| Server check (local stack) | `supabase/tests/019_friends_check.sh <db container>` |
| Real build vs a local stack | `supabase/tests/friends_local.sh` + `friends_local.test.contract` |
| Client requests and replies | `data/src/lib.rs` (`fboard`, `fadd`, `faccept`, `fremove`) |
| Client logic (ranking, polling, notes) | `logic/src/friends.rs`, tests `logic/tests/friends.rs` |
| Panel and home button | `app.contract` (`friends-open`, `friends`), page tests `friends.test.contract` |

## Rules

- Friends are not in the save. No change to `put_save`, `get_state` or SAVE_CONTRACT.
- Only friends see each other's numbers. A pending request shows a name only. The tables
  have RLS on, no policies and no grants; players reach them only through
  `friends_board`, `friend_add`, `friend_accept` and `friend_remove`.
- Codes: 6 characters from `ABCDEFGHJKMNPQRSTUVWXYZ23456789`, made on first open.
- Limits (`friend_limits()`): 10 code tries an hour, 20 wrong codes a day, 50 friends and
  asks per player, 30 asks waiting on one player.
- Adding the code of someone who already asked you makes you friends at once.
- Remove also declines a request or takes back your own ask.
- The board is read when the panel opens and every 30 s while it is open; never otherwise.
- A server without 019 answers 404: the panel says "Friends aren't open yet: coming soon".

## Releasing

019 is not applied to production by this change. Apply it (after 018) before or with the
release that ships the panel; the panel is safe either way.
