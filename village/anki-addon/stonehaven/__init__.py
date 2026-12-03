"""Stonehaven: counts your Anki study in the Stonehaven game.

Reads the review log (read-only) and posts new reviews to the game's server.
Card ids are sent only as salted hashes; no card or deck content leaves Anki.
"""
try:
    from aqt import mw
except ImportError:  # imported outside Anki (unit tests, test_server.py)
    mw = None

if mw is not None:
    from . import addon

    addon.setup()
