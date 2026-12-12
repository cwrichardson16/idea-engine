import { Application, Container, Graphics, Sprite } from "pixi.js";
import { depth, front, hits, iso, TILE_H, TILE_W, tileAt } from "./math";
import { buildingTexture, SPRITE_SCALE, troopTexture } from "./sprites";
import type { Building, Shot, Snap, Unit } from "../sim";

export type Ghost = { kind: string; size: number; x: number; z: number; ok: boolean } | null;

type Handlers = {
  onTap: (x: number, z: number) => void;
  onHover: (x: number, z: number) => void;
  onDrop: (x: number, z: number) => void;
};

export class Stage {
  private app: Application | null = null;
  private world = new Container();
  private ground = new Graphics();
  private objects = new Container();
  private fx = new Graphics();
  private actors: Container[] = [];
  private ghost: Sprite | null = null;
  private snap: Snap | null = null;
  private selected = 0;
  private placing = false;
  private dragId = 0;
  private shots: { shot: Shot; born: number }[] = [];
  private fitted = false;
  private pointers = new Map<number, { x: number; y: number }>();
  private pinch: { dist: number; cx: number; cy: number } | null = null;
  private down: { x: number; y: number; tx: number; tz: number; id: number; moved: boolean } | null = null;

  constructor(private handlers: Handlers) {
    this.objects.sortableChildren = true;
    this.world.addChild(this.ground, this.objects, this.fx);
  }

  async mount(host: HTMLElement): Promise<void> {
    const app = new Application();
    await app.init({
      width: host.clientWidth,
      height: host.clientHeight,
      background: 0x24312b,
      antialias: true,
      preference: "webgl",
      resolution: 1,
      autoDensity: true,
    });
    host.appendChild(app.canvas);
    app.stage.addChild(this.world);
    this.app = app;
    const canvas = app.canvas;
    canvas.addEventListener("wheel", this.onWheel, { passive: false });
    canvas.addEventListener("pointerdown", this.onDown);
    canvas.addEventListener("pointermove", this.onMove);
    canvas.addEventListener("pointerup", this.onUp);
    canvas.addEventListener("pointercancel", this.onUp);
    app.ticker.add(this.drawFx);
    this.resize();
  }

  destroy(): void {
    const canvas = this.app?.canvas;
    canvas?.removeEventListener("wheel", this.onWheel);
    canvas?.removeEventListener("pointerdown", this.onDown);
    canvas?.removeEventListener("pointermove", this.onMove);
    canvas?.removeEventListener("pointerup", this.onUp);
    canvas?.removeEventListener("pointercancel", this.onUp);
    this.app?.destroy(true);
    this.app = null;
  }

  resize(): void {
    const host = this.app?.canvas.parentElement;
    if (!this.app || !host) return;
    this.app.renderer.resize(host.clientWidth, host.clientHeight);
    if (!this.fitted) this.fit();
  }

  setPlacing(on: boolean): void {
    this.placing = on;
    this.dragId = 0;
  }

  setSelected(id: number): void {
    this.selected = id;
    this.paintBuildings();
  }

  setGhost(g: Ghost): void {
    if (!g) {
      this.ghost?.destroy();
      this.ghost = null;
      return;
    }
    const tex = buildingTexture(g.kind, g.size, false);
    if (!this.ghost) {
      this.ghost = new Sprite(tex);
      this.ghost.anchor.set(0.5, 1);
      this.ghost.zIndex = 100000;
      this.objects.addChild(this.ghost);
    } else {
      this.ghost.texture = tex;
    }
    const at = front(g.x, g.z, g.size);
    this.ghost.position.set(at.x, at.y);
    this.ghost.width = g.size * TILE_W;
    this.ghost.height = (tex.height / tex.width) * this.ghost.width;
    this.ghost.alpha = 0.72;
    this.ghost.tint = g.ok ? 0xffffff : 0xff6b6b;
  }

  setSnapshot(snap: Snap): void {
    const first = !this.snap;
    const resetGround = !this.snap || this.snap.grid !== snap.grid || this.snap.mode !== snap.mode;
    this.snap = snap;
    if (snap.mode === "battle") {
      const now = performance.now();
      for (const shot of snap.shots) this.shots.push({ shot, born: now });
      this.shots = this.shots.filter((s) => now - s.born < Math.max(80, s.shot.ticks * 34));
    } else {
      this.shots = [];
    }
    if (resetGround || first) this.paintGround();
    this.paintBuildings();
    this.paintUnits();
    if (first) {
      this.fitted = false;
      this.fit();
    }
  }

