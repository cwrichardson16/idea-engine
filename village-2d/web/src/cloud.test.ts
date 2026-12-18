import assert from "node:assert/strict";
import test from "node:test";
import { CLOUD_SYNC, MemoryCloud, MemoryMatchmaker, pvpOffer, remoteCloud, starGain, type Opponent } from "./cloud.ts";

const NOW = Date.parse("2026-12-16T00:00:00Z");
const HOUR = 60 * 60 * 1000;

function foe(over: Partial<Opponent> = {}): Opponent {
  return {
    id: "def-1",
    name: "Mira Holt",
    keep: 5,
    trophies: 1200,
    pvpOn: true,
    shieldUntil: null,
    lastSeen: NOW - 2 * HOUR,
    plan: [{ kind: "townhall", level: 5, x: 20, z: 20, gold: 4000, grain: 2500 }],
    ...over,
  };
}

test("put_save inserts, then conflicts, then advances", () => {
  const cloud = new MemoryCloud();
  const ev = cloud.addEvent("p1", "review", 10);
  assert.deepEqual(cloud.putSave("p1", "v2|1|abc", 17, 1), { ok: false, conflict: true, version: 0 });
  assert.deepEqual(cloud.putSave("p1", "v2|1|abc", 17, 0, [ev.id]), { ok: true, version: 1 });
  assert.equal(cloud.events[0].applied, true);
  const clash = cloud.putSave("p1", "other", 17, 0);
  assert.equal(clash.ok, false);
  if (!clash.ok) {
    assert.equal(clash.version, 1);
    assert.equal(clash.text, "v2|1|abc");
  }
  assert.deepEqual(cloud.putSave("p1", "v2|1|next", 17, 1), { ok: true, version: 2 });
  assert.equal(cloud.getState("p1").save?.text, "v2|1|next");
  assert.equal(cloud.getState("p1").events.length, 0);
});

test("pvp_offer matches the SQL at equal trophies and at the cap", () => {
  assert.deepEqual(pvpOffer(1000, 1000), { win: 22, lose: 7 });
  assert.deepEqual(pvpOffer(1000, 1600), { win: 43, lose: 1 });
  assert.deepEqual(starGain(3, 22), 22);
  assert.equal(starGain(1, 30), 2);
  assert.equal(starGain(1, 22), 1);
  assert.equal(starGain(2, 22), 7);
  assert.equal(starGain(0, 22), 0);
});

test("find_match skips shields, stale players, and a wide trophy gap", () => {
  const mm = new MemoryMatchmaker({ id: "me", keep: 5, trophies: 1000 }, [
    foe({ id: "shield", shieldUntil: NOW + HOUR }),
    foe({ id: "asleep", lastSeen: NOW - 8 * 24 * HOUR }),
    foe({ id: "rich", trophies: 2000 }),
    foe({ id: "near", name: "Near Keep", keep: 6, trophies: 1100 }),
  ], NOW);
  const got = mm.findMatch();
  assert.equal(got.ok, true);
  if (got.ok) {
    assert.equal(got.name, "Near Keep");
    assert.equal(got.cost, 150);
    assert.equal(got.gold, 4000);
    assert.equal(got.grain, 2500);
    assert.equal(got.offerWin, pvpOffer(1000, 1100).win);
  }
});

test("a second search voids the scout, and a fight must finish", () => {
  const mm = new MemoryMatchmaker({ id: "me", keep: 5, trophies: 1000 }, [foe()], NOW);
  assert.equal(mm.findMatch(["def-1"]).ok, false);
  const first = mm.findMatch();
  assert.equal(first.ok, true);
  if (!first.ok) return;
  const again = mm.findMatch();
  assert.equal(again.ok, true);
  if (!again.ok) return;
  assert.notEqual(again.raid, first.raid);
  const quiet = mm.finishRaid(again.raid, { stars: 0, percent: 0, gold: 0, grain: 0, drops: 0 });
  assert.equal(quiet.void, true);
  const live = mm.findMatch();
  assert.equal(live.ok, true);
  if (!live.ok) return;
  mm.beginRaid(live.raid);
  assert.throws(() => mm.findMatch(), /finish your raid first/);
  const done = mm.finishRaid(live.raid, { stars: 3, percent: 100, gold: 4000, grain: 2500, drops: 4 });
  assert.equal(done.trophies, live.offerWin);
  assert.equal(mm.finishRaid(live.raid, { stars: 3, percent: 100, gold: 0, grain: 0, drops: 4 }).repeat, true);
});

test("cloud sync stays off and the remote client does not run", () => {
  assert.equal(CLOUD_SYNC, false);
  assert.throws(() => remoteCloud(), /cloud sync is off/);
});
