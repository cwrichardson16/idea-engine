import { Assets, Rectangle, Texture } from "pixi.js";

type Frame = { x: number; y: number; w: number; h: number };
type Meta = { w: number; h: number; frames: Record<string, Frame> };

let meta: Meta | null = null;
let base: Texture | null = null;
const cache = new Map<string, Texture>();

/** Painted buildings, wall and tower icons, troop portraits. Packed by tools/pack-atlas.py. */
export async function loadArt(): Promise<void> {
  const res = await fetch("/atlas.json");
  if (!res.ok) throw new Error("atlas.json missing — run web/tools/pack-atlas.py");
  meta = (await res.json()) as Meta;
  base = await Assets.load<Texture>("/atlas.webp");
}

export function atlasMeta(): Meta | null {
  return meta;
}

export function frameTexture(name: string): Texture | null {
  if (!meta || !base) return null;
  const hit = cache.get(name);
  if (hit) return hit;
  const f = meta.frames[name];
  if (!f) return null;
  const tex = new Texture({ source: base.source, frame: new Rectangle(f.x, f.y, f.w, f.h) });
  cache.set(name, tex);
  return tex;
}

/** Highest painted tier at or below `level`. */
export function buildingFrame(pic: string, level: number): Texture | null {
  if (!meta) return null;
  const prefix = `b:${pic}:`;
  let best: string | null = null;
  let bestLv = -1;
  for (const key of Object.keys(meta.frames)) {
    if (!key.startsWith(prefix)) continue;
    const lv = Number(key.slice(prefix.length));
    if (lv <= Math.max(1, level) && lv > bestLv) {
      best = key;
      bestLv = lv;
    }
  }
  if (!best) {
    const any = Object.keys(meta.frames).find((k) => k.startsWith(prefix));
    return any ? frameTexture(any) : null;
  }
  return frameTexture(best);
}

export function troopFrame(key: string, hero: boolean): Texture | null {
  if (hero) return frameTexture("t:dragonknight") ?? frameTexture("t:fighter");
  return frameTexture(`t:${key}`) ?? frameTexture("t:fighter");
}

export function treeFrame(i: number): Texture | null {
  return frameTexture(i % 2 ? "tree:1" : "tree:0");
}
