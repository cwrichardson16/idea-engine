"""Harness stub add-on: behaves like add-ons that REPLACE the deck list's stats and answer their own pycmds.
Registered at import, so its hook runs before Stonehaven's (which registers on profile_did_open)."""
from aqt import gui_hooks


def _stats(deck_browser, content):
    content.stats = "<div id='stub-stats'>STUB STATS REPLACED</div>"


def _msg(handled, message, context):
    if isinstance(message, str) and message.startswith("stubcmd:"):
        return (True, "stub-ok:" + message[len("stubcmd:"):])
    return handled


gui_hooks.deck_browser_will_render_content.append(_stats)
gui_hooks.webview_did_receive_js_message.append(_msg)
