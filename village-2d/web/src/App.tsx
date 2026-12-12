import { useCallback, useEffect, useRef, useState } from "react";
import { Stage, type Ghost } from "./iso/stage";
import { loadSim, loadText, type BattleSnap, type Sim, type Snap, type TownSnap, type Verdict } from "./sim";

const FIXTURES = [
  { id: "grown", label: "Grown village", url: "/fixtures/grown-village.txt" },
  { id: "keep8", label: "Keep 8", url: "/fixtures/keep8-busy.txt" },
] as const;

const PLACE = [
  { kind: "wall", label: "Wall", size: 1 },
  { kind: "cannon", label: "Cannon", size: 3 },
  { kind: "goldmine", label: "Mint", size: 3 },
  { kind: "builderhut", label: "Lodge", size: 2 },
] as const;

function comma(n: number): string {
  return Math.floor(n).toLocaleString("en-US");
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
  const [placing, setPlacing] = useState<(typeof PLACE)[number] | null>(null);
  const [selected, setSelected] = useState(0);
  const [raidOn, setRaidOn] = useState(false);
  const [playing, setPlaying] = useState(false);
  const [checked, setChecked] = useState<"pass" | "fail" | "">("");
  const [ready, setReady] = useState(false);
  const placingRef = useRef(placing);
  const selectedRef = useRef(selected);
  const snapRef = useRef(snap);
  const expectRef = useRef<Verdict | null>(null);
  const replayOk = useRef(false);
  placingRef.current = placing;
  selectedRef.current = selected;
  snapRef.current = snap;

  const apply = useCallback((next: Snap) => {
    setSnap(next);
    snapRef.current = next;
    stage.current?.setSnapshot(next);
    if (next.mode === "town" && next.error) setNote(next.error);
    if (next.mode === "town" && next.ok) setNote(next.id ? `Placed #${next.id}` : "Placed");
  }, []);

  const showGhost = useCallback((g: Ghost) => stage.current?.setGhost(g), []);

  useEffect(() => {
    const el = host.current;
    if (!el) return;
    let dead = false;
    const view = new Stage({
      onTap: (x, z) => {
        const s = sim.current;
        const cur = snapRef.current;
        if (!s || !cur || cur.mode !== "town") return;
        const place = placingRef.current;
        if (place) {
          const res = s.call({ op: "place", kind: place.kind, x, z }) as TownSnap;
          if (res.ok) {
            setPlacing(null);
            stage.current?.setPlacing(false);
            showGhost(null);
            apply(res);
          } else setNote(res.error ?? "Can't place");
          return;
        }
        const hit = [...cur.buildings].reverse().find((b) => x >= b.x && x < b.x + b.size && z >= b.z && z < b.z + b.size);
        const id = hit?.id ?? 0;
        setSelected(id);
        selectedRef.current = id;
        stage.current?.setSelected(id);
        setNote(hit ? `${hit.kind} #${hit.id} at ${hit.x},${hit.z}` : "Empty ground");
      },
      onHover: (x, z) => {
        const s = sim.current;
        const place = placingRef.current;
        const id = selectedRef.current;
        if (!s) return;
        if (place) {
          const res = s.call({ op: "can_place", kind: place.kind, x, z }) as { ok: boolean; error?: string };
          showGhost({ kind: place.kind, size: place.size, x, z, ok: !!res.ok });
          if (!res.ok && res.error) setNote(res.error);
          return;
        }
        if (id) {
          const res = s.call({ op: "can_move", id, x, z }) as { ok: boolean; error?: string };
          const b = (snapRef.current as TownSnap | null)?.buildings.find((n) => n.id === id);
          if (b) showGhost({ kind: b.kind, size: b.size, x, z, ok: !!res.ok });
          if (!res.ok && res.error) setNote(res.error);
        }
      },
      onDrop: (x, z) => {
        const s = sim.current;
        if (!s) return;
        const place = placingRef.current;
        if (place) {
          const res = s.call({ op: "place", kind: place.kind, x, z }) as TownSnap;
          showGhost(null);
          if (res.ok) {
            setPlacing(null);
            stage.current?.setPlacing(false);
            apply(res);
          } else setNote(res.error ?? "Can't place");
          return;
        }
        const id = selectedRef.current;
        if (!id) return;
        const res = s.call({ op: "move", id, x, z }) as TownSnap;
        showGhost(null);
        if (res.mode === "town") apply(res);
        setNote(res.ok ? `Moved #${id}` : res.error ?? "Can't move");
      },
    });
    stage.current = view;
    const boot = async () => {
      await view.mount(el);
      if (dead) return;
      const engine = await loadSim();
      if (dead) return;
      sim.current = engine;
      const params = new URLSearchParams(location.search);
      const shot = params.get("shot");
      if (shot === "mid" || shot === "raid") {
        await startRaid(engine, view, shot === "mid");
      } else {
        const which = shot === "keep8" ? FIXTURES[1] : FIXTURES[0];
        setFixture(which.id);
        await openFixture(engine, view, which.url);
      }
      if (!dead) setReady(true);
    };
    void boot().catch((e: unknown) => setNote(e instanceof Error ? e.message : String(e)));
    const onResize = () => view.resize();
    window.addEventListener("resize", onResize);
    return () => {
      dead = true;
      window.removeEventListener("resize", onResize);
      view.destroy();
    };
    // startRaid/openFixture are stable enough for mount-only boot.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [apply, showGhost]);

  async function openFixture(engine: Sim, view: Stage, url: string) {
    setRaidOn(false);
    setPlaying(false);
    setChecked("");
    setPlacing(null);
    setSelected(0);
    view.setPlacing(false);
    view.setSelected(0);
    view.setGhost(null);
    const text = await loadText(url);
    const next = engine.call({ op: "load", text }) as Snap;
    if ("error" in next && (next as { error?: string }).error && (next as Snap).mode !== "town") {
      throw new Error(String((next as { error?: string }).error));
    }
    apply(next);
    setNote(url.includes("keep8") ? "Keep 8, busy" : "Grown village");
  }

  async function startRaid(engine: Sim, view: Stage, jumpMid: boolean) {
    const raidText = await loadText("/fixtures/raid.json");
    const expectText = (await loadText("/fixtures/raid.expect.json")).trim();
    const raid = JSON.parse(raidText) as unknown;
    const expected = JSON.parse(expectText) as Verdict;
    const got = engine.call({ op: "replay", raid }) as Verdict;
    expectRef.current = expected;
    const replayMatch = sameVerdict(got, expected) && JSON.stringify(got) === JSON.stringify(expected);
    replayOk.current = replayMatch;
    setChecked(replayMatch ? "pass" : "fail");
    const frame = engine.call({ op: "battle", raid }) as BattleSnap;
    setRaidOn(true);
    setPlacing(null);
    view.setPlacing(false);
    view.setGhost(null);
    if (jumpMid) {
      const mid = engine.call({ op: "step", n: 520 }) as BattleSnap;
      apply(mid);
      setPlaying(false);
      setNote(`Mid-raid · referee ${expected.percent}% · ${expected.stars}★`);
    } else {
      apply(frame);
      setPlaying(true);
      setNote("Raid replay");
    }
  }

  useEffect(() => {
    if (!playing) return;
    let id = 0;
    const tick = () => {
      const engine = sim.current;
      const cur = snapRef.current;
      if (!engine || !cur || cur.mode !== "battle" || cur.over) {
        setPlaying(false);
        const expected = expectRef.current;
        if (cur && cur.mode === "battle" && cur.over && expected) {
          const ok = cur.percent === expected.percent && cur.stars === expected.stars && replayOk.current;
          setChecked(ok ? "pass" : "fail");
          setNote(ok ? `Raid over · ${cur.percent}% · ${cur.stars}★ matches referee` : `Mismatch · got ${cur.percent}% ${cur.stars}★`);
        }
        return;
      }
      const next = engine.call({ op: "step", n: cur.units.length ? 2 : 8 }) as BattleSnap;
      apply(next);
      id = requestAnimationFrame(tick);
    };
    id = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(id);
  }, [playing, apply]);

  const town = snap?.mode === "town" ? snap : null;
  const battle = snap?.mode === "battle" ? snap : null;

  return (
    <div className="flex h-full flex-col bg-moss font-serif text-ink" data-ready={ready ? "1" : "0"} data-verdict={checked} data-selected={selected}>
      <header className="flex h-11 shrink-0 items-center gap-2 overflow-x-auto border-b border-[#c9b896] bg-parchment px-2 text-[13px]">
        <span className="shrink-0 font-semibold tracking-wide">Stonehaven</span>
        <span className="shrink-0 text-[#6a5428]">{town ? `Gold ${comma(town.gold)}` : battle ? `Loot ${comma(battle.gold)}` : ""}</span>
        <span className="shrink-0 text-[#3f6b48]">{town ? `Grain ${comma(town.grain)}` : battle ? `Grain ${comma(battle.grain)}` : ""}</span>
        <span className="shrink-0 text-[#7a4ea3]">{town ? `Gems ${comma(town.gems)}` : ""}</span>
        <span className="mx-1 h-4 w-px shrink-0 bg-[#d9c8a4]" />
        {FIXTURES.map((f) => (
          <button
            key={f.id}
            type="button"
            className={`shrink-0 rounded-full px-2 py-0.5 ${fixture === f.id && !raidOn ? "bg-fern text-parchment" : "bg-[#e7d7b4]"}`}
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
        <button
          type="button"
          data-action="raid"
          className={`shrink-0 rounded-full px-2 py-0.5 ${raidOn ? "bg-[#8d3d32] text-parchment" : "bg-[#e7d7b4]"}`}
          onClick={() => {
            const engine = sim.current;
            const view = stage.current;
            if (!engine || !view) return;
            if (raidOn) {
              const grown = FIXTURES[0];
              setFixture(grown.id);
              void openFixture(engine, view, grown.url);
              return;
            }
            void startRaid(engine, view, false);
          }}
        >
          {raidOn ? "Leave raid" : "Raid replay"}
        </button>
        {raidOn && (
          <>
            <button type="button" className="shrink-0 rounded-full bg-[#e7d7b4] px-2 py-0.5" onClick={() => setPlaying((p) => !p)}>
              {playing ? "Pause" : "Play"}
            </button>
            <button
              type="button"
              data-action="finish"
              className="shrink-0 rounded-full bg-[#e7d7b4] px-2 py-0.5"
              onClick={() => {
                const engine = sim.current;
                const next = engine?.call({ op: "step", n: 8000 }) as BattleSnap | undefined;
                if (!next || next.mode !== "battle") return;
                apply(next);
                setPlaying(false);
                const expected = expectRef.current;
                if (expected) {
                  const ok = next.percent === expected.percent && next.stars === expected.stars && replayOk.current;
                  setChecked(ok ? "pass" : "fail");
                  setNote(
                    ok
                      ? `Final ${next.percent}% · ${next.stars}★ matches referee`
                      : `Final ${next.percent}% ${next.stars}★ ≠ referee ${expected.percent}% ${expected.stars}★`,
                  );
                }
              }}
            >
              Finish
            </button>
            <span className="shrink-0">
              {battle ? `${battle.percent}% · ${"★".repeat(battle.stars)}${"☆".repeat(Math.max(0, 3 - battle.stars))}` : ""}
              {checked === "pass" ? " · match" : checked === "fail" ? " · mismatch" : ""}
            </span>
          </>
        )}
        {!raidOn &&
          PLACE.map((p) => (
            <button
              key={p.kind}
              type="button"
              className={`shrink-0 rounded-full px-2 py-0.5 ${placing?.kind === p.kind ? "bg-fern text-parchment" : "bg-[#e7d7b4]"}`}
              onClick={() => {
                const on = placing?.kind === p.kind ? null : p;
                setPlacing(on);
                stage.current?.setPlacing(!!on);
                stage.current?.setGhost(null);
                setNote(on ? `Drag to place ${on.label}` : "Placement off");
              }}
            >
              {p.label}
            </button>
          ))}
        <span className="min-w-0 truncate text-[#6d624e]">{note}</span>
      </header>
      <div ref={host} className="relative min-h-0 flex-1" />
    </div>
  );
}
