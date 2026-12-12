/** 2:1 isometric. Tile (x, z) has its north corner at iso(x, z). */
export const TILE_W = 36;
export const TILE_H = 18;

export function iso(x: number, z: number): { x: number; y: number } {
  return {
    x: (x - z) * (TILE_W / 2),
    y: (x + z) * (TILE_H / 2),
  };
}

/** Front (camera-nearest) ground corner of a footprint whose top-left is (x, z). */
export function front(x: number, z: number, size: number): { x: number; y: number } {
  return iso(x + size, z + size);
}

export function tileAt(px: number, py: number): { x: number; y: number } {
  const x = (px / (TILE_W / 2) + py / (TILE_H / 2)) / 2;
  const z = (py / (TILE_H / 2) - px / (TILE_W / 2)) / 2;
  return { x, y: z };
}

export function hits(b: { x: number; z: number; size: number }, tx: number, tz: number): boolean {
  return tx >= b.x && tx < b.x + b.size && tz >= b.z && tz < b.z + b.size;
}

/** Painter's order: further from the camera (smaller x+z) draws first. */
export function depth(x: number, z: number, size = 1): number {
  return (x + z + size) * 10;
}
