// raid-check's core (no network, so tests drive it): the end of a PvP raid
// replayed by the referee (MULTIPLAYER-SPEC section 3, slice S5; owner D7/D8).
//  1. raid_referee_input(raid, attacker, result): the plan, levels and legal
//     drops to replay, or the final answer (a repeat, a void raid, not yours);
//  2. the referee (village/referee as wasm) replays them;
//  3. finish_raid_referee(raid, attacker, result, verdict) scores the raid by
//     the verdict (or, when the replay failed, by the client's result under
//     the loot caps, flagged no_referee).
import { WASM_BASE64 } from "./referee_wasm.ts";

export type Json = Record<string, unknown>;
export type Deps = {
  input: (raid: string, attacker: string, result: Json) => Promise<Json>;
  finish: (raid: string, attacker: string, result: Json, verdict: Json | null) => Promise<Json>;
  replay: (input: string) => string;
};

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const MAX_BODY = 200_000;

/// Checks the request body: `{raid, result}`. Returns null when it's bad.
export function parseBody(text: string): { raid: string; result: Json } | null {
  if (text.length > MAX_BODY) return null;
  let b: unknown;
  try {
    b = JSON.parse(text);
  } catch {
    return null;
  }
  if (typeof b !== "object" || b === null) return null;
  const { raid, result } = b as Json;
  if (typeof raid !== "string" || !UUID.test(raid)) return null;
  if (typeof result !== "object" || result === null || Array.isArray(result)) return null;
  return { raid, result: result as Json };
}

/// The whole check for one signed-in attacker.
export async function check(deps: Deps, attacker: string, raid: string, result: Json): Promise<Json> {
  const step = await deps.input(raid, attacker, result);
  if (step.final) return step.final as Json;
  let verdict: Json | null = null;
  try {
    const out = JSON.parse(deps.replay(JSON.stringify(step.input)));
    verdict = out && typeof out === "object" && !Array.isArray(out) ? out : { error: "bad verdict" };
  } catch (e) {
    verdict = { error: String(e) };
  }
  return await deps.finish(raid, attacker, result, verdict);
}

/// The referee: the wasm's `replay` door (JSON in, JSON out).
export function loadReferee(base64 = WASM_BASE64): (input: string) => string {
  const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
  const { exports } = new WebAssembly.Instance(new WebAssembly.Module(bytes), {});
  const { memory, alloc, dealloc, replay, out_len } = exports as unknown as {
    memory: WebAssembly.Memory;
    alloc: (n: number) => number;
    dealloc: (p: number, n: number) => void;
    replay: (p: number, n: number) => number;
    out_len: () => number;
  };
  const enc = new TextEncoder();
  const dec = new TextDecoder();
  return (text: string) => {
    const b = enc.encode(text);
    const p = alloc(b.length);
    new Uint8Array(memory.buffer, p, b.length).set(b);
    const out = replay(p, b.length);
    const s = dec.decode(new Uint8Array(memory.buffer, out, out_len()));
    dealloc(p, b.length);
    return s;
  };
}
