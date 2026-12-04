#!/usr/bin/env node
// Cuts the approved painted art (village/artifacts/level-art/round2, kept out of git:
// ~150 MB of 1024px PNGs) into the menu pictures the game ships:
//   assets/icons/b-<pic>-<level>.webp    every building kind × level (256×256)
//   assets/portraits/<troop>-<level>.webp  every troop × level (240×300, the card slot)
//   assets/portraits/<hero>-<look>.webp   the Dragon Knight's six looks (300×300)
//
// Per picture: the flat cream background goes (flood fill from the border at 8%
// fuzz, the art's own background colour); the tile's thick side and the shadow
// under it go (a cut along the tile's top face, found from its dark green side
// band); buildings keep the top face as a pad, troops and heroes lose it too
// (a second fill from the face's front edge) so the figure fills its card; a
// 1px erode + blur feathers the edge so no cream fringe is left; then trim and fit.
// Only ImageMagick (`magick`) and Node/Bun; the same input always writes the same
// files. Run from anywhere:
//   node village/tools/art-cutout.mjs --src <round2 dir> [--only keep,bowman] [--sheet out.png]
// The pixel work is plain JS on raw RGB so every step is visible and deterministic.
// CUT_DEBUG=1 prints each tile fit; CUT_SAVE=<dir> keeps each full-size cut-out to look at.

import { execFileSync } from "node:child_process";
import { mkdirSync, existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const village = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (name, dflt) => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 ? args[i + 1] : dflt;
};
const src = resolve(opt("src", join(village, "artifacts/level-art/round2")));
const only = opt("only", "") ? opt("only", "").split(",") : null;
const sheet = opt("sheet", "");

// The game's names (screens::pic, Troop::key, Hero::key) → the art folders.
export const BUILDINGS = {
  keep: ["keep", 8], mint: ["mint", 12], farm: ["farm", 12], treasury: ["treasury", 11],
  granary: ["granary", 11], lodge: ["masons-lodge", 1], barracks: ["barracks", 10],
  muster: ["muster-ground", 6], ballista: ["ballista", 10], watchtower: ["watchtower", 10],
  wall: ["wall", 8], trebuchet: ["trebuchet", 6], powderkeg: ["powder-keg", 5],
  snare: ["snare", 3], greatkeg: ["great-keg", 3], scholarshall: ["scholars-hall", 6],
  skyguard: ["skyguard", 6], magetower: ["mage-tower", 6], chapel: ["chapel", 3], skykeg: ["sky-keg", 3],
};
export const TROOPS = {
  fighter: "spearman", archer: "bowman", brute: "lancer", looter: "cutpurse",
  sapper: "sapper", balloon: "balloonist", wizard: "wizard",
};
export const TROOP_LEVELS = 5;
export const HERO_LOOKS = 6;

// Per-picture fixes found by looking at every output (the default fuzz is 8%).
const FUZZ = {
  // Look 5 and 6 have soft wing shadows on the cream beside the tile.
  "dragon-knight/look5": 0.15,
  "dragon-knight/look6": 0.15,
  // Skyguard 5 and 6: a light shadow beside the plinth.
  "skyguard/L5": 0.12,
  "skyguard/L6": 0.12,
};
// Pictures with a lighter-than-cream patch shut in by shadow (look 5 and 6's
// pasted backdrop): light, grey pockets of 200+ pixels go too.
const LIGHT_POCKETS = new Set(["dragon-knight/look5", "dragon-knight/look6", "skyguard/L5", "skyguard/L6"]);
// Figures where the shadow's teal survived the fills (beside the bow, round the
// feet): every greenish pixel goes. Nothing on these two is green.
const NO_GREEN = new Set(["bowman/L3", "spearman/L1"]);
// Look 6 stands on a glowing rainbow pad. The pad's top face (corners in the
// 1024 frame) goes, but warm gold (the dragon's legs and tail) and the red
// toes round his feet stay.
const PADS = {
  "dragon-knight/look6": { quad: [[563, 570], [825, 666], [640, 786], [400, 700]], feet: [[360, 625, 435, 695], [445, 685, 520, 750], [590, 590, 665, 650]] },
};
// Wall 6 to 8: the grass pad is mottled with light blotches; tile pixels are
// evened out with a blur of the tile alone.
const SMOOTH_GRASS = new Set(["wall/L6", "wall/L7", "wall/L8"]);
// Level-1 Farm, Granary and Mint are a few small things on a big empty pad: the
// picture zooms in on them. The box is what is not tile green (the scarecrow,
// the sacks, the coins), grown by `margin` of its size, squared (the plate
// is square) and at least `least` of the tile's width; the pad outside it fades out over `fade` of the box, so the
// ground has soft edges instead of a hard cut.
const ZOOM = {
  "farm/L1": { margin: 0.15, least: 0.66, fade: 0.05 },
  "granary/L1": { margin: 0.15, least: 0.66, fade: 0.05 },
  "mint/L1": { margin: 0.15, least: 0.66, fade: 0.05 },
};

const S = 1024;

function readRgb(file) {
  const buf = execFileSync("magick", [file, "-resize", `${S}x${S}!`, "-depth", "8", "-alpha", "off", "-colorspace", "sRGB", "rgb:-"], { maxBuffer: 64 << 20 });
  if (buf.length !== S * S * 3) throw new Error(`${file}: unexpected size ${buf.length}`);
  return buf;
}

// Hue in degrees (0 red, 120 green, 240 blue).
function hue(r, g, b) {
  const mx = Math.max(r, g, b), mn = Math.min(r, g, b), d = mx - mn;
  if (d === 0) return 0;
  const h = mx === r ? ((g - b) / d) % 6 : mx === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return (h * 60 + 360) % 360;
}
const lum = (r, g, b) => 0.299 * r + 0.587 * g + 0.114 * b;
const dist = (px, i, c) => Math.hypot(px[i] - c[0], px[i + 1] - c[1], px[i + 2] - c[2]) / (255 * Math.sqrt(3));

