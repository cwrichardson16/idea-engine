# Stonehaven art style guide: the C + D mix

The owner's pick (Dec 2026): C's clean glossy 3D-render shapes plus D's warmer colours and a bit more hand-made detail. It sits at **3 on the 1-5 scale** (1 = kids' toy, 3 = the Clash-like middle, 5 = grown-up stylised): exaggerated and chunky, colourful, heroic, never babyish.

Preview page (private): https://claude.ai/artifact/RuYTJxktxKFvGHT6Xchim3 (Keep L1-L8, a village mock with Keep L5 under the HUD, and the two reference pieces below).

All art is original and made in Gemini. Never copy Clash of Clans (or any other game's) art, characters or names.

## 1. Camera and tile fill

- Isometric, about 35 degrees from above, the plot's corner pointing at the viewer.
- Every building sits on a flat diamond of grass that is its plot. No thick base slab (Gemini adds one anyway; trim it when cutting out).
- Buildings are BIG and chunky: they fill 70-85% of the plot. Higher levels fill more of it (Keep L7-L8 about 85%).
- Same camera for every asset, so pieces can sit side by side in the village.

## 2. Lighting

- Warm sunlight from the upper left.
- Soft ambient occlusion where parts meet; short, soft contact shadows falling to the lower right.
- No hard black shadows, no rim-light glow, no night or dusk lighting on base assets.

## 3. Material feel

- Clean solid shapes with soft bevelled edges, slightly glossy and warm (from C).
- Hand-made touches (from D): slightly crooked timber beams, painted-looking wood grain and roof tiles, a little moss and wear on stone.
- Not plastic, not inflated, not photo-real.

## 4. Palette

| Role | Hex | Swatch |
|---|---|---|
| Terracotta roof, lit | `#CA6632` | ![](https://placehold.co/40x20/CA6632/CA6632.png) |
| Roof red, mid | `#A64C43` | ![](https://placehold.co/40x20/A64C43/A64C43.png) |
| Roof shade | `#62362D` | ![](https://placehold.co/40x20/62362D/62362D.png) |
| Honey timber | `#D79356` | ![](https://placehold.co/40x20/D79356/D79356.png) |
| Chestnut timber | `#8A4A1C` | ![](https://placehold.co/40x20/8A4A1C/8A4A1C.png) |
| Warm stone, lit | `#BEA191` | ![](https://placehold.co/40x20/BEA191/BEA191.png) |
| Stone shade | `#6B5E56` | ![](https://placehold.co/40x20/6B5E56/6B5E56.png) |
| Grass, lit | `#8EA03D` | ![](https://placehold.co/40x20/8EA03D/8EA03D.png) |
| Grass, mid (target lawn) | `#5C9A2E` | ![](https://placehold.co/40x20/5C9A2E/5C9A2E.png) |
| Gold accent | `#E3B869` | ![](https://placehold.co/40x20/E3B869/E3B869.png) |

Values were sampled from the Keep L5 and L8 renders. Banners and doors use the roof red. Gold is for top levels and trophies only.

## 5. Outline and shading

- No outlines of any kind. Form comes from light and shade only.
- Not flat colour, not cel-shaded with hard bands; smooth soft shading with a gentle highlight on the glossy surfaces.

## 6. Proportions

- Chunky but heroic: oversized heavy roofs, thick beams, sturdy stone bases, big doors.
- Never chibi, never toy-like, never bubbly. Think of a strong building drawn a bit larger than life.

## 7. Background and transparency

- Generate on a plain, pure white background with nothing outside the plot.
- Cut out to a transparent PNG (flood-fill the white from the border, remove enclosed white holes), then trim the base slab's side faces (about 26-32 px on a 1024 image).
- Ground is a separate seamless, calm, lush warm-green tile; keep it calmer than the buildings so they read on top.

## 8. Gemini prompt template

Use a fresh chat with a text-only prompt for the first piece. Do not attach the old round-2 art as a reference: Gemini copies its look.

```
Generate a square 1:1 image. A building asset for an original medieval village mobile strategy game. STYLE: a stylised 3D game render halfway between a clean glossy 3D render and hand-painted fantasy art: clean solid chunky 3D shapes with soft bevels and slightly glossy warm materials, plus hand-made detail (slightly crooked timber beams, hand-painted-looking wood grain and roof tiles, a little moss and wear). Warm saturated palette: warm terracotta-red roof tiles, honey and chestnut brown wood, warm grey stone, lush warm green grass, gold accents. Warm soft sunlight from the upper left, soft ambient occlusion, short soft shadows falling to the lower right. NO outlines, not flat, not realistic. Proportions chunky and heroic like a top mobile strategy game: oversized roof, thick beams, sturdy; never chibi, never toy-like. CAMERA: isometric, about 35 degrees from above, plot corner pointing at the viewer. The building is BIG and fills most of its square plot; the plot is a flat diamond of lush warm green grass with no thick base slab. Plain solid pure white background, nothing outside the plot, no text. THE BUILDING: {building, level, details}.
```

Next level, in the same chat (edit the previous image, one change per level):

```
Edit your previous image to make LEVEL {n}. Keep everything the same (style, camera, plot, white background) and ADD one thing: {one change}. Everything a bit bigger, filling more of the plot. Square 1:1, no text.
```

Other buildings, in the same chat:

```
Now a NEW, separate image (not an edit), in exactly the same style, warm lighting, camera, smooth lush green grass plot and white background as your previous images. THE BUILDING: {building, level, details}. Fills most of its plot. Square 1:1, no text.
```

Tips from making the Keep set:
- If the grass comes out olive or yellow, say "saturated lush green like a fresh spring lawn, not olive or yellow". A small "make the grass greener" edit often changes almost nothing; ask for a new image instead.
- If a level change is too subtle at 160px (L8's gold trim was), ask for it "much bolder and bigger", e.g. whole roofs in gold.
- "Something went wrong" errors clear on a retry.
- Check every level at 160px next to its neighbours; each pair needs one change you can see at that size.

## 9. Do and don't

Do:
- Keep C's clean, chunky 3D forms with D's warm colours and hand-made wear.
- Keep each building's signature in the same spot every level (Keep: the red door with the red banner over it).
- Grow by one visible change per level, and let the building fill more of the plot as it grows.

Don't:
- Thin dark outlines or flat vector colour (rejected A and B).
- Grey wash or neon grass.
- Toy-like, inflated, chibi shapes (the first C attempts).
- Reference images of the old art in the prompt.

Reference pieces (on the preview page above):
- **C keep** (glossy 3D render, round 2): take its clean shapes, bevels and gloss.
- **D keep** (hand-painted stylised, round 2): take its warm colour, crooked timber and painted texture.
