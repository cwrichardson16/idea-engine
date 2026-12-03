// S0: replays every raid in <dir> (written by `cargo run --example worst`)
// through the referee's wasm and checks each verdict equals the native one.
// Runs under Deno (`deno run --allow-read run_wasm.mjs <wasm> <dir>`, the
// edge runtime's engine) and Node (`node run_wasm.mjs <wasm> <dir>`).
const args = globalThis.Deno ? Deno.args : process.argv.slice(2);
const [wasmPath, dir] = args;
const read = globalThis.Deno
  ? (p) => Deno.readFile(p)
  : async (p) => (await import("node:fs/promises")).readFile(p);
const host = globalThis.Deno ? `deno ${Deno.version.deno} (v8 ${Deno.version.v8})` : `node ${process.version}`;

const t0 = performance.now();
const { instance } = await WebAssembly.instantiate(await read(wasmPath), {});
const instMs = performance.now() - t0;
const { memory, alloc, dealloc, replay, out_len } = instance.exports;
const enc = new TextEncoder();
const dec = new TextDecoder();

function run(text) {
  const bytes = enc.encode(text);
  const ptr = alloc(bytes.length);
  new Uint8Array(memory.buffer, ptr, bytes.length).set(bytes);
  const out = replay(ptr, bytes.length);
  const result = dec.decode(new Uint8Array(memory.buffer, out, out_len()));
  dealloc(ptr, bytes.length);
  return result;
}

const cpu = () => (globalThis.process?.cpuUsage ? process.cpuUsage() : null);
const index = JSON.parse(dec.decode(await read(`${dir}/index.json`)));
console.log(`${host}: wasm instantiated in ${instMs.toFixed(1)} ms`);
let worst = { ms: 0, name: "" };
let bad = 0;
for (const c of index) {
  const text = dec.decode(await read(`${dir}/${c.name}.json`));
  const first = performance.now();
  const got = run(text);
  const coldMs = performance.now() - first;
  let best = Infinity;
  for (let i = 0; i < 5; i++) {
    const c0 = cpu();
    const s = performance.now();
    run(text);
    const wall = performance.now() - s;
    const c1 = cpu();
    best = Math.min(best, c0 ? ((c1.user - c0.user) + (c1.system - c0.system)) / 1000 || wall : wall);
  }
  const same = got === JSON.stringify(c.expect);
  if (!same) bad++;
  console.log(`${c.name.padEnd(28)} ${same ? "same" : "DIFFERENT"}  cold ${coldMs.toFixed(1)} ms  best ${best.toFixed(1)} ms  native ${c.native_ms.toFixed(1)} ms`);
  if (Math.max(best, coldMs) > worst.ms) worst = { ms: Math.max(best, coldMs), name: c.name };
  if (!same) console.log(`  got    ${got}\n  expect ${JSON.stringify(c.expect)}`);
}
console.log(`${host}: worst ${worst.ms.toFixed(1)} ms (${worst.name}); ${bad} verdicts differ from native`);
if (bad) (globalThis.Deno ? Deno.exit(1) : process.exit(1));