// Flood `alpha` to 0 from `seeds` over pixels within `fuzz` of `ref` (ImageMagick's
// floodfill rule: each pixel against the target colour, 4-connected).
function flood(px, alpha, seeds, ref, fuzz, allowed = () => true) {
  const seen = new Uint8Array(S * S);
  const stack = [];
  for (const s of seeds) if (!seen[s] && alpha[s] && dist(px, s * 3, ref) <= fuzz && allowed(s)) { seen[s] = 1; stack.push(s); }
  while (stack.length) {
    const p = stack.pop();
    alpha[p] = 0;
    const x = p % S, y = (p / S) | 0;
    const ns = [x > 0 ? p - 1 : -1, x < S - 1 ? p + 1 : -1, y > 0 ? p - S : -1, y < S - 1 ? p + S : -1];
    for (const n of ns) {
      if (n < 0 || seen[n] || !alpha[n]) continue;
      seen[n] = 1;
      if (dist(px, n * 3, ref) <= fuzz && allowed(n)) stack.push(n);
    }
  }
}

function median(xs) {
  const s = [...xs].sort((a, b) => a - b);
  return s.length ? s[s.length >> 1] : 0;
}

// Tile green: mint on top, a darker green or teal side (green over red, blue at most a little over green).
const isTile = (px, i) => px[i + 1] > px[i] + 8 && px[i + 1] > px[i + 2] - 12 && px[i + 1] > 80;

