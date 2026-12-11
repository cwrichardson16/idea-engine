// deno test --allow-read supabase/functions/raid-check   (from village/)
import { assert, assertEquals } from "jsr:@std/assert@1";
import { check, type Json, loadReferee, parseBody } from "./engine.ts";
import { SOURCE_HASH } from "./referee_wasm.ts";

const HERE = new URL(".", import.meta.url);
const VILLAGE = new URL("../../../", HERE);
const RAID = "aaaaaaaa-0000-4000-8000-000000000001";
const replay = loadReferee();

async function sha256(bytes: Uint8Array<ArrayBuffer>) {
  const d = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(d)).map((b) => b.toString(16).padStart(2, "0")).join("");
}
async function rsFiles(dir: string): Promise<string[]> {
  const out: string[] = [];
  for await (const e of Deno.readDir(new URL(dir + "/", VILLAGE))) {
    const p = `${dir}/${e.name}`;
    if (e.isDirectory) out.push(...await rsFiles(p));
    else if (e.name.endsWith(".rs")) out.push(p);
  }
  return out;
}
// tools/referee-source-hash.sh's rule.
async function sourceHash() {
  const files = [...await rsFiles("logic/src"), ...await rsFiles("referee/src")].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
  let text = "";
  for (const f of files) text += `${f}\n${await sha256(await Deno.readFile(new URL(f, VILLAGE)))}\n`;
  return await sha256(new TextEncoder().encode(text));
}

Deno.test("the embedded referee is built from the current game logic (else run tools/build-referee-wasm.sh)", async () => {
  assertEquals(SOURCE_HASH, await sourceHash());
});

Deno.test("the wasm referee gives the native referee's verdict", async () => {
  const input = await Deno.readTextFile(new URL("fixtures/raid.json", HERE));
  const expect = JSON.parse(await Deno.readTextFile(new URL("fixtures/raid.expect.json", HERE)));
  assertEquals(JSON.parse(replay(input)), expect);
  assertEquals(JSON.parse(replay(input)), expect, "the same twice");
});

Deno.test("a Balloonist raid: the wasm referee gives the native referee's verdict", async () => {
  // Four level 2 Balloonists that hover over their targets and bomb them (2026-12-03), then Footmen.
  const input = await Deno.readTextFile(new URL("fixtures/raid-balloon.json", HERE));
  const expect = JSON.parse(await Deno.readTextFile(new URL("fixtures/raid-balloon.expect.json", HERE)));
  const got = JSON.parse(replay(input));
  assertEquals(got, expect);
  assertEquals(got.error, undefined);
  assert(got.destroyed > 0, "the Balloonists destroyed something");
});

Deno.test("battle round 6: a drop on or beside a standing wall is refused, two out lands", async () => {
  // Walls along z=18 (19, 20, 21, 23) with an open tile at 22, a Keep at 20,20. A standing wall
  // closes its tile and the one round it: 20,17 and 22,17 are refused; 21,16 and 21,15 land.
  const input = await Deno.readTextFile(new URL("fixtures/raid-wallring.json", HERE));
  const expect = JSON.parse(await Deno.readTextFile(new URL("fixtures/raid-wallring.expect.json", HERE)));
  const got = JSON.parse(replay(input));
  assertEquals(got, expect);
  assertEquals(got.refused, 2, "20,17 and 22,17 sit in a wall's ring");
  const one = JSON.parse(input);
  one.drops = [{ at: 100, troop: "fighter", x: 21, z: 16 }];
  assertEquals(JSON.parse(replay(JSON.stringify(one))).refused, 0, "two tiles out lands");
  one.drops = [{ at: 100, troop: "fighter", x: 21, z: 17 }];
  assertEquals(JSON.parse(replay(JSON.stringify(one))).refused, 1, "one tile out is refused");
});

Deno.test("battle round 6: a walled yard's open middle takes a drop (no fill)", async () => {
  // A closed ring of walls (15..30 x 24..34) round a Keep at 25,28: 19,29 is open ground 2+ tiles
  // from every wall and the Keep, so it lands; 16,29 is beside the wall, refused.
  const base = JSON.parse(await Deno.readTextFile(new URL("fixtures/raid-wallring.json", HERE)));
  const wall = (x: number, z: number) => ({ kind: "wall", level: 1, x, z, gold: 0, grain: 0 });
  const plan = [{ kind: "townhall", level: 2, x: 25, z: 28, gold: 300, grain: 300 }];
  for (let x = 15; x <= 30; x++) plan.push(wall(x, 24), wall(x, 34));
  for (let z = 25; z < 34; z++) plan.push(wall(15, z), wall(30, z));
  const drop = (x: number, z: number) => JSON.parse(replay(JSON.stringify({ ...base, plan, drops: [{ at: 100, troop: "fighter", x, z }] })));
  assertEquals(drop(19, 29).refused, 0, "the yard's middle: lands");
  assertEquals(drop(16, 29).refused, 1, "beside the wall: refused");
});

