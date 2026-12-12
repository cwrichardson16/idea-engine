import { useCallback, useEffect, useRef, useState } from "react";
import { Stage, type Ghost } from "./iso/stage";
import { atlasMeta, loadArt } from "./iso/sprites";
import { loadSim, loadText, type Sim, type Snap, type TownSnap, type Verdict } from "./sim";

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

type Drawer = "none" | "shop" | "army" | "place" | "select";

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
  const [note, setNote] = useState("Loading simulation…");
  const [fixture, setFixture] = useState<(typeof FIXTURES)[number]["id"]>("grown");
  const [placing, setPlacing] = useState<KindCard | null>(null);
  const [selected, setSelected] = useState(0);
  const [info, setInfo] = useState<Inspect | null>(null);
  const [catalog, setCatalog] = useState<KindCard[]>([]);
  const [army, setArmy] = useState<Army | null>(null);
  const [drawer, setDrawer] = useState<Drawer>("none");
  const [raidOn, setRaidOn] = useState(false);
  const [live, setLive] = useState(false);
  const [dropTroop, setDropTroop] = useState("fighter");
  const [playing, setPlaying] = useState(false);
  const [checked, setChecked] = useState<"pass" | "fail" | "">("");
  const [ready, setReady] = useState(false);
  const [result, setResult] = useState<{ percent: number; stars: number; gold: number; grain: number } | null>(null);
  const placingRef = useRef(placing);
  const selectedRef = useRef(selected);
  const snapRef = useRef(snap);
  const hover = useRef<{ x: number; z: number } | null>(null);
  const expectRef = useRef<Verdict | null>(null);
  const replayOk = useRef(false);
  const liveRef = useRef(false);
  const dropRef = useRef(dropTroop);
  placingRef.current = placing;
  selectedRef.current = selected;
  snapRef.current = snap;
  liveRef.current = live;
  dropRef.current = dropTroop;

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
          const res = s.call({ op: "deploy", troop: dropRef.current, x, z });
          if (isSnap(res)) apply(res);
          else setNote((res as { error?: string }).error ?? "Can't drop");
          return;
        }
        const place = placingRef.current;
        if (place) {
          const res = s.call({ op: "place", kind: place.kind, x, z });
          if (isSnap(res) && (res as TownSnap).ok) {
            setPlacing(null);
            view.setPlacing(false);
            showGhost(null);
            apply(res);
            setDrawer("shop");
            refreshCatalog(s);
            setNote(`Placed ${place.name}`);
          } else setNote((res as { error?: string }).error ?? "Can't place");
          return;
        }
        const hit = [...cur.buildings].reverse().find((b) => b.id && x >= b.x && x < b.x + b.size && z >= b.z && z < b.z + b.size);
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
            setPlacing(null);
            view.setPlacing(false);
            apply(res);
            setDrawer("shop");
            refreshCatalog(s);
            setNote(`Placed ${place.name}`);
          } else setNote((res as { error?: string }).error ?? "Can't place");
          return;
        }
        const id = selectedRef.current;
        if (!id) return;
        const res = s.call({ op: "move", id, x, z });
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
      const shot = new URLSearchParams(location.search).get("shot");
      if (shot === "mid" || shot === "raid") await startReplay(engine, view, shot === "mid");
      else {
        const which = shot === "keep8" ? FIXTURES[1] : FIXTURES[0];
        setFixture(which.id);
        await openFixture(engine, view, which.url);
        if (shot === "shop") {
          refreshCatalog(engine);
          setDrawer("shop");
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

  useEffect(() => {
    stage.current?.refit();
  }, [drawer, raidOn]);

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
    <div
      className="flex h-full flex-col bg-[#2c3824] font-serif text-ink"
      data-ready={ready ? "1" : "0"}
      data-verdict={checked}
      data-selected={selected}
      data-drawer={raidOn ? "raid" : drawer}
    >
      <header className="flex h-9 shrink-0 items-center gap-2 overflow-x-auto border-b border-[#c9b896] bg-parchment px-2 text-[12px]">
        <span className="shrink-0 font-semibold tracking-wide">Stonehaven</span>
        <span className="shrink-0 text-[#6a5428]">Gold {comma(town?.gold ?? battle?.gold ?? 0)}</span>
        <span className="shrink-0 text-[#3f6b48]">Grain {comma(town?.grain ?? battle?.grain ?? 0)}</span>
        <span className="shrink-0 text-[#7a4ea3]">{town ? `Gems ${comma(town.gems)}` : ""}</span>
        <span className="shrink-0">{town ? `Keep ${town.keep ?? 1}` : battle ? `${battle.percent}%  ${"★".repeat(battle.stars)}${"☆".repeat(Math.max(0, 3 - battle.stars))}` : ""}</span>
        <span className="shrink-0">
          {town
            ? (town.builders ?? 0) > 0 && (town.builders ?? 0) === (town.buildersBusy ?? 0)
              ? `Builders ${town.builders} busy`
              : `Builders ${Math.max(0, (town.builders ?? 0) - (town.buildersBusy ?? 0))}/${town.builders ?? 0}`
            : ""}
        </span>
        <span className="mx-1 h-3 w-px shrink-0 bg-[#d9c8a4]" />
        {FIXTURES.map((f) => (
          <button
            key={f.id}
            type="button"
            className={fixture === f.id && !raidOn ? btnOn : btn}
            onClick={() => {
              const engine = sim.current;
              const view = stage.current;
              if (!engine || !view) return;
              setFixture(f.id);
              void openFixture(engine, view, f.url).catch((e: unknown) => setNote(String(e)));
            }}
          >
            {f.label}
          </button>
        ))}
        <span className="min-w-0 truncate text-[#6d624e]">{note}</span>
      </header>
      <div ref={host} className="relative min-h-0 flex-1" />
      <footer className="shrink-0 border-t border-[#c9b896] bg-parchment">
        {raidOn && battle ? (
          <div className="flex items-center gap-1 overflow-x-auto px-2 py-1.5 text-[12px]">
            <span className="shrink-0 font-semibold">
              {battle.percent}% · {battle.stars}★ · loot {comma(battle.gold)}/{comma(battle.grain)}
            </span>
            {live &&
              ["fighter", "archer", "brute", "looter", "sapper", "balloon", "wizard"].map((key) => (
                <button key={key} type="button" className={dropTroop === key ? btnOn : btn} onClick={() => setDropTroop(key)}>
                  {key}
                </button>
              ))}
            <button type="button" className={btn} onClick={() => setPlaying((p) => !p)}>
              {playing ? "Pause" : "Play"}
            </button>
            <button
              type="button"
              data-action="finish"
              className={btn}
              onClick={() => {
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
                    setNote(ok ? `Final ${next.percent}% · ${next.stars}★ matches referee` : `Final mismatch`);
                  }
                  return;
                }
                const end = engine.call({ op: "end_raid" }) as TownSnap & { result?: { percent: number; stars: number; gold: number; grain: number } };
                if (isSnap(end)) {
                  apply(end);
                  setResult(end.result ?? null);
                  setRaidOn(false);
                  setLive(false);
                  setPlaying(false);
                  setDrawer("none");
                  setNote(end.result ? `Raid ended · ${end.result.percent}% · ${end.result.stars}★` : "Raid ended");
                }
              }}
            >
              {live ? "End raid" : "Finish"}
            </button>
            {checked === "pass" ? <span className="shrink-0 text-[#2f6b3a]">match</span> : checked === "fail" ? <span className="shrink-0 text-[#8d3d32]">mismatch</span> : null}
          </div>
        ) : (
          <>
            <div className="flex items-center gap-1 overflow-x-auto px-2 py-1 text-[12px]">
              <button type="button" data-action="shop" className={drawer === "shop" || drawer === "place" ? btnOn : btn} onClick={() => { setDrawer(drawer === "shop" ? "none" : "shop"); setPlacing(null); stage.current?.setPlacing(false); stage.current?.setGhost(null); }}>
                Build
              </button>
              <button type="button" data-action="army" className={drawer === "army" ? btnOn : btn} onClick={() => { if (sim.current) refreshArmy(sim.current); setDrawer(drawer === "army" ? "none" : "army"); setPlacing(null); }}>
                Army
              </button>
              <button
                type="button"
                data-action="attack"
                className={btn}
                onClick={() => {
                  const engine = sim.current;
                  if (!engine) return;
                  const res = engine.call({ op: "raid_town" });
                  if (!isSnap(res)) {
                    setNote((res as { error?: string }).error ?? "Can't raid");
                    return;
                  }
                  setRaidOn(true);
                  setLive(true);
                  setPlaying(true);
                  setDrawer("none");
                  apply(res);
                  setNote("Tap the grass outside the walls to drop");
                }}
              >
                Attack
              </button>
              <button
                type="button"
                data-action="raid"
                className={btn}
                onClick={() => {
                  const engine = sim.current;
                  const view = stage.current;
                  if (!engine || !view) return;
                  void startReplay(engine, view, false);
                }}
              >
                Sample raid
              </button>
              {result ? <span className="shrink-0">Last raid {result.percent}% · {result.stars}★</span> : null}
            </div>
            {drawer === "shop" && (
              <div className="flex gap-1 overflow-x-auto border-t border-[#ead9b4] px-2 py-1">
                {catalog.map((k) => (
                  <button
                    key={k.kind}
                    type="button"
                    title={k.ok ? `${k.count}/${k.max}` : k.error}
                    className="flex h-[78px] w-[84px] shrink-0 flex-col items-center overflow-hidden rounded bg-[#f7edd4] px-1 py-1 text-[11px] leading-tight disabled:opacity-40"
                    disabled={!k.ok}
                    onClick={() => {
                      setPlacing(k);
                      setDrawer("place");
                      stage.current?.setPlacing(true);
                      setNote(`Place ${k.name} — ${comma(k.cost)} ${resWord(k.res)}`);
                    }}
                  >
                    <Icon pic={k.pic} level={1} />
                    <span className="mt-0.5 w-full truncate text-center">{k.name}</span>
                    <span className="w-full truncate text-center text-[#6a5428]">{comma(k.cost)} · {k.count}/{k.max}</span>
                  </button>
                ))}
              </div>
            )}
            {drawer === "place" && placing && (
              <div className="flex items-center gap-2 border-t border-[#ead9b4] px-2 py-1.5 text-[12px]">
                <Icon pic={placing.pic} level={1} />
                <span className="font-semibold">{placing.name}</span>
                <span>{comma(placing.cost)} {resWord(placing.res)}</span>
                <button
                  type="button"
                  className={btnOn}
                  onClick={() => {
                    const h = hover.current;
                    const engine = sim.current;
                    if (!h || !engine) {
                      setNote("Point at a free tile");
                      return;
                    }
                    const res = engine.call({ op: "place", kind: placing.kind, x: h.x, z: h.z });
                    if (isSnap(res) && (res as TownSnap).ok) {
                      setPlacing(null);
                      stage.current?.setPlacing(false);
                      showGhost(null);
                      apply(res);
                      setDrawer("shop");
                      refreshCatalog(engine);
                      setNote(`Placed ${placing.name}`);
                    } else setNote((res as { error?: string }).error ?? "Can't place");
                  }}
                >
                  Confirm
                </button>
                <button
                  type="button"
                  className={btn}
                  onClick={() => {
                    setPlacing(null);
                    stage.current?.setPlacing(false);
                    showGhost(null);
                    setDrawer("shop");
                  }}
                >
                  Cancel
                </button>
              </div>
            )}
            {drawer === "select" && info && (
              <div className="flex items-center gap-2 overflow-x-auto border-t border-[#ead9b4] px-2 py-1.5 text-[12px]">
                <Icon pic={info.pic} level={info.level} />
                <span className="shrink-0 font-semibold">{info.name} {info.level}</span>
                <span className="shrink-0 text-[#6d624e]">{info.stats.map((s) => `${s.label} ${s.now}`).join(" · ")}</span>
                <button
                  type="button"
                  className={btn}
                  onClick={() => {
                    setNote("Drag the building to a free tile");
                    stage.current?.setSelected(info.id);
                  }}
                >
                  Move
                </button>
                <button
                  type="button"
                  className={btnOn}
                  title={info.upgradeError}
                  onClick={() => {
                    const engine = sim.current;
                    if (!engine) return;
                    const res = engine.call({ op: "upgrade", id: info.id });
                    if (isSnap(res)) {
                      apply(res);
                      openInfo(engine, info.id);
                      refreshCatalog(engine);
                      setNote(info.upgradeSecs ? `Upgrading · ${info.upgradeSecs}s` : "Upgraded");
                    } else setNote((res as { error?: string }).error ?? (info.upgradeError || "Can't upgrade"));
                  }}
                >
                  Upgrade {info.upgradeCost ? `${comma(info.upgradeCost)} ${resWord(info.upgradeRes)}` : ""}
                  {info.upgradeLeft ? ` · ${info.upgradeLeft}` : ""}
                </button>
                {info.action === "collect" && (
                  <button
                    type="button"
                    className={btn}
                    onClick={() => {
                      const engine = sim.current;
                      if (!engine) return;
                      const res = engine.call({ op: "collect", id: info.id }) as TownSnap & { collected?: number };
                      if (isSnap(res)) {
                        apply(res);
                        openInfo(engine, info.id);
                        setNote(res.collected ? `Collected ${comma(res.collected)}` : "Nothing to collect");
                      }
                    }}
                  >
                    Collect {info.collect ? comma(info.collect) : ""}
                  </button>
                )}
                <button type="button" className={btn} onClick={() => { setDrawer("none"); setInfo(null); setSelected(0); stage.current?.setSelected(0); }}>
                  Close
                </button>
              </div>
            )}
            {drawer === "army" && army && (
              <div className="border-t border-[#ead9b4] px-2 py-1 text-[12px]">
                <div className="mb-1 text-[#6d624e]">Housing {army.used}/{army.cap}{army.queue.length ? ` · ${army.queue.map((q) => `${q.name} ×${q.count} ${q.left}`).join(", ")}` : ""}</div>
                <div className="flex gap-1 overflow-x-auto">
                  {army.troops.map((t) => (
                    <button
                      key={t.key}
                      type="button"
                      title={t.ok ? `${t.secs}s` : t.error}
                      disabled={!t.ok}
                      className="shrink-0 rounded bg-[#f7edd4] px-2 py-1 disabled:opacity-40"
                      onClick={() => {
                        const engine = sim.current;
                        if (!engine) return;
                        const res = engine.call({ op: "train", troop: t.key });
                        if ((res as { cap?: number }).cap != null) {
                          setArmy(res as Army);
                          const townNow = engine.call({ op: "snapshot" });
                          if (isSnap(townNow)) apply(townNow);
                          setNote(`Training ${t.name}`);
                        } else setNote((res as { error?: string }).error ?? "Can't train");
                      }}
                    >
                      {t.name} {t.have} · {comma(t.cost)} · {t.housing} housing
                    </button>
                  ))}
                </div>
              </div>
            )}
          </>
        )}
      </footer>
    </div>
  );
}
