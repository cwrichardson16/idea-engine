// Stonehaven's home-screen overlap check (QA wave 4, owner's priority item B).
//   bun tools/overlap-check.mjs <dist> [--out <dir>] [--only <state>]
// Serves a built dist (a dev web-dist or a release dist) on 127.0.0.1, opens it in headless Chrome
// with every other host blocked (the game's server is answered here by stubs, or refused for the
// offline state: production is never contacted), plays each home-screen STATE at 667x375, 844x390,
// 1100x700 and 1440x900, and for every visible button and text label checks that:
//   - no two intersect (beyond ALLOW, each entry explained),
//   - none extends off screen,
//   - no text is under 11 px as drawn (font size times any scale).
//   - on the raid's troop bar and the Train Army window (noClip), no label is cut off.
// Something under an open window (a full-screen dim, a panel) counts as hidden, not as an overlap.
// It writes <out>/<state>-<w>.png and <out>/report.json, prints each problem, and exits 1 on any:
// tools/release-build.sh runs it on the release dist, so a collision fails the build.
// To add a state: one entry in STATES (what's kept, what the server says, the taps after Play).
import { createServer } from "node:http";
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const village = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const flag = (n) => { const i = args.indexOf(n); return i >= 0 ? args.splice(i, 2)[1] : undefined; };
const OUT = resolve(flag("--out") ?? join(village, "target/overlap"));
const ONLY = flag("--only");
const DIST = resolve(args[0] ?? join(village, "target/web-dist"));
if (!existsSync(join(DIST, "index.html"))) { console.error(`overlap-check: no index.html in ${DIST}`); process.exit(2); }
mkdirSync(OUT, { recursive: true });

const pw = [join(village, ".exact/checkout/node_modules/playwright-core/index.mjs"), join(homedir(), "Projects/exact/node_modules/playwright-core/index.mjs")].find(existsSync);
const { chromium } = await import(pw);
// A real Chrome if there is one, else Playwright's Chromium (the mini has only that).
// OVERLAP_BROWSER overrides (the Meridian mini has a Chrome that cannot start over ssh).
function browserPath() {
  if (process.env.OVERLAP_BROWSER && existsSync(process.env.OVERLAP_BROWSER)) return process.env.OVERLAP_BROWSER;
  const chrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
  if (existsSync(chrome)) return chrome;
  const cache = join(homedir(), "Library/Caches/ms-playwright");
  const dirs = existsSync(cache) ? readdirSync(cache).filter(d => /^chromium-\d+$/.test(d)).sort().reverse() : [];
  for (const d of dirs) for (const p of ["chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing", "chrome-mac/Chromium.app/Contents/MacOS/Chromium", "chrome-linux/chrome"]) if (existsSync(join(cache, d, p))) return join(cache, d, p);
  return undefined;
}

