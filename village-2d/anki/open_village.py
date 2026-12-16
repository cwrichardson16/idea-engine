"""How the Anki add-on chooses a window for the 2D build.

This is the decision in `village/anki-addon/stonehaven/addon.py` `open_village`,
pointed at an http(s) host of `village-2d/web/dist`. The add-on under `village/`
is not modified. `GAME_URL` is the address that host should be.

`village_in_anki` must be exactly true, and Qt must be 6.3 or newer, or the
game opens in the system browser. Qt WebEngine has no WebGPU; the 2D build
asks for WebGL, then canvas.
"""

GAME_URL = "http://127.0.0.1:4173/"


def window_supported(qt_version: str) -> bool:
    try:
        major, minor = (int(x) for x in qt_version.split(".")[:2])
    except (TypeError, ValueError):
        return False
    return (major, minor) >= (6, 3)


def choose_open(conf: dict, qt_version: str) -> str:
    """`webengine` loads GAME_URL inside Anki. `browser` hands it to the OS."""
    if conf.get("village_in_anki") is not True or not window_supported(qt_version):
        return "browser"
    return "webengine"