function cutout(file, key, mode, { noZoom = false } = {}) {
  const px = readRgb(file);
  const alpha = new Uint8Array(S * S).fill(255);
  // 1. The cream: its colour is the border's median; fill in from every border pixel.
  const border = [];
  for (let k = 0; k < S; k++) border.push(k, (S - 1) * S + k, k * S, k * S + S - 1);
  const ref = [0, 1, 2].map((c) => median(border.map((p) => px[p * 3 + c])));
  flood(px, alpha, border, ref, FUZZ[key] ?? 0.08);
  // Cream shut in by the figure (between a wing and a body): pockets of at
  // least 200 pixels within 4% of the cream go too.
  {
    const light = LIGHT_POCKETS.has(key);
    const pocket = (p) => {
      if (dist(px, p * 3, ref) <= 0.04) return true;
      if (!light) return false;
      const r = px[p * 3], g = px[p * 3 + 1], b = px[p * 3 + 2];
      return lum(r, g, b) > 185 && Math.max(r, g, b) - Math.min(r, g, b) < 40;
    };
    const seen = new Uint8Array(S * S);
    for (let p = 0; p < S * S; p++) {
      if (seen[p] || !alpha[p] || !pocket(p)) continue;
      const region = [p], stack = [p];
      seen[p] = 1;
      while (stack.length) {
        const q = stack.pop();
        const x = q % S, y = (q / S) | 0;
        for (const m of [x > 0 ? q - 1 : -1, x < S - 1 ? q + 1 : -1, y > 0 ? q - S : -1, y < S - 1 ? q + S : -1]) {
          if (m >= 0 && !seen[m] && alpha[m] && pocket(m)) { seen[m] = 1; stack.push(m); region.push(m); }
        }
      }
      if (region.length >= 200) for (const q of region) alpha[q] = 0;
    }
  }

  // 2. The tile: per column, the lowest opaque pixel is the bottom of its side
  // band when it is tile green. The band's height (dark green above that
  // bottom) is the same everywhere; the top face ends where the band starts.
  // A few late levels pave the tile in stone: then the tile is whatever is
  // well away from the cream (the soft shadow under it is close to cream).
  const findBottom = (isPart) => {
    const bottom = new Int32Array(S).fill(-1);
    for (let x = 0; x < S; x++) {
      for (let y = S - 1; y >= 0; y--) {
        const p = y * S + x;
        // The lowest run of 8 tile pixels (a soft shadow under the tile
        // can sit below it, not quite cream).
        if (!alpha[p] || !isPart(p)) continue;
        let run = 1;
        while (run < 8 && y - run >= 0 && isPart(p - run * S)) run++;
        if (run < 8) continue;
        bottom[x] = y;
        break;
      }
    }
    return bottom;
  };
  // The tile's outline at the bottom is a V: two straight edges meeting at its
  // front corner, the tile's lowest point. Each edge is fitted (median slope
  // over point pairs, then again without the points that hang below it: a wall
  // or banner pole in front of the side band), so nothing standing over the
  // edge bends the cut. The tile is symmetric about that corner, so its right
  // end mirrors its left (a shadow running off the picture can't stretch it).
  const fit = (bottom, lo, hi) => {
    let pts = [];
    for (let x = Math.round(lo); x <= hi; x++) if (bottom[x] >= 0) pts.push([x, bottom[x]]);
    let line = [0, 0];
    for (let pass = 0; pass < 3 && pts.length >= 8; pass++) {
      const slopes = [];
      const step = Math.max(1, Math.floor(pts.length / 60));
      for (let i = 0; i < pts.length; i += step)
        for (let j = i + step; j < pts.length; j += step)
          if (pts[j][0] - pts[i][0] >= 30) slopes.push((pts[j][1] - pts[i][1]) / (pts[j][0] - pts[i][0]));
      const k = median(slopes);
      line = [k, median(pts.map(([x, y]) => y - k * x))];
      pts = pts.filter(([x, y]) => y - (line[0] * x + line[1]) <= 3);
    }
    return line;
  };
  const plausible = (k, sign) => sign * k >= 0.48 && sign * k <= 0.95;
  const geometry = (isPart) => {
    const bottom = findBottom(isPart);
    const cols = [...bottom.keys()].filter((x) => bottom[x] >= 0);
    if (cols.length < 100) return null;
    // The front corner: the lowest point of the bottom smoothed over 31 columns.
    let cx = -1, best = -1;
    for (const x of cols) {
      const ys = [];
      for (let d = -15; d <= 15; d++) if (bottom[x + d] >= 0) ys.push(bottom[x + d]);
      const m = median(ys);
      if (ys.length > 20 && m > best) { best = m; cx = x; }
    }
    const x0 = cols[0];
    // Its right end: where the tile really ends, but never past 5% beyond the mirror of its left.
    const half = cx - x0, x1 = Math.min(S - 1, cols[cols.length - 1], Math.round(cx + 1.05 * half));
    if (half < 150) return null;
    const left = fit(bottom, x0 + 0.08 * 2 * half, cx - 0.08 * 2 * half);
    const right = fit(bottom, cx + 0.08 * 2 * half, x1 - 0.08 * 2 * half);
    return { bottom, x0, x1, cx, left, right };
  };
  const green = geometry((p) => isTile(px, p * 3));
  const paved = () => geometry((p) => alpha[p] && dist(px, p * 3, ref) > 0.14);
  const ok = (g) => g && plausible(g.left[0], 1) && plausible(g.right[0], -1);
  let g = ok(green) ? green : null;
  if (!g) {
    const alt = paved();
    g = ok(alt) ? alt : green || alt;
  }
  if (!g) throw new Error(`${key}: no tile found`);
  // One edge still off (hidden behind things): mirror the other about the corner.
  if (!plausible(g.left[0], 1) && plausible(g.right[0], -1)) {
    const yv = g.right[0] * g.cx + g.right[1];
    g.left = [-g.right[0], yv + g.right[0] * g.cx];
  } else if (!plausible(g.right[0], -1) && plausible(g.left[0], 1)) {
    const yv = g.left[0] * g.cx + g.left[1];
    g.right = [-g.left[0], yv + g.left[0] * g.cx];
  }
  const { bottom, x0, x1, left, right } = g;
  const w = x1 - x0;
  const isGreen = g === green;
  const edge = (x) => {
    const c = Math.min(x1, Math.max(x0, x));
    return Math.min(left[0] * c + left[1], right[0] * c + right[1]);
  };
  // The band's height: walking up from the edge, where the light face starts
  // (half way from the band's colour to the face's), over the middle columns
  // whose bottom is on the fitted edge.
  const bands = [];
  for (let x = x0 + (w >> 2); x <= x1 - (w >> 2); x += 2) {
    const yb = Math.round(edge(x));
    if (bottom[x] < 0 || Math.abs(bottom[x] - yb) > 3) continue;
    const L = (y) => lum(px[(y * S + x) * 3], px[(y * S + x) * 3 + 1], px[(y * S + x) * 3 + 2]);
    const side = median([4, 6, 8, 10, 12].map((d) => L(yb - d)));
    const face = median([70, 80, 90].map((d) => L(Math.max(0, yb - d))));
    if (face - side < 20) continue;
    let y = yb - 4;
    while (y > yb - 120 && L(y) < side + (face - side) * 0.5) y--;
    bands.push(yb - y);
  }
  const band = bands.length >= 6 ? median(bands) : isGreen ? Math.round(0.062 * w) : 0;
  if (process.env.CUT_DEBUG) console.error(key, JSON.stringify({ isGreen, x0, x1, left, right, band, n: bands.length }));
  // The cut: the V raised by the band, level past the tile's ends.
  const cut = new Int32Array(S);
  // Troops and heroes lose the face anyway: their cut sits 8px higher, above the front rim's highlight.
  const lift = mode === "building" ? 0 : 8;
  for (let x = 0; x < S; x++) cut[x] = Math.round(edge(x)) - band - lift;
  for (let x = 0; x < S; x++) for (let y = Math.max(0, cut[x]); y < S; y++) alpha[y * S + x] = 0;

  // Past the tile's ends only shadows on the cream are grey: light, low-colour
  // pixels there go (a banner or a wing tip is coloured and stays).
  for (let p = 0; p < S * S; p++) {
    const x = p % S;
    if (!alpha[p] || (x >= x0 - 2 && x <= x1 + 2)) continue;
    const r = px[p * 3], g = px[p * 3 + 1], b = px[p * 3 + 2];
    if (Math.max(r, g, b) - Math.min(r, g, b) < 30 && lum(r, g, b) > 120) alpha[p] = 0;
  }

  // 3. Troops and heroes: the face goes too. It is filled from just above its
  // front edges, against the face's own colour there, staying in the tile's
  // diamond (above its back edges: the left and right corners at the tile's ends).
  if (mode !== "building") {
    const seeds = [];
    for (let x = x0 + 6; x <= x1 - 6; x += 3) {
      const p = (cut[x] - 4) * S + x;
      if (alpha[p] && isTile(px, p * 3)) seeds.push(p);
    }
    const face = [0, 1, 2].map((c) => median(seeds.map((p) => px[p * 3 + c])));
    // The face is a parallelogram: its back edges run parallel to the front
    // ones, from the left and right corners (give or take 26px: the lens).
    const ly = left[0] * x0 + left[1] - band, ry = right[0] * x1 + right[1] - band;
    const back = (x) => Math.max(ly + right[0] * (x - x0), ry + left[0] * (x - x1));
    const inDiamond = (p) => {
      const x = p % S, y = (p / S) | 0;
      // The lens bends the back edges up to ~50px above the parallel guess; the fill is held by colour, this only keeps it off the figure's upper half.
      return y >= back(x) - 60;
    };
    // The lower part of the face, for the passes that no fill holds back.
    const inLower = (p) => ((p / S) | 0) >= back(p % S) - 6;
    // The figure's shadow on the face is a dull dark teal: hue 95-196, blue near red or over it
    // (a blue-grey tunic is 200+, a green hood has blue well under red), green well over red,
    // not saturated (a green cape is), darker than the face.
    const faceLum = lum(face[0], face[1], face[2]);
    const shade = (p) => {
      const r = px[p * 3], g = px[p * 3 + 1], b = px[p * 3 + 2];
      const h = hue(r, g, b);
      const sat = (Math.max(r, g, b) - Math.min(r, g, b)) / Math.max(1, Math.max(r, g, b));
      return h >= 95 && h <= 196 && g - r >= 12 && b - r >= -5 && sat < 0.62 && lum(r, g, b) < faceLum;
    };
    // Above the lower part (where the lens may have put the back edges) only
    // pixels very close to the face's colour count, so a green tunic stays.
    const faceOrShade = (p) =>
      inLower(p) ? (isTile(px, p * 3) && dist(px, p * 3, face) <= 0.13) || shade(p) : inDiamond(p) && ((isTile(px, p * 3) && dist(px, p * 3, face) <= 0.06) || shade(p));
    flood(px, alpha, seeds, face, Infinity, faceOrShade);
    // What is left of the face: green pixels inside the diamond that are
    // face-coloured (behind the figure's legs, the back rim's highlight).
    for (let p = 0; p < S * S; p++) {
      if (alpha[p] && inLower(p) && isTile(px, p * 3) && dist(px, p * 3, face) <= 0.13) alpha[p] = 0;
    }
    // Whatever rim is left is a green line a few pixels wide: an opening (7px)
    // finds thin pieces, and the green ones (green over red) go. A spear, a
    // bowstring or a sword is thin too, but brown or grey, so it stays.
    const box = (src, r, take) => {
      const tmp = new Uint8Array(S * S), out = new Uint8Array(S * S);
      for (let y = 0; y < S; y++)
        for (let x = 0; x < S; x++) {
          let v = take === "min" ? 1 : 0;
          for (let d = -r; d <= r; d++) {
            const q = Math.min(S - 1, Math.max(0, x + d));
            v = take === "min" ? Math.min(v, src[y * S + q]) : Math.max(v, src[y * S + q]);
          }
          tmp[y * S + x] = v;
        }
      for (let y = 0; y < S; y++)
        for (let x = 0; x < S; x++) {
          let v = take === "min" ? 1 : 0;
          for (let d = -r; d <= r; d++) {
            const q = Math.min(S - 1, Math.max(0, y + d));
            v = take === "min" ? Math.min(v, tmp[q * S + x]) : Math.max(v, tmp[q * S + x]);
          }
          out[y * S + x] = v;
        }
      return out;
    };
    const solid = alpha.map((a) => (a ? 1 : 0));
    const opened = box(box(solid, 3, "min"), 3, "max");
    for (let p = 0; p < S * S; p++) {
      if (alpha[p] && !opened[p] && inDiamond(p) && px[p * 3 + 1] > px[p * 3] + 8) alpha[p] = 0;
    }
  }

  // 3b. Per-picture touch-ups (see NO_GREEN, PADS, SMOOTH_GRASS above).
  if (NO_GREEN.has(key)) {
    for (let p = 0; p < S * S; p++) if (alpha[p] && px[p * 3 + 1] > px[p * 3] + 4) alpha[p] = 0;
  }
  if (PADS[key]) {
    const { quad, feet } = PADS[key];
    const inside = (x, y) => {
      let c = false;
      for (let i = 0, j = quad.length - 1; i < quad.length; j = i++) {
        const [xi, yi] = quad[i], [xj, yj] = quad[j];
        if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) c = !c;
      }
      return c;
    };
    for (let p = 0; p < S * S; p++) {
      if (!alpha[p]) continue;
      const x = p % S, y = (p / S) | 0;
      if (!inside(x, y)) continue;
      const r = px[p * 3], g = px[p * 3 + 1], b = px[p * 3 + 2];
      const mx = Math.max(r, g, b), mn = Math.min(r, g, b), h = hue(r, g, b), sat = mx ? (mx - mn) / mx : 0;
      const gold = h >= 22 && h <= 58 && sat > 0.35 && mx > 110;
      const toe = feet.some(([x0, y0, x1, y1]) => x >= x0 && x <= x1 && y >= y0 && y <= y1) && (h <= 22 || h >= 340 || gold);
      if (!gold && !toe) alpha[p] = 0;
    }
  }
  if (SMOOTH_GRASS.has(key)) {
    const grass = (p) => alpha[p] && px[p * 3 + 1] > px[p * 3] + 8 && px[p * 3 + 1] > 80;
    const R = 7, out = Buffer.from(px);
    for (let y = 0; y < S; y++)
      for (let x = 0; x < S; x++) {
        const p = y * S + x;
        if (!grass(p)) continue;
        let n = 0, sr = 0, sg = 0, sb = 0;
        for (let dy = -R; dy <= R; dy++)
          for (let dx = -R; dx <= R; dx++) {
            const xx = x + dx, yy = y + dy;
            if (xx < 0 || yy < 0 || xx >= S || yy >= S) continue;
            const q = yy * S + xx;
            if (!grass(q)) continue;
            n++; sr += px[q * 3]; sg += px[q * 3 + 1]; sb += px[q * 3 + 2];
          }
        out[p * 3] = sr / n; out[p * 3 + 1] = sg / n; out[p * 3 + 2] = sb / n;
      }
    out.copy(px);
  }

  // 4. Islands: specks the fills left (a bevel highlight, a stray shadow) go;
  // anything with at least 1/40 of the biggest piece's pixels stays.
  const label = new Int32Array(S * S).fill(-1);
  const sizes = [];
  for (let p = 0; p < S * S; p++) {
    if (!alpha[p] || label[p] >= 0) continue;
    const id = sizes.length, stack = [p];
    label[p] = id;
    let n = 0;
    while (stack.length) {
      const q = stack.pop();
      n++;
      const x = q % S, y = (q / S) | 0;
      for (const m of [x > 0 ? q - 1 : -1, x < S - 1 ? q + 1 : -1, y > 0 ? q - S : -1, y < S - 1 ? q + S : -1]) {
        if (m >= 0 && alpha[m] && label[m] < 0) { label[m] = id; stack.push(m); }
      }
    }
    sizes.push(n);
  }
  // A smaller piece that is mostly shadow teal (troops: the end of a shadow) goes too.
  const biggest = Math.max(...sizes);
  const teal = new Int32Array(sizes.length);
  for (let p = 0; p < S * S; p++) {
    if (!alpha[p]) continue;
    const h = hue(px[p * 3], px[p * 3 + 1], px[p * 3 + 2]);
    if (h >= 95 && h <= 220) teal[label[p]]++;
  }
  const drop = sizes.map((n, id) => n * 40 < biggest || (mode !== "building" && n * 5 < biggest && teal[id] * 2 > n));
  for (let p = 0; p < S * S; p++) if (alpha[p] && drop[label[p]]) alpha[p] = 0;

  // 4b. Zoom (see ZOOM): only the box round the small things stays, its rim faded.
  let zoomed = null;
  if (ZOOM[key] && !noZoom) {
    const { margin, fade, least } = ZOOM[key];
    // The things: not tile green, after an opening (radius 5) that drops the
    // pad's thin light rim and grass tufts, in pieces of at least 600 pixels.
    const R = 5;
    const pass = (src, take, horiz) => {
      const out = new Uint8Array(S * S);
      for (let y = 0; y < S; y++)
        for (let x = 0; x < S; x++) {
          let v = take === "min" ? 1 : 0;
          for (let d = -R; d <= R; d++) {
            const xx = horiz ? Math.min(S - 1, Math.max(0, x + d)) : x;
            const yy = horiz ? y : Math.min(S - 1, Math.max(0, y + d));
            const s = src[yy * S + xx];
            v = take === "min" ? Math.min(v, s) : Math.max(v, s);
          }
          out[y * S + x] = v;
        }
      return out;
    };
    let thing = new Uint8Array(S * S);
    for (let p = 0; p < S * S; p++) thing[p] = alpha[p] && !isTile(px, p * 3) ? 1 : 0;
    thing = pass(pass(pass(pass(thing, "min", true), "min", false), "max", true), "max", false);
    let bx0 = S, by0 = S, bx1 = -1, by1 = -1;
    const seen = new Uint8Array(S * S);
    for (let p = 0; p < S * S; p++) {
      if (!thing[p] || seen[p]) continue;
      const piece = [p], stack = [p];
      seen[p] = 1;
      while (stack.length) {
        const q = stack.pop();
        const x = q % S, y = (q / S) | 0;
        for (const m of [x > 0 ? q - 1 : -1, x < S - 1 ? q + 1 : -1, y > 0 ? q - S : -1, y < S - 1 ? q + S : -1]) {
          if (m >= 0 && thing[m] && !seen[m]) { seen[m] = 1; stack.push(m); piece.push(m); }
        }
      }
      if (piece.length < 600) continue;
      for (const q of piece) {
        const x = q % S, y = (q / S) | 0;
        bx0 = Math.min(bx0, x); bx1 = Math.max(bx1, x); by0 = Math.min(by0, y); by1 = Math.max(by1, y);
      }
    }
    if (bx1 < 0) throw new Error(`${key}: nothing to zoom on`);
    if (process.env.CUT_DEBUG) console.error(key, "zoom box", bx0, by0, bx1, by1);
    // A smaller pad: a diamond the tile's shape (its edges' slope), round the
    // things' feet, at least `least` of the tile's width; the ground fades out
    // over its last `fade`. The things themselves (their box, grown by
    // `margin`) always stay, a pole or a scarecrow's hat above the diamond too.
    const slope = (Math.abs(left[0]) + Math.abs(right[0])) / 2;
    const cw = (bx1 - bx0) / 2;
    const hw = Math.max(least * w / 2, cw * (1 + 2 * margin));
    const hh = hw * slope;
    const cx = (bx0 + bx1) / 2, cy = by1 - hh * 0.55;
    zoomed = { cx, cy, hw, hh };
    const mx = (bx1 - bx0) * margin, my = (by1 - by0) * margin;
    for (let p = 0; p < S * S; p++) {
      if (!alpha[p]) continue;
      const x = p % S, y = (p / S) | 0;
      if (!isTile(px, p * 3) && x >= bx0 - mx && x <= bx1 + mx && y >= by0 - my && y <= by1 + my) continue;
      const d = 1 - (Math.abs(x - cx) / hw + Math.abs(y - cy) / hh);
      if (d <= 0) alpha[p] = 0;
      else if (d < fade) alpha[p] = Math.round((alpha[p] * d) / fade);
    }
  }

  const rgba = Buffer.alloc(S * S * 4);
  for (let p = 0; p < S * S; p++) {
    rgba[p * 4] = px[p * 3];
    rgba[p * 4 + 1] = px[p * 3 + 1];
    rgba[p * 4 + 2] = px[p * 3 + 2];
    rgba[p * 4 + 3] = alpha[p];
  }
  if (process.env.CUT_SAVE) execFileSync("magick", ["-size", `${S}x${S}`, "-depth", "8", "rgba:-", join(process.env.CUT_SAVE, key.replace("/", "-") + ".png")], { input: rgba });
  // The kept top face's front, left and right corners (1024 frame), for the
  // village's painted buildings (`paint` below): the front where the two
  // fitted front edges meet, raised by the band; the left and right ends at
  // the tile's outermost columns. A zoomed picture's pad is its small diamond.
  if (zoomed) {
    const { cx, cy, hw, hh } = zoomed;
    rgba.corners = { f: [cx, cy + hh], l: [cx - hw, cy], r: [cx + hw, cy] };
  } else {
    const xf = (right[1] - left[1]) / (left[0] - right[0]);
    rgba.corners = {
      f: [xf, left[0] * xf + left[1] - band],
      l: [x0, left[0] * x0 + left[1] - band],
      r: [x1, right[0] * x1 + right[1] - band],
    };
  }
  return rgba;
}