Deno.test("a worst-case 3-minute raid replays well inside the edge CPU limit", async () => {
  const input = JSON.parse(await Deno.readTextFile(new URL("fixtures/raid.json", HERE)));
  // Trickle 60 troops over the whole clock.
  input.drops = Array.from({ length: 60 }, (_, i) => ({ at: 100 + i * 90, troop: "archer", x: 0, z: 2 + (i % 40) }));
  input.army = { archer: 60 };
  const t = performance.now();
  const v = JSON.parse(replay(JSON.stringify(input)));
  const ms = performance.now() - t;
  assert(Array.isArray(v.destroyed_ids), JSON.stringify(v));
  assert(ms < 1000, `${ms} ms`);
});

Deno.test("bad input gives an error verdict, not a crash", () => {
  assert("error" in JSON.parse(replay("{}")));
  assert("error" in JSON.parse(replay("not json")));
  assert("error" in JSON.parse(replay(JSON.stringify({ plan: [{ kind: "spaceship", level: 1, x: 0, z: 0 }], drops: [] }))));
});

Deno.test("parseBody takes {raid, result} only", () => {
  assertEquals(parseBody(JSON.stringify({ raid: RAID, result: { stars: 1 } })), { raid: RAID, result: { stars: 1 } });
  assertEquals(parseBody(JSON.stringify({ raid: "x", result: {} })), null);
  assertEquals(parseBody(JSON.stringify({ raid: RAID, result: [] })), null);
  assertEquals(parseBody("nope"), null);
  assertEquals(parseBody(JSON.stringify({ raid: RAID, result: { s: "x".repeat(300_000) } })), null);
});

function fakeDb(inputAnswer: Json) {
  const calls: { fn: string; args: unknown[] }[] = [];
  return {
    calls,
    deps: {
      input: (raid: string, attacker: string, result: Json) => {
        calls.push({ fn: "input", args: [raid, attacker, result] });
        return Promise.resolve(inputAnswer);
      },
      finish: (raid: string, attacker: string, result: Json, verdict: Json | null) => {
        calls.push({ fn: "finish", args: [raid, attacker, result, verdict] });
        return Promise.resolve({ ok: true, judged: verdict && !("error" in verdict) ? "referee" : "client" });
      },
      replay,
    },
  };
}

Deno.test("check: replays the server's input and finishes with the verdict", async () => {
  const input = JSON.parse(await Deno.readTextFile(new URL("fixtures/raid.json", HERE)));
  const expect = JSON.parse(await Deno.readTextFile(new URL("fixtures/raid.expect.json", HERE)));
  const db = fakeDb({ input });
  const claim = { stars: 3, percent: 100, destroyed: [0, 1, 2, 3, 4, 5], drops: [] };
  const out = await check(db.deps, "att", RAID, claim);
  assertEquals(out, { ok: true, judged: "referee" });
  assertEquals(db.calls.map((c) => c.fn), ["input", "finish"]);
  assertEquals(db.calls[0].args, [RAID, "att", claim]);
  assertEquals(db.calls[1].args[3], expect, "the verdict is the referee's own");
});

Deno.test("check: a final answer from the database is returned as is (repeat, void, not yours)", async () => {
  const db = fakeDb({ final: { ok: false, reason: "void" } });
  assertEquals(await check(db.deps, "att", RAID, {}), { ok: false, reason: "void" });
  assertEquals(db.calls.map((c) => c.fn), ["input"]);
});

Deno.test("check: a replay that fails still finishes (the client's result under the caps)", async () => {
  const db = fakeDb({ input: { plan: "junk" } });
  const out = await check(db.deps, "att", RAID, { stars: 1 });
  assertEquals(out, { ok: true, judged: "client" });
  assert("error" in (db.calls[1].args[3] as Json));
  const db2 = fakeDb({ input: {} });
  db2.deps.replay = () => {
    throw new Error("wasm trap");
  };
  assertEquals(await check(db2.deps, "att", RAID, {}), { ok: true, judged: "client" });
});

Deno.test("drop strip: drops 1 to 3 tiles off the plot land on every side; past it or in a ring, refused", async () => {
  // A Keep in the middle, a Ballista on the plot's west edge (x 0) and three walls on its north edge.
  // Seven drops land in the strip (-3..46) on all four sides and a corner; -1,11 sits in the Ballista's
  // ring (refused) and -4,21 is past the strip (refused); a Thunderbolt lands in the strip by the Ballista.
  const input = await Deno.readTextFile(new URL("fixtures/raid-strip.json", HERE));
  const expect = JSON.parse(await Deno.readTextFile(new URL("fixtures/raid-strip.expect.json", HERE)));
  const got = JSON.parse(replay(input));
  assertEquals(got, expect, "the wasm referee gives the native referee's verdict");
  assertEquals(got.error, undefined);
  assertEquals(got.refused, 2, "the ring tile and the tile past the strip");
  assert(got.destroyed > 0, "troops from the strip walked in");
});
