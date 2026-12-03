// The Anki panel block (panel_view.ts): the save is read the way Town::decode reads it.
import { assertEquals } from "jsr:@std/assert@1";
import { loadPanel, newsBlock, panelBlock, readSave, streakBlock } from "./panel_view.ts";

// logic/tests/save.rs FROZEN v19 (Rust decodes it to Lore 350, XP 1234, Dragon Knight 3; one Mason's Lodge).
const V19 = "1900,1500,40,52,21;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,90000;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,40000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20000,260,3,2,0,1,20000,72000000,79200000,5#19,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,1,1,1,1;1,60000,3660000#1;5000;0.15000;1#aaaaaaaa-0000-4000-8000-000000000001:lost_gold,aaaaaaaa-0000-4000-8000-000000000001:trap;300.100#350,1234;dragonknight.3";
const kept = (town: string, then = 0, wall = 0) => `v2|${then}|${town}@${wall}`;

Deno.test("panel: the v19 save reads as Rust reads it", () => {
  assertEquals(readSave(kept(V19), 0), {
    gold: 1900, grain: 1500, crowns: 40, knowledge: 52, lore: 350, xp: 1234,
    builders: 1, builders_busy: 0, dragon_knight_level: 3,
    // Two Fighters queued at 61,000 (20 s each); "You were raided" open with 300 Gold, 100 Grain.
    jobs: [], army_left_ms: 101_000, raided_gold: 300, raided_grain: 100,
  });
});

Deno.test("panel: a builder is busy until its job's end, in village time", () => {
  const busy = V19.replace(";2,6,7,7,7,0,", ";2,6,7,7,7,5000,");
  assertEquals(readSave(kept(busy, 1000, 0), 2000)!.builders_busy, 1);
  assertEquals(readSave(kept(busy, 1000, 0), 10_000)!.builders_busy, 0);
});

Deno.test("panel: before v19 there is no Lore, XP or hero; junk is null", () => {
  const v18 = V19.slice(0, V19.lastIndexOf("#")).replace("#19,20001#", "#18,20001#");
  const r = readSave(kept(v18), 0)!;
  assertEquals([r.lore, r.xp, r.dragon_knight_level, r.gold], [0, 0, 0, 1900]);
  for (const bad of [null, 5, "", "hello", "v3|0|x@0", kept("a,b,c")]) assertEquals(readSave(bad, 0), null);
});

Deno.test("panel: the reply shape panel.py reads (player, wallet, builders) adds unapplied rewards", () => {
  const save = readSave(kept(V19), 0);
  const ev = [
    { kind: "xp", n: 66, applied: false }, { kind: "xp", n: 500, applied: true },
    { kind: "knowledge", n: 8, applied: false }, { kind: "card_chest", n: 2, applied: false },
  ];
  // XP 1234 + 66 = 1300: level 7 (1 -> 7 costs 50 x (1+...+6) = 1050), 250 into it, 350 needed.
  assertEquals(panelBlock(" Ada ", save, ev), {
    player: { name: "Ada", level: 7, xp: 1300, xp_into: 250, xp_need: 350, dragon_knight_level: 3 },
    wallet: { gold: 1900, grain: 1500, crowns: 40, knowledge_total: 60, lore: 390 },
    builders_free: 1, builder_free: true, builders: 1,
  });
  assertEquals(panelBlock(null, null, []), {
    player: { level: 1, xp: 0, xp_into: 0, xp_need: 50, dragon_knight_level: 0 },
  });
});

// The verifier's case: after a raid the panel showed Gold 1,900 next to "lost 1,100". Waiting raid events
// move gold and grain the way the game applies them (economy.rs apply_raid), in event order, never below 0.
Deno.test("panel: the wallet takes waiting raid losses and credits as the game will", () => {
  const save = readSave(kept(V19), 0);
  const w = (ev: { id: number; kind: string; n: number; applied: boolean }[]) => panelBlock(null, save, ev).wallet;
  assertEquals(w([{ id: 1, kind: "lost_gold", n: 1100, applied: false }]).gold, 800);
  assertEquals(w([{ id: 1, kind: "lost_gold", n: 1100, applied: true }]).gold, 1900, "applied: already in the save");
  // Grain 1500: lose 2000 (down to 0, not -500), then a 300 refund -> 300. Order is by id, not by row order.
  assertEquals(w([{ id: 9, kind: "refund_grain", n: 300, applied: false }, { id: 4, kind: "lost_grain", n: 2000, applied: false }]).grain, 300);
  assertEquals(w([{ id: 1, kind: "loot_gold", n: 250, applied: false }, { id: 2, kind: "clawback_gold", n: 50, applied: false }]).gold, 2100);
});