// 5. Feather, trim, fit and encode. Buildings sit at the bottom of a square;
// troops stand at the bottom of the 4:5 card slot with a little room round them.
function finish(rgba, out, w, h, pad) {
  mkdirSync(dirname(out), { recursive: true });
  execFileSync("magick", [
    "-size", `${S}x${S}`, "-depth", "8", "rgba:-",
    "-channel", "A", "-morphology", "Erode", "Disk:1", "-blur", "0x1", "+channel",
    "-trim", "+repage",
    "-filter", "Lanczos", "-resize", `${w - 2 * pad}x${h - pad}>`,
    "-background", "none", "-gravity", "south", "-extent", `${w - 2 * pad}x${h - pad}`,
    "-gravity", "center", "-extent", `${w}x${h}`,
    "-strip", "-define", "webp:method=6", "-define", "webp:alpha-quality=95", "-quality", "86",
    out,
  ], { input: rgba });
}

// 6. The village's painted buildings (ART-IN-GAME-PLAN.md phase B, `--paint`):
// each (kind, level) as art/textures/paint_<pic>_<level>.png, the whole
// picture on its pad (the tile's side and shadow cut away), 80 px for each
// tile of the footprint's width (its left-to-right corners), sides a
// multiple of 4 with at least a 4 px clear border; the colour runs on under
// the clear pixels so filtering never pulls in a dark fringe. Its pad's
// corners (texture px) go to art/textures/paint.json and to
// logic/src/paint_cards.rs, which the game's hinged cards are built from.
export const PAINTED = {
  keep: 4, mint: 3, farm: 3, treasury: 3, granary: 3, lodge: 2, barracks: 3,
  muster: 4, scholarshall: 3, chapel: 3, trebuchet: 3, magetower: 3,
};
// 80, not the plan's 64: measured at 64 the biggest painting was 59 KB gzip (budget 120)
// and the closest desktop zoom looked soft, so the headroom buys sharpness.
const PX_PER_TILE = 80;
// The village's square of a sparse pad: the things' span plus 6% of the pad
// each side, at least 60% of it.
const VILLAGE_ZOOM = { margin: 0.06, least: 0.6, fade: 0.04 };
const BORDER = 4;

