"""Harness stub add-on: a broken add-on whose deck-list hook raises. Anki (hooks_gen) removes a hook that
raises and re-raises, so that one draw fails whatever else is installed; the harness checks the NEXT draw
has the deck tree, the other stub and our panel, and that our hook was never removed.
The harness driver arms it after the first good draw, so it sits after Stonehaven's hook in the list."""
from aqt import gui_hooks

CALLS = []


def _boom(deck_browser, content):
    CALLS.append(1)
    raise RuntimeError("aa_stub_raise: deliberate failure")


def arm():
    gui_hooks.deck_browser_will_render_content.append(_boom)