// ---- The states. `kept`: localStorage before Play (the page's persisted state). `server`:
// "ok" (a fresh account), "offline" (every call refused), or extra get_state events. `after`: taps.
const KEEP5 = "v2|5000|3000,90000,500,0,12;1,0,5,20,20,0,0,0,0;9,1,6,16,14,0,0,0,0;10,1,6,24,26,0,0,0,0;11,2,6,10,14,0,0,0,0;2,6,7,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0;7,18,1,14,24,0,0,0,0;8,15,3,2,2,0,0,0,0#0,0,0,0,0,0,4,0##3,3,3,3,3,3,3,3,3,3,3,3,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#17,0###1,1,1,1,1,1,1#0;0;;1";
const KEEP8 = readFileSync(join(village, "tools/fixtures/keep8-busy.txt"), "utf8").trim();
const now = () => Date.now();
// Onboarding B: villages kept mid-tour (from the tour's page test): all nine builds done, no
// troops yet (TOUR10); and five Footmen trained (TOUR11).
const TOUR10 = readFileSync(join(village, "tools/fixtures/tour10.txt"), "utf8").trim();
const TOUR11 = readFileSync(join(village, "tools/fixtures/tour11.txt"), "utf8").trim();
// Battle round 6 (polish 5 verifier): a Keep 8 village with every troop kind, a spell and the
// Dragon Knight trained, for the raid bar at its fullest.
const ARMY8 = readFileSync(join(village, "tools/fixtures/keep8-army.txt"), "utf8").trim();
// A PvP base for Find a Match (the server is stubbed: production is never asked).
const MATCH = { ok: true, raid: "aaaaaaaa-0000-4000-8000-000000000001", name: "Resident 5254", keep: 8, trophies: 1018, offer_win: 43, offer_lose: 11, cost: 1500, gold: 627500, grain: 521850,
  plan: [{ kind: "townhall", level: 8, x: 20, z: 20, gold: 300000, grain: 300000 }, { kind: "goldstorage", level: 9, x: 14, z: 20, gold: 327500, grain: 0 }, { kind: "elixirstorage", level: 9, x: 27, z: 20, gold: 0, grain: 221850 }, { kind: "cannon", level: 6, x: 20, z: 14, gold: 0, grain: 0 }, { kind: "wall", level: 5, x: 18, z: 18, gold: 0, grain: 0 }, { kind: "wall", level: 5, x: 19, z: 18, gold: 0, grain: 0 }] };
