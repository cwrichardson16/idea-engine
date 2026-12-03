# Stonehaven panel on Anki's home screen: plan (draft, owner-approved idea, 2026-12-02)

Goal: when a linked player opens desktop Anki, the deck list screen shows a small Stonehaven panel: village picture, today's counted minutes (out of 90/180), Knowledge earned, cards today, next tier chest (Bronze 100 / Silver 300 / Gold 600 / Diamond 1,000 / Mythic 1,200), player level + XP bar, and an "Open game" link. Unlinked: a "Link Stonehaven" button (QR flow). It must never break Anki or other add-ons, and must never slow reviews.

Approach:
- Hook: gui_hooks.deck_browser_will_render_content: append one self-contained HTML block (scoped CSS under a unique id, no global JS, no external scripts). Clicks go via pycmd("stonehaven:...") handled in webview_did_receive_js_message (return handled only for our prefix).
- Data: read from the add-on's own local state (last server "state" reply cached on disk) — never block rendering on the network. Refresh the cache in a background QueryOp/thread after sync and every few minutes; re-render the deck browser when it changes (mw.deckBrowser.refresh() only when the deck browser is the current state).
- Art: one small village snapshot image (<150 KB) inlined as data URI, plus CSS for bars. No per-render disk scans.
- Failure policy: any exception in our hook is caught and logged; the hook then adds nothing. Panel can be hidden from Tools > Stonehaven > "Show panel on home screen" (on by default).
- Versions: Anki 2.1.50+ (manifest min_point_version 50); test on 2.1.66, 23.12, 24.x, 25.x; Windows + macOS; light/dark/night mode.
- Coexistence: Alec runs AMBOSS, AnKing, AnkiHub, Leaderboard, AnkiZoo, Review Heatmap, Remaining, etc., many of which also inject into the deck browser.
