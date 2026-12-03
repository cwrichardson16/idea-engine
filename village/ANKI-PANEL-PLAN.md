# Stonehaven panel on Anki's home screen: plan (draft, owner-approved idea, 2026-12-02)

Goal: when a linked player opens desktop Anki, the deck list screen shows a small Stonehaven panel: village picture, today's counted minutes (out of 90/180), Knowledge earned, cards today, next tier chest (Bronze 100 / Silver 300 / Gold 600 / Diamond 1,000 / Mythic 1,200), player level + XP bar, and an "Open game" link. Unlinked: a "Link Stonehaven" button (QR flow). It must never break Anki or other add-ons, and must never slow reviews.

Approach:
- Hook: gui_hooks.deck_browser_will_render_content: append one self-contained HTML block (scoped CSS under a unique id, no global JS, no external scripts). Clicks go via pycmd("stonehaven:...") handled in webview_did_receive_js_message (return handled only for our prefix).
- Data: read from the add-on's own local state (last server "state" reply cached on disk) — never block rendering on the network. Refresh the cache in a background QueryOp/thread after sync and every few minutes; re-render the deck browser when it changes (mw.deckBrowser.refresh() only when the deck browser is the current state).
- Art: one small village snapshot image (<150 KB) inlined as data URI, plus CSS for bars. No per-render disk scans.
- Failure policy: any exception in our hook is caught and logged; the hook then adds nothing. Panel can be hidden from Tools > Stonehaven > "Show panel on home screen" (on by default).
- Versions: Anki 2.1.50+ (manifest min_point_version 50); test on 2.1.66, 23.12, 24.x, 25.x; Windows + macOS; light/dark/night mode.
- Coexistence: Alec runs AMBOSS, AnKing, AnkiHub, Leaderboard, AnkiZoo, Review Heatmap, Remaining, etc., many of which also inject into the deck browser.

## Pressure test 2026-12-02: GO WITH CHANGES (all adopted)
1. Never call mw.deckBrowser.refresh() for our updates (it scrolls to top and recomputes the deck tree); update our panel in place via web.eval on our element id.
2. webview_did_receive_js_message: return the incoming `handled` untouched unless the message starts with "stonehaven:".
3. Register the deck_browser_will_render_content hook late (in profile_did_open) so add-ons that assign content.stats run before us; always append. Wrap the whole hook body in try/except (Anki removes a hook that raises: hookslib.py:130-133).
4. Serve the village image via mw.addonManager.setWebExports + /_addons/ path, not a data URI.
5. (Existing add-on) move SentStore writes off the main thread — sent to the anki-easy writer.
6. Guard on profile/mw.col, debounce after sync_did_finish.
7. Headless test harness per Anki version (aqt from PyPI: 2.1.50, 2.1.66, 23.12.1, 24.11, 25.9.5), offscreen, temp profile, with two stub add-ons (one replaces content.stats, one raises); assert our panel + stub content + deck tree render, scroll survives an update, pycmd results pass through. Raise min_point_version to the lowest passing version. Windows via a CI runner. Real add-on mix checked by hand on a tester's machine; the "Show panel" toggle is the escape hatch.