function rawRgba(args, input) {
  return execFileSync("magick", args, { input, maxBuffer: 64 << 20 });
}

function paint(pic, level, dir, size) {
  const key = `${dir}/L${level}`;
  const file = join(src, `${key}.png`);
  if (!existsSync(file)) throw new Error(`missing source ${file}`);
  const cut = cutout(file, key, "building", { noZoom: !!ZOOM[key] });
  let { f, l, r } = cut.corners;
  // Level-1 Farm, Granary and Mint: a few small things on a big empty pad
  // (ZOOM). The menu crops round them; in the village the footprint takes a
  // smaller square of the pad instead (inside the pad, round the things'
  // feet), so they fill it, and the pad outside that square fades away.
  if (ZOOM[key]) [f, l, r] = shrinkPad(cut, f, l, r, VILLAGE_ZOOM, key);
  // The same feather as the menu pictures.
  const soft = rawRgba(["-size", `${S}x${S}`, "-depth", "8", "rgba:-", "-channel", "A", "-morphology", "Erode", "Disk:1", "-blur", "0x1", "+channel", "-depth", "8", "rgba:-"], cut);
  let bx0 = S, by0 = S, bx1 = -1, by1 = -1;
  for (let p = 0; p < S * S; p++) {
    if (soft[p * 4 + 3] < 4) continue;
    const x = p % S, y = (p / S) | 0;
    bx0 = Math.min(bx0, x); bx1 = Math.max(bx1, x); by0 = Math.min(by0, y); by1 = Math.max(by1, y);
  }
  for (const [x, y] of [f, l, r]) {
    bx0 = Math.min(bx0, Math.floor(x)); bx1 = Math.max(bx1, Math.ceil(x));
    by0 = Math.min(by0, Math.floor(y)); by1 = Math.max(by1, Math.ceil(y));
  }
  bx0 = Math.max(0, bx0); by0 = Math.max(0, by0); bx1 = Math.min(S - 1, bx1); by1 = Math.min(S - 1, by1);
  const bw = bx1 - bx0 + 1, bh = by1 - by0 + 1;
  const k = (PX_PER_TILE * size) / (r[0] - l[0]);
  const iw = Math.round(bw * k), ih = Math.round(bh * k);
  const up4 = (n) => Math.ceil(n / 4) * 4;
  const W = up4(iw + 2 * BORDER), H = up4(ih + 2 * BORDER);
  const ox = Math.floor((W - iw) / 2), oy = Math.floor((H - ih) / 2);
  const sx = iw / bw, sy = ih / bh;
  const at = ([x, y]) => [+(ox + (x - bx0) * sx).toFixed(2), +(oy + (y - by0) * sy).toFixed(2)];
  const small = rawRgba(["-size", `${S}x${S}`, "-depth", "8", "rgba:-", "-crop", `${bw}x${bh}+${bx0}+${by0}`, "+repage",
    "-filter", "Lanczos", "-resize", `${iw}x${ih}!`, "-background", "none", "-gravity", "northwest", "-extent", `${W}x${H}-${ox}-${oy}`, "-depth", "8", "rgba:-"], soft);
  if (small.length !== W * H * 4) throw new Error(`${key}: resize gave ${small.length} bytes`);
  // Colour under the clear pixels: grow the visible colour outward, pass by
  // pass, then the average for anything still unreached.
  const solid = new Uint8Array(W * H);
  for (let p = 0; p < W * H; p++) solid[p] = small[p * 4 + 3] > 0 ? 1 : 0;
  for (let pass = 0; pass < 24; pass++) {
    const grow = [];
    for (let p = 0; p < W * H; p++) {
      if (solid[p]) continue;
      const x = p % W, y = (p / W) | 0;
      let n = 0, c = [0, 0, 0];
      for (const q of [x > 0 ? p - 1 : -1, x < W - 1 ? p + 1 : -1, y > 0 ? p - W : -1, y < H - 1 ? p + W : -1]) {
        if (q < 0 || !solid[q]) continue;
        n++; c[0] += small[q * 4]; c[1] += small[q * 4 + 1]; c[2] += small[q * 4 + 2];
      }
      if (n) grow.push([p, c.map((v) => Math.round(v / n))]);
    }
    if (!grow.length) break;
    for (const [p, c] of grow) { small[p * 4] = c[0]; small[p * 4 + 1] = c[1]; small[p * 4 + 2] = c[2]; solid[p] = 1; }
  }
  let n = 0; const avg = [0, 0, 0];
  for (let p = 0; p < W * H; p++) if (small[p * 4 + 3] > 128) { n++; for (let c = 0; c < 3; c++) avg[c] += small[p * 4 + c]; }
  for (let p = 0; p < W * H; p++) if (!solid[p]) for (let c = 0; c < 3; c++) small[p * 4 + c] = Math.round(avg[c] / Math.max(1, n));
  // A clear border, whatever the feather left there.
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++)
      if (x < BORDER || y < BORDER || x >= W - BORDER || y >= H - BORDER) small[(y * W + x) * 4 + 3] = 0;
  let top = H;
  for (let p = 0; p < W * H && top === H; p++) if (small[p * 4 + 3] >= 32) top = (p / W) | 0;
  const out = join(village, `art/textures/paint_${pic}_${level}.png`);
  mkdirSync(dirname(out), { recursive: true });
  execFileSync("magick", ["-size", `${W}x${H}`, "-depth", "8", "rgba:-", "-strip", "-define", "png:compression-level=9", "-define", "png:color-type=6", out], { input: small });
  if (process.env.PAINT_DEBUG) {
    const [F, L, R] = [f, l, r].map(at);
    const B = [L[0] + R[0] - F[0], L[1] + R[1] - F[1]];
    mkdirSync(process.env.PAINT_DEBUG, { recursive: true });
    execFileSync("magick", [out, "-background", "#f3e6cb", "-flatten", "-fill", "none", "-stroke", "#ff00ff", "-strokewidth", "1",
      "-draw", `polygon ${F.join(",")} ${L.join(",")} ${B.join(",")} ${R.join(",")}`, "-draw", `line ${L.join(",")} ${R.join(",")}`,
      "-stroke", "#0000ff", "-draw", `line 0,${top} ${W},${top}`, join(process.env.PAINT_DEBUG, `paint_${pic}_${level}.png`)]);
  }
  return { pic, level, size, w: W, h: H, f: at(f), l: at(l), r: at(r), top };
}

