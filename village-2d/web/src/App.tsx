import { useCallback, useEffect, useRef, useState } from "react";
import { Stage, type Ghost } from "./iso/stage";
import { atlasMeta, loadArt } from "./iso/sprites";
import { loadMute, setMuted, sfx } from "./sfx";
import { CampaignMap, Stars, campOpen, seedCampaignStars, type Camp } from "./campaign";
import { CLOUD_SYNC } from "./cloud";
import { loadSim, loadText, type Sim, type Snap, type TownSnap, type Verdict } from "./sim";

const SAVE_KEY = "stonehaven-2d";
const TUT_KEY = "stonehaven-2d-tut";

const FIXTURES = [
  { id: "grown", label: "Grown", url: "/fixtures/grown-village.txt" },
  { id: "keep8", label: "Keep 8", url: "/fixtures/keep8-busy.txt" },
] as const;

type KindCard = {
  kind: string;
  name: string;
  pic: string;
  size: number;
  res: string;
  cost: number;
  count: number;
  max: number;
  ok: boolean;
  error: string;
};

type Inspect = {
  id: number;
  name: string;
  pic: string;
  level: number;
  busy: boolean;
  collect: number;
  action: string;
  upgradeRes: string;
  upgradeCost: number;
  upgradeSecs: number;
  upgradeLeft: string;
  upgradeError: string;
  stats: { label: string; now: string; next: string }[];
};

type Army = {
  cap: number;
  used: number;
  troops: { key: string; name: string; have: number; housing: number; cost: number; secs: number; ok: boolean; error: string }[];
  queue: { key: string; name: string; count: number; left: string; pct: number }[];
};

type Drawer = "none" | "shop" | "army" | "place" | "select" | "lab";

function comma(n: number): string {
  return Math.floor(n).toLocaleString("en-US");
}

function resWord(res: string): string {
  if (res === "grain") return "grain";
  if (res === "gems") return "gems";
  return "gold";
}

function isSnap(v: unknown): v is Snap {
  return !!v && typeof v === "object" && "mode" in v;
}

function Icon({ pic, level }: { pic: string; level: number }) {
  const meta = atlasMeta();
  if (!meta) return <span className="inline-block h-8 w-8" />;
  const prefix = `b:${pic}:`;
  let best: { x: number; y: number; w: number; h: number } | null = null;
  let bestLv = -1;
  for (const [key, frame] of Object.entries(meta.frames)) {
    if (!key.startsWith(prefix)) continue;
    const lv = Number(key.slice(prefix.length));
    if (lv <= Math.max(1, level) && lv > bestLv) {
      best = frame;
      bestLv = lv;
    }
  }
  if (!best) return <span className="inline-block h-8 w-8 rounded bg-[#e7d7b4]" />;
  const scale = 36 / best.h;
  return (
    <span
      className="inline-block shrink-0"
      style={{
        width: best.w * scale,
        height: 36,
        backgroundImage: "url(/atlas.webp)",
        backgroundRepeat: "no-repeat",
        backgroundPosition: `-${best.x * scale}px -${best.y * scale}px`,
        backgroundSize: `${meta.w * scale}px ${meta.h * scale}px`,
      }}
    />
  );
}

function sameVerdict(got: Verdict, expect: Verdict): boolean {
  return got.percent === expect.percent && got.stars === expect.stars && got.destroyed === expect.destroyed && got.buildings === expect.buildings && !got.error;
}

