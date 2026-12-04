# Art in game: plan notes

## Phone framing (deferred)

Home framing on landscape phones (844x390, 667x375) is main's behaviour, the same at every size:
`zoom_for(town)` with the camera centred. Two attempts to frame phones closer failed review and were
reverted (claude/paint-polish, December 2026). Raid framing was never meant to change, and
`raid_framing_is_unchanged_on_phones` pins it. `home_framing_equals_main` (logic/tests/screens.rs)
pins home.

What was tried, and why it failed:

1. **A zoom factor for short screens.** The factor was `phone_frame = (1 - 0.5*(1 - 1.6/aspect)) * 0.92`,
   applied to every target zoom.
   - It also hit raids. At raid start on 844 the bottom Ballista was under the troop tray, and a
     top-left one was half under the info panel.
   - When limited to home, it pushed the grown village's edge buildings under the HUD at 667. The
     bottom Farm sat under Collect all, and the top one under the shield.
   - Page tests tap fixed pixels at 844x390, so 6 taps moved (walls, Scholar's Hall).
2. **Fit between the HUD bars.** This stepped the zoom back toward `zoom_for` and slid the look point
   (a new `CamView::shift`) until no footprint centre was under a hard-coded HUD rect.
   - It passed its own unit test.
   - The verifier still failed it. At 1440 a fresh load sat about 90 px higher than main and touched
     the shield bar. At 844 and 667 the village was only about 10% bigger than main's and sat up and
     to the left.

Lessons for the next attempt:

- Footprint centres are the wrong test. Painted cards stand tall, so a roof reaches the HUD while its
  centre is clear. Test the card's top (`paint::top`) and the full footprint.
- The HUD rects were guesses. Read them from the laid-out Contract HUD (the page knows them), not
  from constants.
- Check the result against main with screenshots at 1440, 844 and 667 on both the grown village
  (tools/fixtures/grown-village.txt) and a new village before review. A green unit test was not
  enough twice.
- Keep raids, 1440 and pan/pinch out of it by construction: a home-only offset that is 0 above the
  phone height, with a test per size.
- A real fix may need the camera to frame a rectangle (a safe area), not a zoom scalar: the plot
  sits off-centre because `camera_pose` slides the look point with the zoom.