  private fit(): void {
    const app = this.app;
    const snap = this.snap;
    if (!app || !snap) return;
    const grid = snap.grid;
    const center = iso(grid / 2, grid / 2);
    const worldW = grid * TILE_W;
    const worldH = grid * TILE_H;
    const scale = Math.min((app.screen.width - 16) / worldW, (app.screen.height - 16) / worldH);
    this.world.scale.set(Math.max(0.2, scale));
    this.world.position.set(app.screen.width / 2 - center.x * this.world.scale.x, app.screen.height / 2 - center.y * this.world.scale.y);
    this.fitted = true;
  }

  private paintGround(): void {
    const g = this.ground;
    g.clear();
    // One polygon per tile. The plot is 44×44; the raid adds the 3-tile strip.
    const grid = this.snap?.grid ?? 44;
    const lo = this.snap?.mode === "battle" ? -3 : 0;
    const hi = grid + (this.snap?.mode === "battle" ? 3 : 0);
    for (let z = lo; z < hi; z++) {
      for (let x = lo; x < hi; x++) {
        const on = x >= 0 && z >= 0 && x < grid && z < grid;
        const a = iso(x, z);
        const b = iso(x + 1, z);
        const c = iso(x + 1, z + 1);
        const d = iso(x, z + 1);
        const alt = (x + z) % 2 === 0;
        const color = !on ? 0x1e3328 : alt ? 0x8fbf86 : 0x7eb075;
        g.poly([a.x, a.y, b.x, b.y, c.x, c.y, d.x, d.y]).fill({ color, alpha: on ? 1 : 0.55 });
      }
    }
  }

  private paintBuildings(): void {
    const snap = this.snap;
    if (!snap) return;
    this.actors = [];
    for (const child of this.objects.removeChildren()) {
      if (child !== this.ghost) child.destroy();
    }
    if (this.ghost) this.objects.addChild(this.ghost);
    for (const b of snap.buildings) {
      if (b.hidden) continue;
      const dead = b.alive === false;
      const tex = buildingTexture(b.kind, b.size, dead);
      const s = new Sprite(tex);
      s.anchor.set(0.5, 1);
      const at = front(b.x, b.z, b.size);
      s.position.set(at.x, at.y);
      s.width = b.size * TILE_W;
      s.height = (tex.height / tex.width) * s.width;
      s.zIndex = depth(b.x, b.z, b.size);
      if (snap.mode === "town" && b.id === this.selected) s.tint = 0xffe08a;
      this.objects.addChild(s);
      if (snap.mode === "battle" && b.alive && b.maxHp && b.hp != null && b.hp < b.maxHp) {
        this.bar(at.x, at.y - s.height - 4, b.hp / b.maxHp, b.size * TILE_W * 0.7, s.zIndex + 1);
      }
    }
  }

  private clearActors(): void {
    for (const s of this.actors) s.destroy();
    this.actors = [];
  }

  private paintUnits(): void {
    this.clearActors();
    const snap = this.snap;
    if (!snap || snap.mode !== "battle") return;
    for (const u of snap.units) this.drawUnit(u);
  }

  private drawUnit(u: Unit): void {
    const tex = troopTexture(u.troop, u.dir, u.alive ? u.act : "dead");
    const s = new Sprite(tex);
    s.anchor.set(0.5, 1);
    s.scale.set(SPRITE_SCALE);
    const at = iso(u.x / 1000, u.z / 1000);
    const bob = u.act === "walk" && u.alive ? Math.sin(performance.now() / 90 + u.i) * 1.5 : 0;
    s.position.set(at.x, at.y + bob);
    s.zIndex = depth(u.x / 1000, u.z / 1000, 0.2);
    this.objects.addChild(s);
    this.actors.push(s);
    if (u.alive && u.hp < u.maxHp) {
      const bar = this.bar(at.x, at.y - 28, u.hp / Math.max(1, u.maxHp), 22, s.zIndex + 1);
      this.actors.push(bar);
    }
  }

  private bar(x: number, y: number, k: number, w: number, z: number): Graphics {
    const g = new Graphics();
    g.zIndex = z;
    g.rect(x - w / 2, y, w, 4).fill({ color: 0x2a2018 });
    g.rect(x - w / 2, y, Math.max(0, w * k), 4).fill({ color: k > 0.35 ? 0x3d9a4a : 0xc4473a });
    this.objects.addChild(g);
    return g;
  }

  private drawFx = (): void => {
    const g = this.fx;
    g.clear();
    const now = performance.now();
    if (this.snap?.mode === "battle") this.paintUnits();
    for (const item of this.shots) {
      const life = Math.max(1, item.shot.ticks * 33);
      const t = Math.min(1, (now - item.born) / life);
      const x = item.shot.fromX + (item.shot.toX - item.shot.fromX) * t;
      const z = item.shot.fromZ + (item.shot.toZ - item.shot.fromZ) * t;
      const at = iso(x / 1000, z / 1000);
      const arc = item.shot.lob ? Math.sin(t * Math.PI) * -18 : 0;
      const color = item.shot.magic ? 0x7ec8ff : item.shot.ball ? 0x2c2c2c : 0xf2e2b0;
      g.circle(at.x, at.y + arc, item.shot.ball || item.shot.lob ? 4 : 2.5).fill({ color });
    }
    for (const bl of this.snap?.mode === "battle" ? this.snap.blasts : []) {
      const at = iso(bl.x / 1000, bl.z / 1000);
      g.circle(at.x, at.y, 14).fill({ color: 0xffb15a, alpha: 0.45 });
    }
  };

