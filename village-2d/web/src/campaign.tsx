import { useEffect } from "react";

export type Camp = {
  n: number;
  name: string;
  region: string;
  keep: number;
  gold: number;
  grain: number;
  stars: number;
  x: number;
};

/** The first camp, any already starred, or the one after a starred camp. */
export function campOpen(camps: Camp[], i: number): boolean {
  if (i <= 0) return true;
  return (camps[i]?.stars ?? 0) > 0 || (camps[i - 1]?.stars ?? 0) > 0;
}

/** Screenshot-only: paint a few early camps as already won so the map shows stars and locks. */
export function seedCampaignStars(text: string): string {
  const parts = text.split("#");
  if (parts.length < 5) return text;
  const stars = parts[3].split(",");
  if (stars.length < 42) return text;
  const demo = [3, 3, 2, 3, 1, 0];
  for (let i = 0; i < demo.length; i++) stars[i] = String(demo[i]);
  parts[3] = stars.join(",");
  return parts.join("#");
}

export function Stars({ n, of = 3, size = 12 }: { n: number; of?: number; size?: number }) {
  return (
    <span className="inline-flex items-center gap-px" aria-label={`${n} of ${of} stars`}>
      {Array.from({ length: of }, (_, i) => {
        const on = i < n;
        return (
          <svg key={i} width={size} height={size} viewBox="0 0 12 12" aria-hidden>
            <path
              d="M6 .7 7.45 4.35 11.4 4.7 8.45 7.25 9.35 11.1 6 9.15 2.65 11.1 3.55 7.25.6 4.7l3.95-.35Z"
              fill={on ? "#e2b340" : "none"}
              stroke={on ? "#8a6414" : "#7c6b4a"}
              strokeWidth="0.9"
              strokeLinejoin="round"
            />
          </svg>
        );
      })}
    </span>
  );
}

function Lock() {
  return (
    <svg width="11" height="11" viewBox="0 0 12 12" aria-hidden>
      <rect x="2.2" y="5.2" width="7.6" height="5.4" rx="1" fill="#6d624e" />
      <path d="M3.6 5.3V3.7a2.4 2.4 0 0 1 4.8 0v1.6" fill="none" stroke="#6d624e" strokeWidth="1.2" />
    </svg>
  );
}

