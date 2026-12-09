// Onboarding B: plays the whole guided tour as a brand-new player, the way a person would (one
// tap per prompt, troops dropped on the arrow's grass, the Barracks tapped in the world), and
// records it as a video.
//   bun tools/tour-video.mjs [dist] [--size 844x390] [--out artifacts/onboardB/tour-844.webm] [--until 3.3]
// `--until 3.3` stops once the live defence (onboarding C, beat 3.2) is over and prints when it began.
// Serves a built dist (a dev web-dist: it never names production) on 127.0.0.1, in headless
// Chrome with every other host blocked; the game's server is answered here by stubs.
// Prints each step as it goes, the Crowns at the end, and exits 1 if the tour stalls.
import { createServer } from "node:http";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const village = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const flag = (n) => { const i = args.indexOf(n); return i >= 0 ? args.splice(i, 2)[1] : undefined; };
const [W, H] = (flag("--size") ?? "844x390").split("x").map(Number);
const OUT = resolve(flag("--out") ?? join(village, `artifacts/onboardB/tour-${W}.webm`));
const UNTIL = flag("--until");
const DIST = resolve(args[0] ?? join(village, "target/web-dist"));
if (!existsSync(join(DIST, "index.html"))) { console.error(`tour-video: no index.html in ${DIST}`); process.exit(2); }
if (readFileSync(join(DIST, "index.html"), "utf8").includes("lqcecndhhmbifrxbexne")) { console.error("tour-video: a production build; use a dev web-dist"); process.exit(2); }

const pw = [join(village, ".exact/checkout/node_modules/playwright-core/index.mjs"), join(homedir(), "Projects/exact/node_modules/playwright-core/index.mjs")].find(existsSync);
const { chromium } = await import(pw);
function browserPath() {
  const chrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
  if (existsSync(chrome)) return chrome;
  const cache = join(homedir(), "Library/Caches/ms-playwright");
  const dirs = existsSync(cache) ? readdirSync(cache).filter(d => /^chromium-\d+$/.test(d)).sort().reverse() : [];
  for (const d of dirs) for (const p of ["chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing", "chrome-mac/Chromium.app/Contents/MacOS/Chromium", "chrome-linux/chrome"]) if (existsSync(join(cache, d, p))) return join(cache, d, p);
  return undefined;
}

const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json", ".png": "image/png", ".ttf": "font/ttf", ".css": "text/css", ".svg": "image/svg+xml", ".ogg": "audio/ogg", ".mp3": "audio/mpeg" };
const server = createServer((req, res) => {
  let p = decodeURIComponent(new URL(req.url, "http://x").pathname);
  if (p.endsWith("/")) p += "index.html";
  const f = join(DIST, p);
  if (!f.startsWith(DIST) || !existsSync(f) || statSync(f).isDirectory()) { res.writeHead(404); return res.end(); }
  res.writeHead(200, { "content-type": TYPES[extname(f)] ?? "application/octet-stream" });
  res.end(readFileSync(f));
});
await new Promise(r => server.listen(0, "127.0.0.1", r));
const ORIGIN = `http://127.0.0.1:${server.address().port}/`;
const stub = (path) => path.startsWith("/functions/v1/join") ? { email: "page@players.grandrounds.invalid", password: "pw" }
  : path.startsWith("/auth/v1/token") ? { access_token: "TOKEN" }
  : path.includes("/rpc/get_state") ? { save: null, events: [] }
  : path.includes("/rpc/put_save") ? { ok: true, version: 1 }
  : { ok: true };

const vidDir = join(dirname(OUT), `.video-${W}`);
rmSync(vidDir, { recursive: true, force: true });
mkdirSync(vidDir, { recursive: true });
const browser = await chromium.launch({ executablePath: browserPath(), headless: true, args: ["--enable-unsafe-webgpu", "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1"] });
const context = await browser.newContext({ viewport: { width: W, height: H }, deviceScaleFactor: 1, recordVideo: { dir: vidDir, size: { width: W, height: H } } });
const page = await context.newPage();
await page.route("**/*", async r => {
  const u = new URL(r.request().url());
  if (u.hostname === "127.0.0.1") return r.continue();
  if (u.hostname === "stonehaven.invalid") {
    if (r.request().method() === "OPTIONS") return r.fulfill({ status: 204, headers: { "access-control-allow-origin": "*", "access-control-allow-headers": "*", "access-control-allow-methods": "*" } });
    return r.fulfill({ status: 200, headers: { "access-control-allow-origin": "*", "content-type": "application/json" }, body: JSON.stringify(stub(u.pathname)) });
  }
  return r.abort();
});

