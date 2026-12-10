// Wasm (bun or node): every case's work and time through the cdylib.
const args = globalThis.Bun ? Bun.argv.slice(2) : process.argv.slice(2);
const fs = await import("node:fs/promises");
const { instance } = await WebAssembly.instantiate(await fs.readFile(args[0]), {});
const { case: run } = instance.exports;
run(0); // warm up (the case list is built on the first call)
let worst = 0, worstI = -1, maxOk = 0n, nones = 0, perUnit = 0, n = 0;
const t = performance.now();
for (let i = 0; ; i++) {
  const t0 = performance.now();
  const r = BigInt.asUintN(64, run(i));
  const ms = performance.now() - t0;
  if (r === 0xffffffffffffffffn) break;
  n++;
  const none = (r >> 62n) & 1n;
  const w = r & ((1n << 62n) - 1n);
  if (ms > worst) { worst = ms; worstI = i; }
  if (w > 0n && Number(w) >= 1900) console.log(`wasm: case ${i} ${ms.toFixed(1)} ms, ${w} units, found ${!none}`);
  if (!none && w > maxOk) maxOk = w;
  if (none) nones++;
  if (w > 0n) perUnit = Math.max(perUnit, ms / Number(w));
}
console.log(`wasm: ${n} cases in ${(performance.now() - t).toFixed(0)} ms`);
console.log(`wasm: slowest ${worst.toFixed(1)} ms (case ${worstI}); most work for a found layout ${maxOk}; ${nones} with none; at most ${perUnit.toFixed(4)} ms per unit`);