// A square of the pad (ground coordinates a toward the left corner, b toward
// the right, 0 to 1 on the pad) round the things' feet: at least `least` of
// the pad, the things' span plus `margin` each side, kept inside the pad. The
// pad's pixels outside it fade out over `fade`. Returns its front, left and
// right corners (1024 frame).
function shrinkPad(rgba, f, l, r, { margin, least, fade }, key) {
  const ex = [l[0] - f[0], l[1] - f[1]], ey = [r[0] - f[0], r[1] - f[1]];
  const det = ex[0] * ey[1] - ex[1] * ey[0];
  const ground = (x, y) => {
    const dx = x - f[0], dy = y - f[1];
    return [(dx * ey[1] - dy * ey[0]) / det, (ex[0] * dy - ex[1] * dx) / det];
  };
  const tile = (p) => rgba[p * 4 + 1] > rgba[p * 4] + 8 && rgba[p * 4 + 1] > rgba[p * 4 + 2] - 12 && rgba[p * 4 + 1] > 80;
  // The things: opaque, not tile green, opened (radius 4) to drop the pad's
  // rim and grass tufts, in pieces of at least 600 pixels.
  let thing = new Uint8Array(S * S);
  for (let p = 0; p < S * S; p++) thing[p] = rgba[p * 4 + 3] && !tile(p) ? 1 : 0;
  const R = 4;
  const pass = (src, take, horiz) => {
    const out = new Uint8Array(S * S);
    for (let y = 0; y < S; y++)
      for (let x = 0; x < S; x++) {
        let v = take === "min" ? 1 : 0;
        for (let d = -R; d <= R; d++) {
          const xx = horiz ? Math.min(S - 1, Math.max(0, x + d)) : x;
          const yy = horiz ? y : Math.min(S - 1, Math.max(0, y + d));
          v = take === "min" ? Math.min(v, src[yy * S + xx]) : Math.max(v, src[yy * S + xx]);
        }
        out[y * S + x] = v;
      }
    return out;
  };
  thing = pass(pass(pass(pass(thing, "min", true), "min", false), "max", true), "max", false);
  const seen = new Uint8Array(S * S);
  const feet = new Int32Array(S).fill(-1);
  for (let p = 0; p < S * S; p++) {
    if (!thing[p] || seen[p]) continue;
    const piece = [p], stack = [p];
    seen[p] = 1;
    while (stack.length) {
      const q = stack.pop();
      const x = q % S, y = (q / S) | 0;
      for (const m of [x > 0 ? q - 1 : -1, x < S - 1 ? q + 1 : -1, y > 0 ? q - S : -1, y < S - 1 ? q + S : -1]) {
        if (m >= 0 && thing[m] && !seen[m]) { seen[m] = 1; stack.push(m); piece.push(m); }
      }
    }
    if (piece.length < 600) continue;
    // Its feet: its lowest pixel in each column, in its bottom third (a
    // scarecrow's arms are not where it stands).
    let lo = S, hi = 0;
    for (const q of piece) { lo = Math.min(lo, (q / S) | 0); hi = Math.max(hi, (q / S) | 0); }
    const floor = hi - (hi - lo) / 3;
    for (const q of piece) if (((q / S) | 0) >= floor) feet[q % S] = Math.max(feet[q % S], (q / S) | 0);
  }
  let a0 = 1, a1 = 0, b0 = 1, b1 = 0;
  for (let x = 0; x < S; x++) {
    if (feet[x] < 0) continue;
    const [a, b] = ground(x, feet[x]);
    a0 = Math.min(a0, a); a1 = Math.max(a1, a); b0 = Math.min(b0, b); b1 = Math.max(b1, b);
  }
  if (a1 < a0) throw new Error(`${key}: nothing to fit the pad round`);
  const t = Math.min(1, Math.max(least, Math.max(a1 - a0, b1 - b0) + 2 * margin));
  const clamp = (v) => Math.min(1 - t, Math.max(0, v));
  const oa = clamp((a0 + a1) / 2 - t / 2), ob = clamp((b0 + b1) / 2 - t / 2);
  if (process.env.CUT_DEBUG) console.error(key, "pad square", { a0, a1, b0, b1, t, oa, ob });
  for (let p = 0; p < S * S; p++) {
    if (!rgba[p * 4 + 3] || !tile(p) || thing[p]) continue;
    const [a, b] = ground(p % S, (p / S) | 0);
    const out = Math.max(oa - a, a - (oa + t), ob - b, b - (ob + t)) / t;
    if (out >= 0) rgba[p * 4 + 3] = 0;
    else if (out > -fade) rgba[p * 4 + 3] = Math.round((rgba[p * 4 + 3] * -out) / fade);
  }
  const at = (a, b) => [f[0] + a * ex[0] + b * ey[0], f[1] + a * ex[1] + b * ey[1]];
  return [at(oa, ob), at(oa + t, ob), at(oa, ob + t)];
}