export function App() {
  const host = useRef<HTMLDivElement>(null);
  const stage = useRef<Stage | null>(null);
  const sim = useRef<Sim | null>(null);
  const [snap, setSnap] = useState<Snap | null>(null);
  const [, setNote] = useState("Loading simulation…");
  const [, setFixture] = useState<(typeof FIXTURES)[number]["id"]>("grown");
  const [placing, setPlacing] = useState<KindCard | null>(null);
  const [selected, setSelected] = useState(0);
  const [info, setInfo] = useState<Inspect | null>(null);
  const [catalog, setCatalog] = useState<KindCard[]>([]);
  const [army, setArmy] = useState<Army | null>(null);
  const [hero, setHero] = useState<{ level: number; cap: number; lore: number; cost: number; error: string } | null>(null);
  const [drawer, setDrawer] = useState<Drawer>("none");
  const [raidOn, setRaidOn] = useState(false);
  const [live, setLive] = useState(false);
  const [dropTroop, setDropTroop] = useState("fighter");
  const [playing, setPlaying] = useState(false);
  const [checked, setChecked] = useState<"pass" | "fail" | "">("");
  const [ready, setReady] = useState(false);
  const [dev, setDev] = useState(false);
  const [mapOpen, setMapOpen] = useState(false);
  const [camps, setCamps] = useState<Camp[]>([]);
  const [mapPick, setMapPick] = useState<number | null>(null);
  const [tut, setTut] = useState<number | null>(null);
  const [muted, setMute] = useState(false);
  const [editing, setEditing] = useState(false);
  const [spellMode, setSpellMode] = useState(false);
  const [, setResult] = useState<{ percent: number; stars: number; gold: number; grain: number } | null>(null);
  const placingRef = useRef(placing);
  const selectedRef = useRef(selected);
  const snapRef = useRef(snap);
  const hover = useRef<{ x: number; z: number } | null>(null);
  const expectRef = useRef<Verdict | null>(null);
  const replayOk = useRef(false);
  const liveRef = useRef(false);
  const dropRef = useRef(dropTroop);
  const spellRef = useRef(false);
  const editingRef = useRef(false);
  placingRef.current = placing;
  selectedRef.current = selected;
  snapRef.current = snap;
  liveRef.current = live;
  dropRef.current = dropTroop;
  spellRef.current = spellMode;
  editingRef.current = editing;

  const apply = useCallback((next: unknown) => {
    if (!isSnap(next)) {
      const err = (next as { error?: string }).error;
      if (err) setNote(err);
      return;
    }
    setSnap(next);
    snapRef.current = next;
    stage.current?.setSnapshot(next);
  }, []);

  const showGhost = useCallback((g: Ghost) => stage.current?.setGhost(g), []);

  const refreshCatalog = useCallback((engine: Sim) => {
    setCatalog((engine.call({ op: "catalog" }) as { kinds: KindCard[] }).kinds ?? []);
  }, []);

  const refreshArmy = useCallback((engine: Sim) => {
    setArmy(engine.call({ op: "army" }) as Army);
    setHero(engine.call({ op: "hero" }) as { level: number; cap: number; lore: number; cost: number; error: string });
  }, []);

  const openInfo = useCallback((engine: Sim, id: number) => {
    if (!id) {
      setInfo(null);
      setSelected(0);
      return;
    }
    const card = engine.call({ op: "inspect", id }) as Inspect;
    if (!card || (card as { error?: string }).error && !card.name) {
      setNote((card as { error?: string }).error ?? "Can't inspect");
      return;
    }
    setInfo(card);
    setSelected(id);
    setDrawer("select");
  }, []);

  useEffect(() => {
    const el = host.current;
    if (!el) return;
    let dead = false;
    const view = new Stage({
      onTap: (x, z) => {
        const s = sim.current;
        const cur = snapRef.current;
        if (!s || !cur) return;
        if (cur.mode === "battle") {
          if (!liveRef.current) return;
          const res = spellRef.current
            ? s.call({ op: "cast", spell: "thunderbolt", x, z })
            : dropRef.current === "hero"
              ? s.call({ op: "deploy_hero", x, z })
              : s.call({ op: "deploy", troop: dropRef.current, x, z });
          if (isSnap(res)) {
            apply(res);
            sfx.sword();
          } else setNote((res as { error?: string }).error ?? "Can't drop");
          return;
        }
        const place = placingRef.current;
        if (place) {
          const res = s.call({ op: "place", kind: place.kind, x, z });
          if (isSnap(res) && (res as TownSnap).ok) {
            const next = res as TownSnap & { nextX?: number; nextZ?: number };
            apply(res);
            sfx.place();
            persist(s);
            refreshCatalog(s);
            if (place.kind === "wall" && next.nextX != null && next.nextZ != null) {
              showGhost({ pic: place.pic, size: 1, x: next.nextX, z: next.nextZ, ok: true });
              setNote("Next wall");
            } else {
              setPlacing(null);
              view.setPlacing(false);
              showGhost(null);
              setDrawer("shop");
              setNote(`Placed ${place.name}`);
            }
          } else setNote((res as { error?: string }).error ?? "Can't place");
          return;
        }
        const hit = [...cur.buildings].reverse().find((b) => b.id && x >= b.x && x < b.x + b.size && z >= b.z && z < b.z + b.size);
        if (hit?.id && hit.collect && hit.collect > 0 && !editingRef.current) {
          const got = s.call({ op: "collect", id: hit.id }) as TownSnap & { collected?: number };
          if (isSnap(got)) {
            apply(got);
            sfx.collect();
            persist(s);
            setNote(got.collected ? `Collected ${comma(got.collected)}` : "Nothing to collect");
          }
          return;
        }
        if (editingRef.current && hit?.id) {
          /* drag handles the move; a tap just selects */
        }
        const id = hit?.id ?? 0;
        selectedRef.current = id;
        view.setSelected(id);
        if (id) openInfo(s, id);
        else {
          setInfo(null);
          setSelected(0);
          setDrawer("none");
          setNote("Empty ground");
        }
      },
      onHover: (x, z) => {
        hover.current = { x, z };
        const s = sim.current;
        const place = placingRef.current;
        const id = selectedRef.current;
        if (!s) return;
        if (place) {
          const res = s.call({ op: "can_place", kind: place.kind, x, z }) as { ok: boolean; error?: string };
          showGhost({ pic: place.pic, size: place.size, x, z, ok: !!res.ok });
          if (!res.ok && res.error) setNote(res.error);
          return;
        }
        if (id && snapRef.current?.mode === "town") {
          const res = s.call({ op: "can_move", id, x, z }) as { ok: boolean; error?: string };
          const b = (snapRef.current as TownSnap).buildings.find((n) => n.id === id);
          if (b) showGhost({ pic: b.pic, size: b.size, x, z, ok: !!res.ok });
          if (!res.ok && res.error) setNote(res.error);
        }
      },
      onDrop: (x, z) => {
        const s = sim.current;
        if (!s) return;
        const place = placingRef.current;
        if (place) {
          const res = s.call({ op: "place", kind: place.kind, x, z });
          showGhost(null);
          if (isSnap(res) && (res as TownSnap).ok) {
            const next = res as TownSnap & { nextX?: number; nextZ?: number };
            apply(res);
            sfx.place();
            persist(s);
            refreshCatalog(s);
            if (place.kind === "wall" && next.nextX != null && next.nextZ != null) {
              showGhost({ pic: place.pic, size: 1, x: next.nextX, z: next.nextZ, ok: true });
              setNote("Next wall");
            } else {
              setPlacing(null);
              view.setPlacing(false);
              setDrawer("shop");
              setNote(`Placed ${place.name}`);
            }
          } else setNote((res as { error?: string }).error ?? "Can't place");
          return;
        }
        const id = selectedRef.current;
        if (!id) return;
        const res = s.call({ op: editingRef.current ? "layout_put" : "move", id, x, z });
        showGhost(null);
        if (isSnap(res)) {
          apply(res);
          openInfo(s, id);
          setNote((res as TownSnap).ok ? `Moved #${id}` : (res as TownSnap).error ?? "Can't move");
        }
      },
    });
    stage.current = view;
    const boot = async () => {
      await loadArt();
      await view.mount(el);
      if (dead) return;
      const engine = await loadSim();
      if (dead) return;
      sim.current = engine;
      (window as unknown as { __stonehaven?: Sim }).__stonehaven = engine;
      setMute(loadMute());
      const shot = new URLSearchParams(location.search).get("shot");
      if (shot === "mid") {
        const text = await loadText(FIXTURES[1].url);
        engine.call({ op: "load", text });
        startShowcase(engine, view);
      }
      else if (shot === "raid") await startReplay(engine, view, false);
      else if (!shot) {
        const saved = localStorage.getItem(SAVE_KEY);
        const next = saved ? engine.call({ op: "load", text: saved }) : engine.call({ op: "fresh" });
        if (!isSnap(next)) throw new Error("could not start");
        apply(next);
        refreshCatalog(engine);
        refreshArmy(engine);
        if (!localStorage.getItem(TUT_KEY)) setTut(0);
        setNote(saved ? "Village restored" : "A new village");
      } else {
        const which = shot === "keep8" ? FIXTURES[1] : FIXTURES[0];
        setFixture(which.id);
        await openFixture(engine, view, which.url);
        if (shot === "shop") {
          refreshCatalog(engine);
          setDrawer("shop");
        }
        if (shot === "campaign") {
          const raw = await loadText(FIXTURES[0].url);
          const loaded = engine.call({ op: "load", text: seedCampaignStars(raw) });
          if (isSnap(loaded)) apply(loaded);
          const list = engine.call({ op: "campaign" }) as { levels: Camp[] };
          setCamps(list.levels ?? []);
          setMapPick(4);
          setMapOpen(true);
        }
      }
      if (!dead) setReady(true);
    };
    void boot().catch((e: unknown) => setNote(e instanceof Error ? e.message : String(e)));
    const ro = new ResizeObserver(() => view.resize());
    ro.observe(el);
    return () => {
      dead = true;
      ro.disconnect();
      view.destroy();
    };
  }, [apply, openInfo, refreshCatalog, showGhost]);

  function persist(engine: Sim) {
    if (new URLSearchParams(location.search).get("shot")) return;
    try {
      const enc = engine.call({ op: "encode" }) as { text?: string };
      if (enc.text) localStorage.setItem(SAVE_KEY, enc.text);
    } catch {
      /* ignore */
    }
  }

  useEffect(() => {
    if (!ready) return;
    let last = performance.now();
    const id = window.setInterval(() => {
      const engine = sim.current;
      if (!engine || snapRef.current?.mode === "battle") {
        last = performance.now();
        return;
      }
      const now = performance.now();
      const ms = Math.min(2000, Math.round(now - last));
      last = now;
      if (ms < 80) return;
      const next = engine.call({ op: "tick", ms });
      if (isSnap(next)) apply(next);
    }, 250);
    return () => window.clearInterval(id);
  }, [ready, apply]);

  async function openFixture(engine: Sim, view: Stage, url: string) {
    setRaidOn(false);
    setLive(false);
    setPlaying(false);
    setResult(null);
    setChecked("");
    setPlacing(null);
    setSelected(0);
    setInfo(null);
    setDrawer("none");
    view.setPlacing(false);
    view.setSelected(0);
    view.setGhost(null);
    const text = await loadText(url);
    const next = engine.call({ op: "load", text });
    if (!isSnap(next)) throw new Error((next as { error?: string }).error ?? "load failed");
    apply(next);
    refreshCatalog(engine);
    refreshArmy(engine);
    setNote(url.includes("keep8") ? "Keep 8" : "Grown village");
  }

  function startShowcase(engine: Sim, view: Stage) {
    const frame = engine.call({ op: "showcase_raid" });
    setRaidOn(true);
    setLive(false);
    setPlaying(false);
    setPlacing(null);
    setDrawer("none");
    view.setPlacing(false);
    view.setGhost(null);
    apply(frame);
    if (isSnap(frame) && frame.mode === "battle") {
      setNote(`Keep 8 raid · ${frame.percent}% · ${frame.destroyed} down`);
    }
  }

  async function startReplay(engine: Sim, view: Stage, jumpMid: boolean) {
    const raid = JSON.parse(await loadText("/fixtures/raid.json")) as unknown;
    const expected = JSON.parse((await loadText("/fixtures/raid.expect.json")).trim()) as Verdict;
    const got = engine.call({ op: "replay", raid }) as Verdict;
    expectRef.current = expected;
    const replayMatch = sameVerdict(got, expected) && JSON.stringify(got) === JSON.stringify(expected);
    replayOk.current = replayMatch;
    setChecked(replayMatch ? "pass" : "fail");
    const frame = engine.call({ op: "battle", raid });
    setRaidOn(true);
    setLive(false);
    setPlacing(null);
    setDrawer("none");
    view.setPlacing(false);
    view.setGhost(null);
    if (jumpMid) {
      const mid = engine.call({ op: "step", n: 520 });
      apply(mid);
      setPlaying(false);
      setNote(`Mid-raid · referee ${expected.percent}% · ${expected.stars}★`);
    } else {
      apply(frame);
      setPlaying(true);
    }
  }

  useEffect(() => {
    if (!playing) return;
    let id = 0;
    const tick = () => {
      const engine = sim.current;
      const cur = snapRef.current;
      if (!engine || !cur || cur.mode !== "battle") {
        setPlaying(false);
        return;
      }
      if (cur.over) {
        setPlaying(false);
        const expected = expectRef.current;
        if (expected && !liveRef.current) {
          const ok = cur.percent === expected.percent && cur.stars === expected.stars && replayOk.current;
          setChecked(ok ? "pass" : "fail");
          setNote(ok ? `Raid over · ${cur.percent}% · ${cur.stars}★ matches referee` : `Mismatch ${cur.percent}%`);
        }
        return;
      }
      const next = engine.call({ op: "step", n: cur.units.length ? 2 : 8 });
      if (isSnap(next) && next.mode === "battle" && next.shots.length) {
        if (next.shots.some((s) => s.ball || s.lob)) sfx.cannon();
        else sfx.arrow();
      }
      apply(next);
      id = requestAnimationFrame(tick);
    };
    id = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(id);
  }, [playing, apply]);

  const town = snap?.mode === "town" ? snap : null;
  const battle = snap?.mode === "battle" ? snap : null;
  const btn = "shrink-0 rounded-full bg-[#e7d7b4] px-2 py-0.5 text-[12px] leading-none";
  const btnOn = "shrink-0 rounded-full bg-fern px-2 py-0.5 text-[12px] leading-none text-parchment";

  return (
    <div className="relative h-full overflow-hidden bg-[#c5d492] font-serif text-ink" data-ready={ready ? "1" : "0"} data-verdict={checked} data-selected={selected} data-cloud={CLOUD_SYNC ? "on" : "off"} data-drawer={mapOpen ? "campaign" : raidOn ? "raid" : drawer}>
      <div ref={host} className="absolute inset-0" />
      <div className="pointer-events-none absolute inset-0">
        <div className="pointer-events-auto absolute left-2 top-2 flex items-center gap-1 rounded-full bg-[#f3e6c8]/95 px-2 py-1 text-[12px] shadow-md ring-1 ring-[#c9b896]">
          <Icon pic="keep" level={town?.keep ?? 1} />
          <span className="font-semibold">Stonehaven</span>
          <span>{town ? `Keep ${town.keep ?? 1}` : "Raid"}</span>
          {new URLSearchParams(location.search).get("harness") === "webgl" ? (
            <span className="rounded-full bg-[#d7e8cf] px-1.5 text-[10px] text-[#2f6b3a]">WebGL</span>
          ) : null}
          <button type="button" className="text-[#6d624e]" onClick={() => { setDev((d) => !d); sfx.tap(); }} aria-label="Dev">
            ···
          </button>
        </div>
        <div className="pointer-events-auto absolute right-2 top-2 flex max-w-[62%] flex-wrap justify-end gap-1 text-[12px]">
          <span className="rounded-full bg-[#f3e6c8]/95 px-2 py-1 shadow-md ring-1 ring-[#c9b896] text-[#6a5428]">Gold {comma(town?.gold ?? battle?.gold ?? 0)}</span>
          <span className="rounded-full bg-[#f3e6c8]/95 px-2 py-1 shadow-md ring-1 ring-[#c9b896] text-[#3f6b48]">Grain {comma(town?.grain ?? battle?.grain ?? 0)}</span>
          {town ? <span className="rounded-full bg-[#f3e6c8]/95 px-2 py-1 shadow-md ring-1 ring-[#c9b896] text-[#7a4ea3]">Gems {comma(town.gems)}</span> : null}
          {town ? (
            <span className="rounded-full bg-[#f3e6c8]/95 px-2 py-1 shadow-md ring-1 ring-[#c9b896]">
              {(town.builders ?? 0) > 0 && (town.builders ?? 0) === (town.buildersBusy ?? 0)
                ? `Builders ${town.builders} busy`
                : `Builders ${Math.max(0, (town.builders ?? 0) - (town.buildersBusy ?? 0))}/${town.builders ?? 0}`}
            </span>
          ) : battle ? (
            <span className="flex items-center gap-1 rounded-full bg-[#f3e6c8]/95 px-2 py-1 shadow-md ring-1 ring-[#c9b896]">{battle.percent}% <Stars n={battle.stars} /></span>
          ) : null}
        </div>

        {!raidOn && (
          <div className="pointer-events-auto absolute bottom-2 left-2 flex gap-1">
            <button type="button" className={btnOn} onClick={() => {
              const engine = sim.current;
              if (!engine) return;
              sfx.tap();
              const res = engine.call({ op: "raid_town" });
              if (!isSnap(res)) { setNote((res as { error?: string }).error ?? "Train troops first"); return; }
              setRaidOn(true); setLive(true); setPlaying(true); setMapOpen(false); apply(res); setNote("Tap outside the walls");
            }}>Attack</button>
            <button type="button" data-action="campaign" className={btn} onClick={() => {
              const engine = sim.current;
              if (!engine) return;
              sfx.tap();
              const list = engine.call({ op: "campaign" }) as { levels: Camp[] };
              setCamps(list.levels ?? []);
              const levels = list.levels ?? [];
              const next = levels.findIndex((c, i) => campOpen(levels, i) && c.stars === 0);
              setMapPick(next >= 0 ? next : 0);
              setMapOpen(true);
            }}>Campaign</button>
          </div>
        )}

        {!raidOn && (
          <div className="pointer-events-auto absolute bottom-2 right-2 flex max-w-[48%] flex-wrap justify-end gap-1">
            <button type="button" data-action="shop" className={drawer === "shop" || drawer === "place" ? btnOn : btn} onClick={() => { sfx.tap(); setMapOpen(false); setDrawer(drawer === "shop" ? "none" : "shop"); setPlacing(null); stage.current?.setPlacing(false); stage.current?.setGhost(null); }}>Build</button>
            <button type="button" data-action="army" className={drawer === "army" ? btnOn : btn} onClick={() => { sfx.tap(); if (sim.current) refreshArmy(sim.current); setDrawer(drawer === "army" ? "none" : "army"); }}>Army</button>
            <button type="button" className={drawer === "lab" ? btnOn : btn} onClick={() => { sfx.tap(); setDrawer(drawer === "lab" ? "none" : "lab"); }}>Research</button>
            <button type="button" className={editing ? btnOn : btn} onClick={() => {
              const engine = sim.current;
              if (!engine) return;
              sfx.tap();
              if (editing) {
                const res = engine.call({ op: "layout_apply" });
                if (isSnap(res)) { apply(res); persist(engine); setEditing(false); setNote("Layout saved"); }
                else setNote((res as { error?: string }).error ?? "Can't save");
              } else {
                engine.call({ op: "layout_begin" });
                setEditing(true);
                setDrawer("none");
                setNote("Drag buildings, then Keep layout");
              }
            }}>{editing ? "Keep layout" : "Layout"}</button>
            {editing && (
              <button type="button" className={btn} onClick={() => {
                const engine = sim.current;
                if (!engine) return;
                const res = engine.call({ op: "layout_cancel" });
                if (isSnap(res)) apply(res);
                setEditing(false);
                setNote("Layout cancelled");
              }}>Cancel</button>
            )}
          </div>
        )}

        {raidOn && battle && (
          <div className="pointer-events-auto absolute bottom-2 left-1/2 flex max-w-[calc(100%-0.75rem)] -translate-x-1/2 flex-nowrap items-center gap-1.5 whitespace-nowrap rounded-full bg-[#f3e6c8]/95 px-2.5 py-1 text-[12px] leading-none shadow-md ring-1 ring-[#c9b896]">
            <span className="font-semibold">{battle.percent}%</span>
            <Stars n={battle.stars} />
            <span className="text-[#6a5428]">Gold {comma(battle.gold)}</span>
            <span className="text-[#3f6b48]">Grain {comma(battle.grain)}</span>
            {live && ["fighter", "archer", "brute", "wizard", "hero"].map((key) => (
              <button key={key} type="button" className={dropTroop === key && !spellMode ? btnOn : btn} onClick={() => { setDropTroop(key); setSpellMode(false); sfx.tap(); }}>{key}</button>
            ))}
            {live && <button type="button" className={spellMode ? btnOn : btn} onClick={() => { setSpellMode(true); sfx.tap(); }}>Bolt</button>}
            <button type="button" className={btn} onClick={() => setPlaying((p) => !p)}>{playing ? "Pause" : "Play"}</button>
            <button type="button" data-action="finish" className={btn} onClick={() => {
              const engine = sim.current;
              if (!engine) return;
              if (!live) {
                const next = engine.call({ op: "step", n: 8000 });
                apply(next);
                setPlaying(false);
                const expected = expectRef.current;
                if (isSnap(next) && next.mode === "battle" && expected) {
                  const ok = next.percent === expected.percent && next.stars === expected.stars && replayOk.current;
                  setChecked(ok ? "pass" : "fail");
                  setNote(ok ? `Final ${next.percent}% · ${next.stars}★ matches referee` : "Final mismatch");
                }
                return;
              }
              const end = engine.call({ op: "end_raid" }) as TownSnap & { result?: { percent: number; stars: number; gold: number; grain: number } };
              if (isSnap(end)) {
                apply(end);
                persist(engine);
                setResult(end.result ?? null);
                setRaidOn(false);
                setLive(false);
                setPlaying(false);
                setNote(end.result ? `Raid ended · ${end.result.percent}% · ${end.result.stars}★` : "Raid ended");
              }
            }}>{live ? "End raid" : "Finish"}</button>
            {checked === "pass" ? <span className="rounded-full bg-[#d7e8cf] px-1.5 py-0.5 text-[#2f6b3a]">Referee</span> : checked === "fail" ? <span className="rounded-full bg-[#f0d2cc] px-1.5 py-0.5 text-[#8d3d32]">Mismatch</span> : null}
          </div>
        )}

        {drawer !== "none" && !raidOn && (
          <div className="pointer-events-auto absolute bottom-12 right-2 max-h-[46%] w-[min(440px,calc(100%-1rem))] overflow-auto rounded-2xl bg-[#f3e6c8]/95 p-2 text-[12px] shadow-lg ring-1 ring-[#c9b896]">
            {drawer === "shop" && (
              <div className="flex gap-1 overflow-x-auto">
                {catalog.map((k) => (
                  <button key={k.kind} type="button" title={k.ok ? `${k.count}/${k.max}` : k.error} disabled={!k.ok} className="flex h-[78px] w-[84px] shrink-0 flex-col items-center overflow-hidden rounded bg-[#f7edd4] px-1 py-1 text-[11px] leading-tight disabled:opacity-40" onClick={() => { sfx.tap(); setPlacing(k); setDrawer("place"); stage.current?.setPlacing(true); setNote(`Place ${k.name}`); }}>
                    <Icon pic={k.pic} level={1} />
                    <span className="mt-0.5 w-full truncate text-center">{k.name}</span>
                    <span className="w-full truncate text-center text-[#6a5428]">{comma(k.cost)} · {k.count}/{k.max}</span>
                  </button>
                ))}
              </div>
            )}
            {drawer === "place" && placing && (
              <div className="flex items-center gap-2">
                <Icon pic={placing.pic} level={1} />
                <span className="font-semibold">{placing.name}</span>
                <span>{comma(placing.cost)} {resWord(placing.res)}</span>
                <button type="button" className={btnOn} onClick={() => {
                  const h = hover.current;
                  const engine = sim.current;
                  if (!h || !engine) { setNote("Point at a free tile"); return; }
                  const res = engine.call({ op: "place", kind: placing.kind, x: h.x, z: h.z });
                  if (isSnap(res) && (res as TownSnap).ok) {
                    apply(res); sfx.place(); persist(engine); refreshCatalog(engine);
                    setPlacing(null); stage.current?.setPlacing(false); showGhost(null); setDrawer("shop"); setNote(`Placed ${placing.name}`);
                  } else setNote((res as { error?: string }).error ?? "Can't place");
                }}>Confirm</button>
                <button type="button" className={btn} onClick={() => { setPlacing(null); stage.current?.setPlacing(false); showGhost(null); setDrawer("shop"); }}>Cancel</button>
              </div>
            )}
            {drawer === "select" && info && (
              <div className="flex items-center gap-2 overflow-x-auto">
                <Icon pic={info.pic} level={info.level} />
                <span className="shrink-0 font-semibold">{info.name} {info.level}</span>
                <span className="shrink-0 text-[#6d624e]">{info.stats.map((s) => `${s.label} ${s.now}`).join(" · ")}</span>
                <button type="button" className={btn} onClick={() => setNote("Drag it to a free tile")}>Move</button>
                <button type="button" className={btnOn} onClick={() => {
                  const engine = sim.current;
                  if (!engine) return;
                  const res = engine.call({ op: "upgrade", id: info.id });
                  if (isSnap(res)) { apply(res); sfx.upgrade(); persist(engine); openInfo(engine, info.id); setNote("Upgrading"); }
                  else setNote((res as { error?: string }).error ?? (info.upgradeError || "Can't upgrade"));
                }}>Upgrade {info.upgradeCost ? `${comma(info.upgradeCost)}` : ""}</button>
                {info.action === "collect" && (
                  <button type="button" className={btn} onClick={() => {
                    const engine = sim.current;
                    if (!engine) return;
                    const res = engine.call({ op: "collect", id: info.id }) as TownSnap & { collected?: number };
                    if (isSnap(res)) { apply(res); sfx.collect(); persist(engine); openInfo(engine, info.id); setNote(res.collected ? `Collected ${comma(res.collected)}` : "Nothing waiting"); }
                  }}>Collect {info.collect ? comma(info.collect) : ""}</button>
                )}
                <button type="button" className={btn} onClick={() => { setDrawer("none"); setInfo(null); setSelected(0); stage.current?.setSelected(0); }}>Close</button>
              </div>
            )}
            {drawer === "army" && army && (
              <div>
                <div className="mb-1 text-[#6d624e]">Housing {army.used}/{army.cap}</div>
                <div className="flex gap-1 overflow-x-auto">
                  {army.troops.map((t) => (
                    <button key={t.key} type="button" disabled={!t.ok} title={t.error} className="shrink-0 rounded bg-[#f7edd4] px-2 py-1 disabled:opacity-40" onClick={() => {
                      const engine = sim.current;
                      if (!engine) return;
                      const res = engine.call({ op: "train", troop: t.key });
                      if ((res as Army).cap != null) { setArmy(res as Army); const snapNow = engine.call({ op: "snapshot" }); if (isSnap(snapNow)) apply(snapNow); persist(engine); sfx.tap(); setNote(`Training ${t.name}`); }
                      else setNote((res as { error?: string }).error ?? "Can't train");
                    }}>{t.name} {t.have} · {comma(t.cost)}</button>
                  ))}
                  <button type="button" className="shrink-0 rounded bg-[#f7edd4] px-2 py-1" onClick={() => {
                    const engine = sim.current;
                    if (!engine) return;
                    const res = engine.call({ op: "brew", spell: "thunderbolt" });
                    if ((res as Army).cap != null) { setArmy(res as Army); sfx.tap(); setNote("Brewing Thunderbolt"); persist(engine); }
                    else setNote((res as { error?: string }).error ?? "Can't brew");
                  }}>Brew bolt</button>
                </div>
                {hero && (
                  <div className="mt-2 flex items-center justify-between gap-2">
                    <span>Dragon Knight {hero.level}/{hero.cap} · Lore {hero.lore} · {hero.cost ? `${comma(hero.cost)} Lore` : ""}</span>
                    <button type="button" className={btn} title={hero.error} onClick={() => {
                      const engine = sim.current;
                      if (!engine) return;
                      const res = engine.call({ op: "level_hero" }) as { ok?: boolean; error?: string };
                      if (res.ok) { refreshArmy(engine); persist(engine); sfx.upgrade(); setNote("Hero levelled"); }
                      else setNote(res.error ?? hero.error);
                    }}>Level hero</button>
                  </div>
                )}
              </div>
            )}
            {drawer === "lab" && (
              <LabPanel onStart={(key) => {
                const engine = sim.current;
                if (!engine) return;
                const res = engine.call({ op: "research", troop: key });
                if ((res as { ok?: boolean }).ok) { sfx.upgrade(); persist(engine); setNote("Research started"); }
                else setNote((res as { error?: string }).error ?? "Can't research");
              }} />
            )}
          </div>
        )}

        {dev && (
          <div className="pointer-events-auto absolute left-2 top-14 flex flex-col gap-1 rounded-xl bg-[#f3e6c8]/95 p-2 text-[12px] shadow-md ring-1 ring-[#c9b896]">
            {FIXTURES.map((f) => (
              <button key={f.id} type="button" className={btn} onClick={() => {
                const engine = sim.current;
                const view = stage.current;
                if (!engine || !view) return;
                void openFixture(engine, view, f.url).then(() => persist(engine));
              }}>{f.label}</button>
            ))}
            <button type="button" className={btn} onClick={() => {
              const engine = sim.current;
              const view = stage.current;
              if (!engine || !view) return;
              void startReplay(engine, view, false);
            }}>Sample raid</button>
            <button type="button" className={btn} onClick={() => {
              localStorage.removeItem(SAVE_KEY);
              const engine = sim.current;
              if (!engine) return;
              const next = engine.call({ op: "fresh" });
              if (isSnap(next)) { apply(next); persist(engine); setNote("Reset"); }
            }}>Reset</button>
            <button type="button" className={btn} onClick={() => { const on = !muted; setMute(on); setMuted(on); }}>{muted ? "Unmute" : "Mute"}</button>
          </div>
        )}

        {tut != null && !raidOn && (
          <div className="pointer-events-auto absolute bottom-14 left-1/2 w-[min(360px,calc(100%-1rem))] -translate-x-1/2 rounded-2xl bg-[#f3e6c8]/95 p-3 text-[13px] shadow-lg ring-1 ring-[#c9b896]">
            <p>{["Welcome to Stonehaven. This village is yours.", "Open Build and place a building on the grass.", "Tap a Mint or Farm when a +number floats over it.", "Open Army and train troops, then Attack or Campaign.", "That's the loop. The clock keeps running."][tut]}</p>
            <div className="mt-2 flex gap-2">
              <button type="button" className={btnOn} onClick={() => { if (tut >= 4) { localStorage.setItem(TUT_KEY, "1"); setTut(null); } else setTut(tut + 1); }}> {tut >= 4 ? "Done" : "Next"}</button>
              <button type="button" className={btn} onClick={() => { localStorage.setItem(TUT_KEY, "1"); setTut(null); }}>Skip</button>
            </div>
          </div>
        )}

      </div>

      {mapOpen && (
        <CampaignMap
          camps={camps}
          pick={mapPick}
          onPick={setMapPick}
          onClose={() => setMapOpen(false)}
          onAttack={(c) => {
            const engine = sim.current;
            if (!engine) return;
            const res = engine.call({ op: "raid_camp", n: c.n });
            if (!isSnap(res)) { setNote((res as { error?: string }).error ?? "Train troops first"); return; }
            sfx.cannon();
            setMapOpen(false);
            setRaidOn(true);
            setLive(true);
            setPlaying(true);
            apply(res);
          }}
        />
      )}
    </div>
  );
}