export function CampaignMap({
  camps,
  pick,
  onPick,
  onClose,
  onAttack,
}: {
  camps: Camp[];
  pick: number | null;
  onPick: (n: number) => void;
  onClose: () => void;
  onAttack: (camp: Camp) => void;
}) {
  const row = 72;
  const top = 28;
  const height = top + camps.length * row + 150;
  const chosen = pick == null ? null : camps.find((c) => c.n === pick) ?? null;
  const chosenOpen = chosen ? campOpen(camps, chosen.n) : false;
  useEffect(() => {
    if (pick == null) return;
    document.querySelector(`[data-camp="${pick}"]`)?.scrollIntoView({ block: "center" });
  }, [pick, camps.length]);

  return (
    <div className="absolute inset-0 z-20 flex flex-col" data-screen="campaign">
      <div
        className="relative min-h-0 flex-1 overflow-auto"
        style={{
          backgroundColor: "#c9d898",
          backgroundImage:
            "linear-gradient(90deg, rgba(219,231,173,0.9) 50%, transparent 50%), linear-gradient(rgba(219,231,173,0.9) 50%, transparent 50%)",
          backgroundSize: "22px 12px",
        }}
      >
        <svg className="pointer-events-none absolute right-0 top-0 h-full w-[22%]" viewBox="0 0 80 800" preserveAspectRatio="none" aria-hidden>
          <path d="M30 0 C55 40 10 80 40 130 C70 180 8 230 36 290 C64 350 12 410 42 480 C68 540 6 600 34 670 C58 730 18 770 40 800 L80 800 L80 0 Z" fill="#7eb8d2" />
          <path d="M38 0 C60 50 18 90 44 150 C66 200 16 250 40 320 C62 380 14 440 38 510 C60 570 20 630 42 700 C58 750 24 780 40 800" fill="none" stroke="#d7e2a4" strokeWidth="6" />
        </svg>
        {[[8, 40], [18, 160], [6, 280], [14, 420], [9, 560], [16, 700], [78, 90], [70, 240], [84, 400], [74, 620]].map(([x, y]) => (
          <span
            key={`${x}-${y}`}
            className="pointer-events-none absolute h-4 w-4 rounded-full"
            style={{ left: `${x}%`, top: y, background: "radial-gradient(circle at 40% 35%, #7da85a, #3f6b32 70%)", boxShadow: "0 2px 0 #2c4a22" }}
          />
        ))}
        <div className="relative mx-auto w-full max-w-3xl" style={{ height }}>
          <svg className="absolute inset-0 h-full w-full" viewBox={`0 0 1000 ${height}`} preserveAspectRatio="none" aria-hidden>
            <polyline
              fill="none"
              stroke="#c4a06a"
              strokeWidth="10"
              strokeLinejoin="round"
              strokeLinecap="round"
              points={camps.map((c) => `${c.x * 10},${top + c.n * row + 22}`).join(" ")}
            />
          </svg>
          {camps.map((c, i) => {
            const open = campOpen(camps, i);
            const head = i === 0 || camps[i - 1].region !== c.region;
            return (
              <div key={c.n}>
                {head ? (
                  <div
                    className="absolute -translate-x-1/2 rounded-full bg-[#f3e6c8]/95 px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wide text-[#5c5140] shadow-sm ring-1 ring-[#c9b896]"
                    style={{ left: `${Math.min(78, Math.max(22, c.x))}%`, top: top + c.n * row - 16 }}
                  >
                    {c.region}
                  </div>
                ) : null}
                <button
                  type="button"
                  data-camp={c.n}
                  className="absolute flex -translate-x-1/2 -translate-y-1/2 flex-col items-center"
                  style={{ left: `${c.x}%`, top: top + c.n * row + 22 }}
                  onClick={() => onPick(c.n)}
                >
                  <span
                    className={`flex h-8 w-8 items-center justify-center rounded-full text-[12px] font-semibold shadow ring-2 ${
                      pick === c.n ? "ring-[#8a6414]" : "ring-[#efe2c4]"
                    } ${open ? "bg-[#f7edd4] text-[#3a3224]" : "bg-[#d5d0c4] text-[#6d624e]"}`}
                  >
                    {open ? c.n + 1 : <Lock />}
                  </span>
                  <span className="mt-0.5 max-w-[108px] truncate text-center text-[11px] font-semibold text-[#2c3824] [text-shadow:0_1px_0_#e7f0c4]">
                    {c.name}
                  </span>
                  <Stars n={open ? c.stars : 0} />
                </button>
              </div>
            );
          })}
        </div>
      </div>
      <div className="pointer-events-none absolute inset-x-0 top-0 flex items-center justify-between p-2">
        <h2 className="pointer-events-auto rounded-full bg-[#f3e6c8]/95 px-3 py-1 text-sm font-semibold shadow ring-1 ring-[#c9b896]">Campaign</h2>
        <button type="button" className="pointer-events-auto rounded-full bg-[#f3e6c8]/95 px-3 py-1 text-[12px] shadow ring-1 ring-[#c9b896]" onClick={onClose}>
          Close
        </button>
      </div>
      {chosen ? (
        <div className="pointer-events-auto absolute bottom-2 left-1/2 w-[min(340px,calc(100%-1rem))] -translate-x-1/2 rounded-2xl bg-[#f7edd4] p-3 text-[13px] shadow-lg ring-1 ring-[#c9b896]" data-camp-card={chosen.n}>
          <div className="flex items-start justify-between gap-2">
            <div>
              <div className="text-[10px] font-semibold uppercase tracking-wide text-[#6d624e]">{chosen.region}</div>
              <div className="font-semibold">{chosen.name}</div>
              <div className="text-[12px] text-[#5c5140]">Keep {chosen.keep}</div>
            </div>
            <Stars n={chosenOpen ? chosen.stars : 0} size={14} />
          </div>
          <div className="mt-1 flex gap-3 text-[12px]">
            <span className="text-[#6a5428]">Gold {chosen.gold.toLocaleString("en-US")}</span>
            <span className="text-[#3f6b48]">Grain {chosen.grain.toLocaleString("en-US")}</span>
          </div>
          {chosenOpen ? (
            <button type="button" className="mt-2 rounded-full bg-[#3f6b48] px-3 py-1 text-[12px] text-[#f3e6c8]" onClick={() => onAttack(chosen)}>
              Attack
            </button>
          ) : (
            <p className="mt-2 text-[12px] text-[#6d624e]">Locked until the camp before it falls.</p>
          )}
        </div>
      ) : null}
    </div>
  );
}