async function taps(p, ids) {
  for (const t of ids) {
    await p.waitForSelector(`[data-testid="${t}"]`, { state: "visible", timeout: 30000 });
    await p.click(`[data-testid="${t}"]`, { timeout: 15000 });
    await p.waitForTimeout(900);
  }
  await p.waitForSelector('[data-testid="deploy-row"]', { state: "visible", timeout: 30000 });
  await p.waitForTimeout(1500);
}
// The tour's taps from Play (each waits for its target, then for the step to move on).
const TOUR = ["tut-pill", "tut-pill", "shop-open", "buy-cannon", "place", "finish-confirm", "tut-pill", "DEFENCE", "tut-pill", "shop-open", "buy-goldstorage", "place", "finish-confirm", "tut-pill"];
function tour(taps) {
  return async (p) => {
    for (const t of taps) {
      if (t.startsWith("WAIT")) { await p.waitForTimeout(Number(t.slice(4))); continue; }
      // Onboarding C: beat 3.2's live defence plays out ("Defend the village!", then "Defended!").
      if (t === "DEFENCE") {
        await p.waitForSelector('[data-testid="defend-band"]', { state: "visible", timeout: 15000 });
        await p.waitForSelector('[data-testid="defended-word"]', { state: "visible", timeout: 30000 }); // the pop itself is a 0x0 anchor
        await p.waitForSelector('[data-testid="defended"]', { state: "detached", timeout: 15000 });
        continue;
      }
      // Forced: the tour's targets pulse, so they are never "stable" to Playwright.
      await p.waitForSelector(`[data-testid="${t}"]`, { state: "visible", timeout: 15000 });
      await p.click(`[data-testid="${t}"]`, { timeout: 15000, force: true });
      await p.waitForTimeout(700);
    }
    await p.waitForTimeout(1500);
  };
}
const STATES = [
  // The moment between Play and the village's first frame, for a brand-new player (verifier, wave 4:
  // the Keep ring said "0", the Build tag "0/0", and the Welcome guide covered the loading line).
  // The troop texture is held back, so the engine's setup (and the first frame) never comes; the
  // page must show only the "Building your village…" line: no level, masons, trophies or shield,
  // and no guide yet.
  // Onboarding A3: only the loading bar (load-bar) shows then.
  { name: "loading", kept: { guideSeen: false }, server: "ok", hold: /knight_texture/, loading: true, wait: 2500 },
  // Onboarding A1: a returning player (a kept village) enters by itself, with the slim bar; no Play click.
  { name: "returning-loading", kept: { village: () => `${KEEP5}@${now()}` }, server: "ok", hold: /knight_texture/, loading: true, wait: 2500 },
  // Onboarding A2: the title over a new player's drifting village, and its restore-code sheet (no Play click).
  { name: "title-new", kept: { guideSeen: false }, server: "ok", title: true, wait: 2500 },
  { name: "title-code", kept: { guideSeen: false }, server: "ok", title: true, wait: 1500, after: async (p) => { await p.click('[data-testid="title-code"]'); } },
  { name: "new-keep1", kept: {}, server: "ok" },
  { name: "keep5", kept: { village: () => `${KEEP5}@${now()}` } },
  { name: "keep8-busy", kept: { village: () => `${KEEP8}@${now()}` } },
  { name: "selected", kept: { village: () => `${KEEP5}@${now()}` }, after: async (p) => { await tapWorld(p, 0.495, 0.36); } },
  // A day away: every Mint and Farm is full.
  { name: "collect-ready", kept: { village: () => `${KEEP5}@${now() - 86400000}` } },
  { name: "offline", kept: { village: () => `${KEEP5}@${now()}` }, server: "offline", wait: 6000 },
  { name: "toast", kept: { village: () => `${KEEP5}@${now()}` }, events: [{ id: 43, kind: "knowledge", n: 18, day: 20454 }], perSize: true, wait: 900 },
  { name: "chest", kept: { village: () => `${KEEP5}@${now()}` }, events: [{ id: 42, kind: "chest", n: 1, day: 20454 }] },
  { name: "edit", kept: { village: () => `${KEEP5}@${now()}` }, after: async (p) => { await p.click('[data-testid="edit-open"]'); } },
  { name: "shop", kept: { village: () => `${KEEP5}@${now()}` }, after: async (p) => { await p.click('[data-testid="shop-open"]'); } },
  // Batch B (owner 12-10): the Profile (the Keep ring) on both tabs, and the Build window's Store tab.
  { name: "profile", kept: { village: () => `${KEEP5}@${now()}` }, after: async (p) => { await p.click('[data-testid="hud-th"]'); } },
  { name: "profile-settings", kept: { village: () => `${KEEP5}@${now()}` }, after: async (p) => { await p.click('[data-testid="hud-th"]'); await p.waitForTimeout(600); await p.click('[data-testid="profile-tab-settings"]'); } },
  { name: "store", kept: { village: () => `${KEEP5}@${now()}` }, after: async (p) => { await p.click('[data-testid="bar-gold"]'); } },
  // Input 1: a building's name label (the mouse over the Keep) at home and in edit mode, and a
  // storage tray card's name (the mouse over the first card after Remove all). Each must show.
  { name: "home-tip", kept: { village: () => `${KEEP5}@${now()}` }, perSize: true, mustShow: ["tip"], after: async (p) => { await hoverWorld(p, 0.495, 0.36); } },
  { name: "edit-tip", kept: { village: () => `${KEEP5}@${now()}` }, perSize: true, mustShow: ["tip"], after: async (p) => { await p.click('[data-testid="edit-open"]'); await p.waitForTimeout(600); await hoverWorld(p, 0.495, 0.36); } },
  { name: "edit-tray-tip", kept: { village: () => `${KEEP5}@${now()}` }, perSize: true, mustShow: ["tray-tip"], after: async (p) => {
    await p.click('[data-testid="edit-open"]'); await p.waitForTimeout(600);
    await p.click('[data-testid="edit-clear"]'); await p.waitForTimeout(600);
    await p.hover('[data-testid="tray-row"] button'); await p.waitForTimeout(300);
  } },
  // Onboarding B: the tour, a brand-new player's, at its main kinds of prompt (B8). Each taps
  // the script's one allowed tap per step; the bubble and portrait must never cover the target.
  { name: "tut-bubble-build", kept: { guideSeen: false }, server: "ok", tour: true, after: tour(TOUR.slice(0, 2)) },
  { name: "tut-place", kept: { guideSeen: false }, server: "ok", tour: true, after: tour(TOUR.slice(0, 4)) },
  { name: "tut-finish", kept: { guideSeen: false }, server: "ok", tour: true, after: tour(TOUR.slice(0, 5)) },
  { name: "tut-shoplist", kept: { guideSeen: false }, server: "ok", tour: true, after: tour(TOUR.slice(0, 10)) },
  // Onboarding C: the live defence (C2 proof 5), opened afresh at each size so the band is up.
  { name: "tut-defence", kept: { guideSeen: false }, server: "ok", tour: true, perSize: true, mustShow: ["defend-band"], after: tour(TOUR.slice(0, 7)) },
  { name: "tut-deploy", kept: { guideSeen: false }, server: "ok", tour: true, noClip: true, after: tour(TOUR.slice(0, 14)) },
  // Later beats resume from a kept village at that point (B5 resume), with the step kept too.
  { name: "tut-training", kept: { guideSeen: false, tutStep: "10.2", village: () => `${TOUR10}@${now()}` }, server: "ok", tour: true, tourWait: "tut-army-line", wait: 2500, noClip: true },
  { name: "tut-study", kept: { guideSeen: false, tutStep: "11.2", village: () => `${TOUR11}@${now()}` }, server: "ok", tour: true, wait: 2500 },
  { name: "tut-reveal", kept: { guideSeen: false, tutStep: "12.1", village: () => `${TOUR11}@${now()}` }, server: "ok", tour: true, wait: 2500 },
  // Battle round 6 (polish 5 verifier): the raid bar with a full army, scouting a PvP base (Next and
  // End at the right) and in a campaign raid (Surrender, and the hero's card), each also scrolled to
  // its end: no name cut off, no card under End or Surrender.
  { name: "raid-pvp-army", kept: { village: () => `${ARMY8}@${now()}` }, noClip: true, scrollEnd: "deploy-row", mustShow: ["pvp-end", "spell-0"], after: async (p) => { await taps(p, ["raid-open", "attack-multiplayer"]); } },
  { name: "raid-camp-army", kept: { village: () => `${ARMY8}@${now()}` }, noClip: true, scrollEnd: "deploy-row", mustShow: ["surrender"], after: async (p) => { await taps(p, ["raid-open", "attack-campaign", "camp-attack"]); } },
];
// Batch A7: plus a smaller desktop window (1100x700), where the HUD scale steps down.
const SIZES = [[667, 375], [844, 390], [1100, 700], [1440, 900]];
// Shown before the first frame they would read 0 (or, the guide, cover the loading line).
// Onboarding B: the tour's bubble, portraits and arrows wait for the village too;
// the title and Play never show once Play was pressed or for a returning player.
const LOADING_HIDDEN = ["hud-level", "hud-builders", "hud-trophy-count", "hud-shield", "hud-gold", "tut-bubble", "tut-bram", "tut-nell", "tut-arrow", "title", "play"];

