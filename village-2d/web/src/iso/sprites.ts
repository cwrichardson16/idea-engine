import { Texture } from "pixi.js";
import { TILE_H, TILE_W } from "./math";

const ROOF: Record<string, string> = {
  townhall: "#8d3d32",
  goldmine: "#e2b549",
  collector: "#6a8f4e",
  goldstorage: "#d4a24a",
  elixirstorage: "#7a5ea8",
  cannon: "#6e7378",
  archertower: "#5c6b7a",
  mortar: "#6a5a48",
  airdefense: "#4f6f8a",
  magetower: "#6a4a86",
  barracks: "#8a5a3a",
  armycamp: "#7a6848",
  lab: "#3f6d66",
  builderhut: "#8a6238",
  wall: "#c8bfae",
  bomb: "#6b4a32",
  springtrap: "#7a6844",
  giantbomb: "#5a3828",
  airbomb: "#5a4038",
  chapel: "#8a7048",
  roost: "#6a4030",
};

const WALL: Record<string, [string, string]> = {
  townhall: ["#d9d0c2", "#b3a898"],
  goldmine: ["#efe4c4", "#cbb98a"],
  collector: ["#d5e2c4", "#a8c090"],
  goldstorage: ["#efe0c0", "#c8b088"],
  elixirstorage: ["#e4d8f0", "#b8a4d0"],
  cannon: ["#c5c8cc", "#8e949a"],
  archertower: ["#c9d0d6", "#8a98a4"],
  mortar: ["#d2c8b8", "#a89880"],
  wall: ["#e6e0d4", "#b8b0a2"],
};

const TROOP: Record<string, string> = {
  fighter: "#c45a48",
  archer: "#3f8f5a",
  brute: "#8a5a32",
  looter: "#6a7a32",
  sapper: "#a08048",
  balloon: "#c43838",
  wizard: "#6a48a0",
};

const tex = new Map<string, Texture>();

function canvas(w: number, h: number): { c: HTMLCanvasElement; g: CanvasRenderingContext2D } {
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  const g = c.getContext("2d");
  if (!g) throw new Error("2d canvas");
  return { c, g };
}

function diamond(
  g: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  hw: number,
  hh: number,
) {
  g.beginPath();
  g.moveTo(cx, cy - hh);
  g.lineTo(cx + hw, cy);
  g.lineTo(cx, cy + hh);
  g.lineTo(cx - hw, cy);
  g.closePath();
}

/** Building sprite. Anchor is the bottom centre, which is the footprint's front corner. */
export function buildingTexture(kind: string, size: number, dead: boolean): Texture {
  const key = `${kind}:${size}:${dead ? 1 : 0}`;
  const hit = tex.get(key);
  if (hit) return hit;
  const scale = 2;
  const tw = size * TILE_W * scale;
  const dh = size * TILE_H * scale;
  const rise = (dead ? 6 : kind === "wall" ? 10 : 16 + size * 7) * scale;
  const pad = 2 * scale;
  const { c, g } = canvas(tw + pad * 2, dh + rise + pad);
  const cx = c.width / 2;
  const tip = c.height - pad;
  const topY = tip - dh;
  const [left, right] = WALL[kind] ?? ["#ddd4c4", "#b7ab9a"];
  const roof = dead ? "#6a6258" : (ROOF[kind] ?? "#7a6a58");

  // Left wall (screen-left face).
  g.beginPath();
  g.moveTo(cx - tw / 2, topY + dh / 2);
  g.lineTo(cx, tip);
  g.lineTo(cx, tip - rise);
  g.lineTo(cx - tw / 2, topY + dh / 2 - rise);
  g.closePath();
  g.fillStyle = dead ? "#5c564e" : left;
  g.fill();

  // Right wall.
  g.beginPath();
  g.moveTo(cx + tw / 2, topY + dh / 2);
  g.lineTo(cx, tip);
  g.lineTo(cx, tip - rise);
  g.lineTo(cx + tw / 2, topY + dh / 2 - rise);
  g.closePath();
  g.fillStyle = dead ? "#4a453e" : right;
  g.fill();

  // Roof diamond, sitting on top of the walls.
  diamond(g, cx, topY + dh / 2 - rise, tw / 2, dh / 2);
  g.fillStyle = roof;
  g.fill();
  g.strokeStyle = "rgba(40,30,20,0.35)";
  g.lineWidth = scale;
  g.stroke();

  if (!dead && kind !== "wall" && size >= 2) {
    g.fillStyle = "rgba(255,244,220,0.35)";
    g.fillRect(cx - 3 * scale, tip - rise * 0.72, 4 * scale, 6 * scale);
  }
  if (dead) {
    g.strokeStyle = "rgba(40,30,20,0.45)";
    g.beginPath();
    g.moveTo(cx - tw * 0.15, tip - rise * 0.4);
    g.lineTo(cx + tw * 0.05, tip - rise * 0.15);
    g.stroke();
  }

  const texture = Texture.from(c);
  tex.set(key, texture);
  return texture;
}

/** Eight facings, clockwise from screen-down, for walk and attack. */
export function troopTexture(troop: string, dir: number, act: "walk" | "attack" | "dead"): Texture {
  const d = ((dir % 8) + 8) % 8;
  const key = `t:${troop}:${d}:${act}`;
  const hit = tex.get(key);
  if (hit) return hit;
  const s = 2;
  const { c, g } = canvas(28 * s, 36 * s);
  const cx = c.width / 2;
  const feet = c.height - 3 * s;
  const color = TROOP[troop] ?? "#888";
  const ang = (d * Math.PI) / 4;
  const dx = -Math.sin(ang);
  const dy = Math.cos(ang);
  if (act === "dead") {
    g.fillStyle = color;
    g.globalAlpha = 0.75;
    g.beginPath();
    g.ellipse(cx, feet - 4 * s, 10 * s, 4 * s, 0, 0, Math.PI * 2);
    g.fill();
    g.globalAlpha = 1;
  } else {
    const reach = act === "attack" ? 12 * s : 7 * s;
    g.strokeStyle = "#3a2a1c";
    g.lineWidth = 2 * s;
    g.beginPath();
    g.moveTo(cx, feet - 10 * s);
    g.lineTo(cx + dx * reach, feet - 10 * s + dy * reach);
    g.stroke();
    g.fillStyle = "#f0e2cc";
    g.beginPath();
    g.arc(cx + dx * 2 * s, feet - 16 * s + dy * 2 * s, 4.2 * s, 0, Math.PI * 2);
    g.fill();
    g.fillStyle = color;
    g.beginPath();
    g.ellipse(cx, feet - 8 * s, 5.5 * s, 7 * s, 0, 0, Math.PI * 2);
    g.fill();
    if (troop === "balloon") {
      g.fillStyle = "#e24b4b";
      g.beginPath();
      g.ellipse(cx, feet - 24 * s, 7 * s, 8 * s, 0, 0, Math.PI * 2);
      g.fill();
      g.strokeStyle = "#f2c94c";
      g.lineWidth = s;
      g.stroke();
    }
  }
  const texture = Texture.from(c);
  tex.set(key, texture);
  return texture;
}

export const SPRITE_SCALE = 0.5;