  private local(ev: PointerEvent): { x: number; y: number; tx: number; tz: number } {
    const canvas = this.app!.canvas;
    const rect = canvas.getBoundingClientRect();
    const gx = ev.clientX - rect.left;
    const gy = ev.clientY - rect.top;
    const p = this.world.toLocal({ x: gx, y: gy });
    const t = tileAt(p.x, p.y);
    return { x: gx, y: gy, tx: Math.floor(t.x), tz: Math.floor(t.y) };
  }

  private buildingAt(tx: number, tz: number): Building | undefined {
    const list = this.snap?.buildings ?? [];
    let best: Building | undefined;
    for (const b of list) {
      if (b.hidden || b.alive === false) continue;
      if (!hits(b, tx, tz)) continue;
      if (!best || b.x + b.z > best.x + best.z) best = b;
    }
    return best;
  }

  private onWheel = (ev: WheelEvent): void => {
    ev.preventDefault();
    const canvas = this.app?.canvas;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const gx = ev.clientX - rect.left;
    const gy = ev.clientY - rect.top;
    const before = this.world.toLocal({ x: gx, y: gy });
    const factor = ev.deltaY < 0 ? 1.12 : 1 / 1.12;
    const next = Math.min(3.2, Math.max(0.18, this.world.scale.x * factor));
    this.world.scale.set(next);
    const after = this.world.toGlobal(before);
    this.world.position.x += gx - after.x;
    this.world.position.y += gy - after.y;
  };

  private onDown = (ev: PointerEvent): void => {
    (ev.currentTarget as HTMLCanvasElement).setPointerCapture(ev.pointerId);
    const p = this.local(ev);
    this.pointers.set(ev.pointerId, { x: p.x, y: p.y });
    if (this.pointers.size === 2) {
      this.pinch = this.pinchOf();
      this.down = null;
      return;
    }
    const b = this.buildingAt(p.tx, p.tz);
    this.down = { x: p.x, y: p.y, tx: p.tx, tz: p.tz, id: this.snap?.mode === "town" && b?.id && b.id === this.selected ? b.id : 0, moved: false };
    this.dragId = this.down.id;
  };

  private pinchOf(): { dist: number; cx: number; cy: number } {
    const [a, b] = [...this.pointers.values()];
    return { dist: Math.hypot(a.x - b.x, a.y - b.y) || 1, cx: (a.x + b.x) / 2, cy: (a.y + b.y) / 2 };
  }

  private onMove = (ev: PointerEvent): void => {
    const prev = this.pointers.get(ev.pointerId);
    if (!prev) return;
    const p = this.local(ev);
    this.pointers.set(ev.pointerId, { x: p.x, y: p.y });
    if (this.pointers.size >= 2 && this.pinch) {
      const next = this.pinchOf();
      const factor = next.dist / this.pinch.dist;
      const before = this.world.toLocal({ x: this.pinch.cx, y: this.pinch.cy });
      const scale = Math.min(3.2, Math.max(0.18, this.world.scale.x * factor));
      this.world.scale.set(scale);
      const after = this.world.toGlobal(before);
      this.world.position.x += next.cx - after.x;
      this.world.position.y += next.cy - after.y;
      this.pinch = next;
      return;
    }
    if (!this.down) return;
    const dist = Math.hypot(p.x - this.down.x, p.y - this.down.y);
    if (dist > 6) this.down.moved = true;
    if (this.placing || this.dragId) {
      if (this.down.moved) this.handlers.onHover(p.tx, p.tz);
      return;
    }
    if (!this.down.moved) return;
    this.world.position.x += p.x - prev.x;
    this.world.position.y += p.y - prev.y;
  };

  private onUp = (ev: PointerEvent): void => {
    const p = this.local(ev);
    this.pointers.delete(ev.pointerId);
    if (this.pointers.size < 2) this.pinch = null;
    const down = this.down;
    this.down = null;
    if (!down || this.pointers.size > 0) return;
    if (down.moved && (this.placing || this.dragId)) {
      this.handlers.onDrop(p.tx, p.tz);
      this.dragId = 0;
      return;
    }
    if (!down.moved) this.handlers.onTap(down.tx, down.tz);
    this.dragId = 0;
  };
}