// ---- Intended overlays: keep this short, each entry says why it is fine. Matched on the two
// elements' names (the nearest test id, then the text), either order.
const ALLOW = [
  // The chest moment's name, rewards and Collect sit on its own full-screen "tap to see it all" layer.
  { a: /^chest "/, b: /^chest-/ },
  // A toast is a 2.5 s line in its own lane under the top bar: it may pass over a building's
  // floating label (never the HUD, a window's title, or another toast).
  { a: /^toast /, b: /^(site-\d+|sel-tag|bubble-\d+|z-\d+)( |$)/ },
  // Input 1: a building's name label shows only while the mouse is over that building (or 2 s
  // after a tap): it may pass over another building's floating label (never the HUD).
  { a: /^tip /, b: /^(site-\d+|sel-tag|bubble-\d+|z-\d+)( |$)/ },
];
// Text allowed under 11 px: none but the building-site timer's hammer (an icon in its 22 px green
// dot, not words; the time beside it is kept at 11 px or more by SITE_MIN_PX).
const SMALL_OK = [/^site-\d+ "⚒"$/];
const allowed = (a, b) => ALLOW.some(r => (r.a.test(a) && r.b.test(b)) || (r.a.test(b) && r.b.test(a)));

// Input 1: the mouse moved over the world (no button), as a desktop player hovers a building.
async function hoverWorld(page, fx, fy) {
  const v = page.viewportSize();
  await page.mouse.move(Math.round(v.width * fx) - 6, Math.round(v.height * fy));
  await page.mouse.move(Math.round(v.width * fx), Math.round(v.height * fy), { steps: 3 });
  await page.waitForTimeout(400);
}

async function tapWorld(page, fx, fy) {
  const v = page.viewportSize();
  await page.mouse.click(Math.round(v.width * fx), Math.round(v.height * fy));
  await page.waitForTimeout(400);
}

// ---- A tiny static server (the dist as it is: no compression needed here).
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json", ".png": "image/png", ".ttf": "font/ttf", ".css": "text/css", ".svg": "image/svg+xml" };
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

const stub = (path, events) => path.startsWith("/functions/v1/join") ? { email: "page@players.grandrounds.invalid", password: "pw" }
  : path.startsWith("/auth/v1/token") ? { access_token: "TOKEN" }
  : path.includes("/rpc/get_state") ? { save: null, events: events ?? [], pvp: { trophies: 120, shield_until: null, keep: 5, unseen_defenses: 0 } }
  : path.includes("/rpc/put_save") ? { ok: true, version: 1 }
  : path.includes("/rpc/defense_log") ? { ok: true, rows: [] }
  : path.includes("/rpc/find_match") ? MATCH
  : { ok: true };

// ---- What the page shows, measured inside it.
function measure() {
  const WORLD = /^(site-\d+|sel-tag|bubble-\d+|z-\d+)$/;
  const vw = innerWidth, vh = innerHeight;
  const style = document.createElement("style");
  style.textContent = "* { pointer-events: auto !important; }";
  document.head.appendChild(style);
  const all = [...document.body.querySelectorAll("*")].filter(e => !e.closest("#device-check"));
  const own = e => [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim());
  const name = e => {
    const t = e.closest("[data-testid]");
    const txt = (e.innerText || e.getAttribute("aria-label") || "").trim().replace(/\s+/g, " ").slice(0, 30);
    return `${t ? t.getAttribute("data-testid") : e.tagName.toLowerCase()}${txt ? ` "${txt}"` : ""}`;
  };
  const shown = e => {
    for (let x = e; x && x !== document.body; x = x.parentElement) {
      const c = getComputedStyle(x);
      if (c.display === "none" || c.visibility === "hidden" || parseFloat(c.opacity) < 0.05) return false;
    }
    return true;
  };
  // Clip to scrollers and clipping boxes, but not to the page-sized root (off screen must show).
  const clip = e => {
    let r = e.getBoundingClientRect(), [l, t, rr, b] = [r.left, r.top, r.right, r.bottom];
    for (let x = e.parentElement; x && x !== document.body; x = x.parentElement) {
      const c = getComputedStyle(x);
      if (c.overflow === "visible" && c.overflowX === "visible" && c.overflowY === "visible") continue;
      const q = x.getBoundingClientRect();
      if (q.width >= vw - 1 && q.height >= vh - 1 && q.left <= 1 && q.top <= 1) continue;
      l = Math.max(l, q.left); t = Math.max(t, q.top); rr = Math.min(rr, q.right); b = Math.min(b, q.bottom);
    }
    return { l, t, r: rr, b, w: rr - l, h: b - t };
  };
  const big = q => q.width * q.height >= 0.2 * vw * vh;
  // Under a window: something large, not its own ancestor, painted above its middle.
  const covered = (e, c) => {
    const pts = [[(c.l + c.r) / 2, (c.t + c.b) / 2]];
    return pts.every(([x, y]) => {
      if (x < 0 || y < 0 || x >= vw || y >= vh) return false;
      for (const s of document.elementsFromPoint(x, y)) {
        if (s === e || e.contains(s)) return false;
        if (s.contains(e)) return false;
        if (big(s.getBoundingClientRect())) return true;
      }
      return false;
    });
  };
  const items = [];
  for (const e of all) {
    const isButton = e.tagName === "BUTTON";
    const isWorld = WORLD.test(e.getAttribute("data-testid") ?? "");
    if (!isButton && !isWorld && !own(e)) continue;
    if (!shown(e)) continue;
    const c = clip(e);
    if (c.w <= 1 || c.h <= 1) continue;
    if (covered(e, c)) continue;
    // A world label (placed over its building by Rust) is one item with all its lines.
    const owner = e.closest("button") ?? [...document.querySelectorAll("[data-testid]")].find(x => WORLD.test(x.getAttribute("data-testid")) && x.contains(e)) ?? e;
    const r = e.getBoundingClientRect();
    const scale = e.offsetHeight > 0 ? r.height / e.offsetHeight : 1;
    const px = own(e) ? parseFloat(getComputedStyle(e).fontSize) * scale : null;
    items.push({ e, owner, c, name: name(owner), self: name(e), px });
  }
  const problems = [];
  for (const it of items) {
    if (it.c.l < -1 || it.c.t < -1 || it.c.r > vw + 1 || it.c.b > vh + 1) problems.push({ kind: "offscreen", a: it.self, box: [it.c.l, it.c.t, it.c.r, it.c.b].map(Math.round) });
    if (it.px !== null && it.px < 10.95) problems.push({ kind: "small-text", a: it.self, px: Math.round(it.px * 10) / 10 });
  }
  const seen = new Set();
  for (let i = 0; i < items.length; i++) for (let j = i + 1; j < items.length; j++) {
    const a = items[i], b = items[j];
    if (a.owner === b.owner || a.owner.contains(b.owner) || b.owner.contains(a.owner)) continue;
    const w = Math.min(a.c.r, b.c.r) - Math.max(a.c.l, b.c.l), h = Math.min(a.c.b, b.c.b) - Math.max(a.c.t, b.c.t);
    if (w <= 2 || h <= 2) continue;
    const key = [a.name, b.name].sort().join(" | ");
    if (seen.has(key)) continue;
    seen.add(key);
    problems.push({ kind: "overlap", a: a.name, b: b.name, area: Math.round(w * h), boxes: [a.c, b.c].map(c => [c.l, c.t, c.r, c.b].map(Math.round)) });
  }
  style.remove();
  return { count: items.length, problems };
}

const exe = browserPath();
const browser = await chromium.launch({ executablePath: exe, headless: true, args: ["--enable-unsafe-webgpu", "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1"] });
const report = [];
let failures = 0;

async function open(state, [w, h]) {
  const context = await browser.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: 1 });
  const page = await context.newPage();
  await page.route("**/*", async r => {
    const u = new URL(r.request().url());
    if (u.hostname === "127.0.0.1") return state.hold?.test(u.pathname) ? undefined : r.continue();
    if (u.hostname === "stonehaven.invalid" || u.hostname.endsWith(".supabase.co")) {
      if (state.server === "offline") return r.abort();
      if (r.request().method() === "OPTIONS") return r.fulfill({ status: 204, headers: { "access-control-allow-origin": "*", "access-control-allow-headers": "*", "access-control-allow-methods": "*" } });
      return r.fulfill({ status: 200, headers: { "access-control-allow-origin": "*", "content-type": "application/json" }, body: JSON.stringify(stub(u.pathname, state.events)) });
    }
    return r.abort();
  });
  const kept = { guideSeen: true, ...Object.fromEntries(Object.entries(state.kept ?? {}).map(([k, v]) => [k, typeof v === "function" ? v() : v])) };
  await page.addInitScript(k => { if (sessionStorage.getItem("ov")) return; sessionStorage.setItem("ov", "1"); for (const [n, v] of Object.entries(k)) localStorage.setItem(`exact.state.${n}`, JSON.stringify(v)); }, kept);
  await page.goto(ORIGIN);
  // Onboarding A1: a kept village or account enters by itself (Play is never drawn); only a new
  // player clicks Play, and a title state stays on the title.
  const returning = Boolean(kept.village || kept.cred);
  if (state.title) await page.waitForSelector('[data-testid="title"]', { timeout: 60000 });
  else if (!returning) await page.getByRole("button", { name: "Play" }).click({ timeout: 60000 });
  if (state.title) await page.waitForSelector('[data-testid="play"]', { timeout: 60000 });
  else if (state.loading) await page.waitForSelector('[data-testid="load-bar"]', { timeout: 60000 });
  else if (state.tour) await page.waitForSelector(`[data-testid="${state.tourWait ?? "tut-bubble"}"]`, { timeout: 60000 });
  else await page.waitForFunction(() => { const l = document.querySelector('[data-testid="hud-level"]'); return l && l.innerText.trim() !== "0"; }, null, { timeout: 60000 });
  await page.waitForTimeout(state.wait ?? 1500);
  if (state.after) { await state.after(page); await page.waitForTimeout(500); }
  return { context, page };
}