function LabPanel({ onStart }: { onStart: (key: string) => void }) {
  return <LabRows onStart={onStart} />;
}

function LabRows({ onStart }: { onStart: (key: string) => void }) {
  const [rows, setRows] = useState<{ key: string; name: string; level: number; cost: number; time: string; next: number }[]>([]);
  const [left, setLeft] = useState("");
  return (
    <div>
      <div className="mb-1 flex items-center justify-between">
        <span>Scholar's Hall {left}</span>
        <button type="button" className="rounded-full bg-[#e7d7b4] px-2 py-0.5" onClick={() => {
          const ev = new CustomEvent("lab-refresh");
          window.dispatchEvent(ev);
        }}>Refresh</button>
      </div>
      <LabList rows={rows} setRows={setRows} setLeft={setLeft} onStart={onStart} />
    </div>
  );
}

function LabList({
  rows,
  setRows,
  setLeft,
  onStart,
}: {
  rows: { key: string; name: string; level: number; cost: number; time: string; next: number }[];
  setRows: (r: { key: string; name: string; level: number; cost: number; time: string; next: number }[]) => void;
  setLeft: (s: string) => void;
  onStart: (key: string) => void;
}) {
  useEffect(() => {
    const pull = () => {
      const sim = (window as unknown as { __stonehaven?: Sim }).__stonehaven;
      if (!sim) return;
      const lab = sim.call({ op: "lab" }) as { rows: typeof rows; left: string };
      setRows(lab.rows ?? []);
      setLeft(lab.left ?? "");
    };
    pull();
    window.addEventListener("lab-refresh", pull);
    return () => window.removeEventListener("lab-refresh", pull);
  }, [setLeft, setRows]);
  return (
    <div className="flex max-h-40 flex-col gap-1 overflow-auto">
      {rows.filter((r) => r.next > 0).slice(0, 8).map((r) => (
        <button key={r.key} type="button" className="flex justify-between rounded bg-[#f7edd4] px-2 py-1 text-left" onClick={() => onStart(r.key)}>
          <span>{r.name} {r.level}</span>
          <span>{comma(r.cost)} · {r.time}</span>
        </button>
      ))}
    </div>
  );
}