if (args.includes("--paint")) {
  const cards = [];
  for (const [pic, size] of Object.entries(PAINTED)) {
    const [dir, levels] = BUILDINGS[pic];
    for (let level = 1; level <= levels; level++) {
      if (only && !only.includes(pic)) continue;
      const c = paint(pic, level, dir, size);
      cards.push(c);
      process.stdout.write(`art/textures/paint_${pic}_${level}.png ${c.w}x${c.h}\n`);
    }
  }
  if (!only) {
    const { writeFileSync } = await import("node:fs");
    writeFileSync(join(village, "art/textures/paint.json"), JSON.stringify(cards, null, 1) + "\n");
    const row = (c) => `    Card { pic: "${c.pic}", level: ${c.level}, size: ${c.size}, w: ${c.w}, h: ${c.h}, f: [${c.f.map(fl).join(", ")}], l: [${c.l.map(fl).join(", ")}], r: [${c.r.map(fl).join(", ")}], top: ${c.top} },`;
    const fl = (v) => (Number.isInteger(v) ? `${v}.0` : `${v}`);
    writeFileSync(join(village, "logic/src/paint_cards.rs"), [
      "// GENERATED by tools/art-cutout.mjs --paint (from art/textures/paint.json): do not edit.",
      "//! Each painted building's texture: its size in pixels, its pad's front,",
      "//! left and right corners and its top row (texture pixels, from the top left).",
      "use crate::paint::Card;",
      "",
      "pub const CARDS: &[Card] = &[",
      ...cards.map(row),
      "];",
      "",
    ].join("\n"));
    // Their silhouettes, for taps (logic/src/paint_masks.rs).
    execFileSync("node", [join(village, "tools/paint-masks.mjs")], { stdio: "inherit" });
  }
  process.exit(0);
}

