# Your study data

Draft. The same words are in the game (Settings → "What we keep", and the friends board's
"Your study data" link). Checked against the code on 2026-12-04; if the code changes, change
this too.

## What Stonehaven keeps

**From Anki, once you link it** (the add-on sends it; card IDs are scrambled on your computer
before anything leaves it):

- each review: when it happened, how long it took, which answer button you pressed and the new
  interval;
- when you link: your cards' due dates and intervals, and your last 30 days of review counts and
  minutes (only used to compare before and after);
- from that, per day: reviews, counted minutes, counted cards, your streak and how many cards
  were due.

**Never** the words on your cards, your deck names or your notes.

**From the game:** your village (the save), your raids, your friends list and friend code,
feedback you send (with a copy of your village and basic device facts such as screen size, to
help fix the bug) and the days you open the
game.

## Who sees it

- **Friends you accept:** your name, Keep level, trophies and study minutes this week (the last 7
  Anki days). Someone who has only asked, or whom you've only asked, sees your name and nothing
  else.
- **Players who find you in Multiplayer:** your name, Keep level, trophies and your village's
  layout, so they can attack it. Never your study numbers.
- **Conner, who makes the game:** everything above, to run the test and fix bugs. Nobody else.
  It is never sold.

## Removing it

- **Settings → Erase my data** (type ERASE to confirm) deletes all of it straight away: your
  village, Anki link and study history, friends, raids, feedback, and your copies in the daily
  backups, then your account. The game starts over as a new player.
- Raids you were in stay in the other player's history, without you in them.
- Feedback already e-mailed to Conner may stay in his inbox. Feedback in the game's database is
  deleted after 90 days anyway.
- Removing the Anki add-on stops anything new being sent.

## For Conner: how the erase works (migration 020)

- `public.erase_me('ERASE')`, called by the signed-in player only. It takes no player id, so a
  player can only ever erase themselves. anon can't call it; a wrong word erases nothing; a
  phone whose village was moved away by a restore code can't erase it.
- Deletes the player's rows in: players, saves, save_history, save_flags, bases, events, visits,
  survey, bug_reports, restore_codes, friends (both directions), friend_codes, friend_tries,
  every anki_* table (batches, budget, cards, claims, codes, colls, days, devices, due, links,
  qr, reviews, week_chests), and backup.rows. Then the auth user (auth.users, with its sessions
  and identities).
- Raids: unfinished ones and raids against bots are deleted. Finished raids with another player
  are kept so their stars, trophies and loot history (and any loot they haven't collected yet)
  stay; the erased player's side is blanked (attacker or defender set to empty, their army or
  base plan removed).
- Not touched: bots and rule tables, and `restore_attempts` (an IP's try counter, no player id).
- Checked by `supabase/tests/020_erase_check.sh` on a local stack (never production) and end to
  end by `supabase/tests/erase_local.sh`.
- Not applied to production yet: applying 020 is a production database change, so it needs
  Conner's OK.