const step = () => page.evaluate(() => JSON.parse(localStorage.getItem("exact.state.tutStep") ?? '""'));
const sel = (t) => `[data-testid="${t}"]`;
let failed = false;
async function tap(t, pause = 1100, timeout = 20000) {
  await page.click(sel(t), { timeout, force: true });
  await page.waitForTimeout(pause);
  console.log(`tapped ${t} -> step ${await step()}`);
}
const savedVillage = () => page.evaluate(() => JSON.parse(localStorage.getItem("exact.state.village") ?? '""').replace(/@\d+$/, ""));
async function tapRing(pause = 350) {
  const b = await page.locator(sel("tut-ring")).boundingBox({ timeout: 10000 });
  console.log(`ring ${W} ${Math.round(b.x + b.width / 2)} ${Math.round(b.y + b.height / 2)} at ${await step()}`);
  await page.mouse.click(b.x + b.width / 2, b.y + b.height / 2);
  await page.waitForTimeout(pause);
}
// A Finish prompt: tapped while it is up (a short job may end first: the tour then moves on by
// itself, without spending, and this says so).
async function finish() {
  try { await tap("finish-confirm", 2000, 4000); } catch { console.log(`finish went stale -> step ${await step()}`); }
}
async function waitStep(s, ms = 20000) {
  const end = Date.now() + ms;
  while (Date.now() < end) { if ((await step()) === s) return; await page.waitForTimeout(200); }
  throw new Error(`stalled: wanted step ${s}, at ${await step()}`);
}

const t0 = Date.now();
try {
  await page.goto(ORIGIN);
  await page.click(sel("play"), { timeout: 120000 });
  await page.waitForSelector(sel("tut-pill"), { timeout: 60000 });
  await page.waitForTimeout(1800);
  await tap("tut-pill", 2200);                // 1.1 Thieves?
  await tap("tut-pill", 1600);                // 1.2 Not today!
  const build = async (kind) => {
    await tap("shop-open", 1400);
    await tap(`buy-${kind}`, 1500);
    await tap("place", 700);
  };
  await build("cannon");
  await finish();          // 2.4
  console.log(`defence starts at ${((Date.now() - t0) / 1000).toFixed(1)} s into the video`);
  await tap("tut-pill", 500);                 // 3.1 → the live defence (C1)
  await waitStep("3.3", 30000);
  console.log(`defence over at ${((Date.now() - t0) / 1000).toFixed(1)} s`);
  await page.waitForTimeout(1500);
  if (UNTIL === "3.3") throw Object.assign(new Error("stopped at 3.3 (--until)"), { until: true });
  await tap("tut-pill", 1400);                // 3.3 What now?
  await build("goldstorage");
  await finish();          // 4.4
  await tap("tut-pill", 2500);                // 5.1 Attack!
  await waitStep("5.2");
  for (let i = 0; i < 14 && (await page.locator(sel("tut-ring")).count()) > 0; i++) await tapRing(450);
  await page.waitForSelector(sel("home"), { timeout: 90000 });
  await page.waitForTimeout(2500);
  await tap("home", 2500);                    // 5.4 Return home
  await build("builderhut");                  // 6.x (no wait)
  await page.waitForTimeout(800);
  await build("elixirstorage");
  await finish();          // 7.4
  await tap("tut-pill", 1400);                // 8.1 We'll be ready.
  await build("barracks");
  await finish();          // 8.5
  await build("armycamp");
  await finish();          // 9.4
  await waitStep("10.1");
  await page.waitForTimeout(1200);
  await tapRing(1500);                        // 10.1 the Barracks
  await waitStep("10.2");
  console.log(`village10 ${await savedVillage()}`);
  for (let i = 0; i < 5; i++) { await page.click(sel("tut-train"), { timeout: 10000, force: true }); await page.waitForTimeout(450); }
  await waitStep("10.3");
  await page.waitForTimeout(1200);
  await tap("train-finish-confirm", 2000);    // 10.3
  await waitStep("11.1");
  console.log(`village11 ${await savedVillage()}`);
  await tap("study", 2000);                   // 11.1
  await tap("tut-pill", 2500);                // 11.2 Later
  await tap("tut-pill", 3500);                // 12.1 Let's go!
  console.log(`done: step ${await step()}, crowns ${await page.locator(sel("hud-gems")).innerText().catch(() => "?")}`);
} catch (e) {
  failed = !e.until;
  console.log(`tour-video: ${e.message}`);
  await page.screenshot({ path: join(dirname(OUT), `tour-${W}-stalled.png`) }).catch(() => {});
}
const video = page.video();
await context.close();
copyFileSync(await video.path(), OUT);
rmSync(vidDir, { recursive: true, force: true });
await browser.close();
server.close();
console.log(`tour-video: ${OUT}`);
process.exit(failed ? 1 : 0);