const jobs = [];
for (const [pic, [dir, levels]] of Object.entries(BUILDINGS))
  for (let l = 1; l <= levels; l++) jobs.push({ key: `${dir}/L${l}`, mode: "building", out: `assets/icons/b-${pic}-${l}.webp`, w: 256, h: 256, pad: 2 });
for (const [troop, dir] of Object.entries(TROOPS))
  for (let l = 1; l <= TROOP_LEVELS; l++) jobs.push({ key: `${dir}/L${l}`, mode: "troop", out: `assets/portraits/${troop}-${l}.webp`, w: 240, h: 300, pad: 10 });
for (let l = 1; l <= HERO_LOOKS; l++) jobs.push({ key: `dragon-knight/look${l}`, mode: "hero", out: `assets/portraits/dragonknight-${l}.webp`, w: 300, h: 300, pad: 8 });

const done = [];
for (const j of jobs) {
  if (only && !only.some((o) => j.key.startsWith(o + "/") || j.out.includes(o))) continue;
  const file = join(src, `${j.key}.png`);
  if (!existsSync(file)) throw new Error(`missing source ${file}`);
  finish(cutout(file, j.key, j.mode), join(village, j.out), j.w, j.h, j.pad);
  done.push(j.out);
  process.stdout.write(`${j.out}\n`);
}

// A contact sheet to look at every cut-out on cream and on dark (halos show on both).
if (sheet && done.length) {
  for (const [bg, suffix] of [["#f3e6cb", ""], ["#2b2b33", "-dark"]]) {
    const cmd = [];
    for (let r = 0; r < done.length; r += 8) {
      cmd.push("(");
      for (const o of done.slice(r, r + 8)) cmd.push("(", join(village, o), "-resize", "160x160", "-background", bg, "-gravity", "center", "-extent", "172x172", ")");
      cmd.push("+append", ")");
    }
    execFileSync("magick", [...cmd, "-background", bg, "-gravity", "west", "-append", resolve(sheet).replace(/\.png$/, `${suffix}.png`)]);
  }
}
