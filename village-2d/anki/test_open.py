import unittest

from open_village import GAME_URL, choose_open, window_supported


class OpenVillage(unittest.TestCase):
    def test_qt_gate(self):
        self.assertFalse(window_supported("6.2.4"))
        self.assertTrue(window_supported("6.3.0"))
        self.assertTrue(window_supported("6.8.1"))
        self.assertFalse(window_supported("not-a-version"))

    def test_flag_and_fallback(self):
        self.assertEqual(choose_open({}, "6.8.0"), "browser")
        self.assertEqual(choose_open({"village_in_anki": False}, "6.8.0"), "browser")
        self.assertEqual(choose_open({"village_in_anki": True}, "6.2.4"), "browser")
        self.assertEqual(choose_open({"village_in_anki": True}, "6.3.0"), "webengine")

    def test_game_url_is_http(self):
        self.assertTrue(GAME_URL.startswith("http://") or GAME_URL.startswith("https://"))
        self.assertNotIn("file:", GAME_URL)


if __name__ == "__main__":
    unittest.main()
