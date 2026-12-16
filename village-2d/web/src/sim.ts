export type Building = {
  id?: number;
  kind: string;
  name?: string;
  pic: string;
  level: number;
  x: number;
  z: number;
  size: number;
  busy?: boolean;
  collect?: number;
  hp?: number;
  maxHp?: number;
  alive?: boolean;
  hidden?: boolean;
  scores?: boolean;
};

export type Unit = {
  i: number;
  troop: string;
  x: number;
  z: number;
  hp: number;
  maxHp: number;
  dir: number;
  act: "walk" | "attack" | "dead";
  hero: boolean;
  alive: boolean;
};

export type Shot = {
  fromX: number;
  fromZ: number;
  toX: number;
  toZ: number;
  ticks: number;
  ball: boolean;
  magic: number;
  lob: boolean;
};

export type TownSnap = {
  mode: "town";
  gold: number;
  grain: number;
  gems: number;
  knowledge: number;
  keep?: number;
  builders?: number;
  buildersBusy?: number;
  grid: number;
  now: number;
  buildings: Building[];
  ok?: boolean;
  error?: string;
  id?: number;
};

export type BattleSnap = {
  mode: "battle";
  tick: number;
  steps: number;
  over: boolean;
  percent: number;
  stars: number;
  destroyed: number;
  buildingsN: number;
  gold: number;
  grain: number;
  refused: number;
  grid: number;
  buildings: Building[];
  units: Unit[];
  shots: Shot[];
  blasts: { x: number; z: number; kind: string }[];
};

export type Snap = TownSnap | BattleSnap;

export type Verdict = {
  percent: number;
  stars: number;
  destroyed: number;
  buildings: number;
  steps: number;
  refused: number;
  error?: string;
};

type Exports = {
  memory: WebAssembly.Memory;
  alloc: (n: number) => number;
  dealloc: (p: number, n: number) => void;
  call: (p: number, n: number) => number;
  out_len: () => number;
};

export type Sim = {
  call: (body: unknown) => unknown;
};

export async function loadSim(url = "/sim.wasm"): Promise<Sim> {
  const bytes = await fetch(url).then((r) => {
    if (!r.ok) throw new Error(`sim.wasm ${r.status}`);
    return r.arrayBuffer();
  });
  const module = new WebAssembly.Module(bytes);
  const imports = WebAssembly.Module.imports(module);
  if (imports.length) {
    throw new Error(`wasm imports ${imports.map((i) => i.module + "." + i.name).join(", ")}`);
  }
  const instance = await WebAssembly.instantiate(module, {});
  const e = instance.exports as Exports;
  return {
    call(body: unknown) {
      const text = JSON.stringify(body);
      const encoded = new TextEncoder().encode(text);
      const ptr = e.alloc(encoded.length);
      new Uint8Array(e.memory.buffer, ptr, encoded.length).set(encoded);
      const outPtr = e.call(ptr, encoded.length);
      const len = e.out_len();
      const raw = new Uint8Array(e.memory.buffer, outPtr, len);
      const json = new TextDecoder().decode(raw);
      e.dealloc(ptr, encoded.length);
      return JSON.parse(json);
    },
  };
}

export async function loadText(url: string): Promise<string> {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url} ${r.status}`);
  return r.text();
}