async function check(state, page, [w, h]) {
  if (page.viewportSize().width !== w) { await page.setViewportSize({ width: w, height: h }); await page.waitForTimeout(600); }
  // Measure the settled screen: wait (up to 4 s) for every finite animation (a window
  // popping in, the chest's Collect sliding up) to end; looping ones (a dozing Z) don't count.
  await page.waitForFunction(() => document.getAnimations().every(a => a.playState !== "running" || a.effect?.getComputedTiming().iterations === Infinity), null, { timeout: 4000 }).catch(() => {});
  const shot = join(OUT, `${state.name}-${w}.png`);
  await page.screenshot({ path: shot });
  const m = await page.evaluate(measure);
  const problems = m.problems.filter(p => (p.kind !== "overlap" || !allowed(p.a, p.b)) && (p.kind !== "small-text" || !SMALL_OK.some(r => r.test(p.a))));
  // Polish 5: on the raid's troop bar and the Train Army window no label is cut off (its text
  // wider or taller than its box while the box hides the rest).
  if (state.noClip) {
    const cut = await page.evaluate(() => [...document.querySelectorAll("#exact-root *")].filter(e => {
      if (![...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim())) return false;
      const r = e.getBoundingClientRect();
      if (r.width < 1 || r.height < 1) return false;
      const s = getComputedStyle(e);
      const hides = s.overflow !== "visible" || s.textOverflow === "ellipsis";
      return hides && (e.scrollWidth > e.clientWidth + 1 || e.scrollHeight > e.clientHeight + 1);
    }).map(e => `${e.closest("[data-testid]")?.getAttribute("data-testid") ?? "?"} "${e.textContent.trim().slice(0, 40)}"`));
    for (const a of cut) problems.push({ kind: "clipped", a });
  }
  // A state that must show something (the defence's band): it is there, or the screen is wrong.
  for (const id of state.mustShow ?? []) {
    const on = await page.evaluate(i => [...document.querySelectorAll(`[data-testid="${i}"]`)].some(e => e.getBoundingClientRect().width > 0), id);
    if (!on) problems.push({ kind: "missing", a: `${id} not shown` });
  }
  // Battle round 6: a scrolling row measured again at its far end (the last card fully in view).
  if (state.scrollEnd) {
    const moved = await page.evaluate(id => { const r = document.querySelector(`[data-testid="${id}"]`); if (!r) return false; r.scrollLeft = r.scrollWidth; return r.scrollWidth > r.clientWidth; }, state.scrollEnd);
    if (moved) {
      await page.waitForTimeout(300);
      await page.screenshot({ path: join(OUT, `${state.name}-${w}-scrolled.png`) });
      const m2 = await page.evaluate(measure);
      for (const p of m2.problems.filter(p => (p.kind !== "overlap" || !allowed(p.a, p.b)) && (p.kind !== "small-text" || !SMALL_OK.some(r => r.test(p.a))))) problems.push({ ...p, a: `${p.a} (scrolled)` });
    }
    // Every card can be seen whole: once scrolled to it, it lies inside the row's window, and the
    // window ends before any other button (End, Next, Surrender) starts.
    const under = await page.evaluate(id => {
      const row = document.querySelector(`[data-testid="${id}"]`);
      if (!row) return [`${id} not shown`];
      const rr = row.getBoundingClientRect();
      const out = [];
      for (const b of document.querySelectorAll("button")) {
        if (row.contains(b) || b.closest('[data-testid="deploy"]')) continue;
        const q = b.getBoundingClientRect();
        if (q.width < 1 || q.height < 1) continue;
        const w = Math.min(q.right, rr.right) - Math.max(q.left, rr.left), h = Math.min(q.bottom, rr.bottom) - Math.max(q.top, rr.top);
        if (w > 0 && h > 0) out.push(`${b.closest("[data-testid]")?.getAttribute("data-testid") ?? "button"} over the ${id} (${Math.round(w)} px)`);
      }
      for (const c of row.children) {
        c.scrollIntoView({ inline: "nearest", block: "nearest" });
        const q = c.getBoundingClientRect(), r2 = row.getBoundingClientRect();
        if (q.left < r2.left - 1 || q.right > r2.right + 1) out.push(`${c.getAttribute("data-testid") ?? "card"} can't be scrolled fully into view`);
      }
      row.scrollLeft = 0;
      return out;
    }, state.scrollEnd);
    for (const a of under) problems.push({ kind: "under", a });
  }
  if (state.loading) {
    // Still loading (the first frame never came), and nothing that would read 0 or cover the line.
    const seen = await page.evaluate(ids => ids.filter(id => [...document.querySelectorAll(`[data-testid="${id}"]`)].some(e => { const r = e.getBoundingClientRect(); const s = getComputedStyle(e); return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.display !== "none"; })), LOADING_HIDDEN.concat(["load-bar"]));
    if (!seen.includes("load-bar")) problems.push({ kind: "loading", a: "load-bar not shown (did the village draw?)" });
    for (const id of seen.filter(id => id !== "load-bar")) problems.push({ kind: "loading", a: `${id} shown before the village has drawn` });
  }
  failures += problems.length;
  report.push({ state: state.name, size: `${w}x${h}`, items: m.count, problems, shot });
  for (const p of problems) console.log(`${state.name} ${w}x${h} ${p.kind}: ${p.a}${p.b ? ` ✕ ${p.b}` : ""}${p.px ? ` (${p.px}px)` : ""}${p.box ? ` [${p.box}]` : ""}${p.boxes ? ` [${p.boxes[0]}] [${p.boxes[1]}]` : ""}`);
}

for (const state of STATES.filter(s => !ONLY || s.name === ONLY)) {
  try {
    if (state.perSize) {
      for (const size of SIZES) { const { context, page } = await open(state, size); await check(state, page, size); await context.close(); }
    } else {
      const { context, page } = await open(state, SIZES[0]);
      for (const size of SIZES) await check(state, page, size);
      await context.close();
    }
  } catch (e) {
    failures++;
    report.push({ state: state.name, error: String(e.message ?? e) });
    console.log(`${state.name}: could not run: ${e.message}`);
  }
}
await browser.close();
server.close();
writeFileSync(join(OUT, "report.json"), JSON.stringify(report, null, 1));
const n = report.reduce((s, r) => s + (r.problems?.length ?? 1), 0);
console.log(`overlap-check: ${report.length} screens, ${n} problem(s); shots and report.json in ${OUT}`);
process.exit(failures > 0 ? 1 : 0);
