// First-play time (ROADMAP step 2, ONBOARDING-SPEC A5): fresh profile, cache disabled,
// DevTools "Fast 4G" + 4x CPU, every host but 127.0.0.1 blocked. Two flows:
//   new:       navigation -> Play shown (play_button_ms); Play -> the village drawn (village_ms:
//              the world is set up and the tour's first prompt is tappable, onboarding B).
//   returning: a kept village -> the village drawn, with no Play click (village_ms).
// usage (from village/): bun tools/first_play.mjs http://127.0.0.1:8790/ [runs] [new|returning|both]
import { existsSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
const pw = ['.exact/checkout/node_modules/playwright-core/index.mjs', join(homedir(), 'Projects/exact/node_modules/playwright-core/index.mjs')].find(existsSync);
const { chromium } = await import(pw.startsWith('/') ? pw : `../${pw}`);
const url = process.argv[2], runs = Number(process.argv[3] ?? 3), which = process.argv[4] ?? 'both';
// Chrome DevTools' Fast 4G preset (front_end/core/sdk/NetworkManager.ts).
const FAST_4G = { offline: false, latency: 60 * 2.75, downloadThroughput: 9e6 / 8 * 0.9, uploadThroughput: 1.5e6 / 8 * 0.9 };
// A Keep 5 village (the overlap check's), kept as the page keeps it.
const KEEP5 = 'v2|5000|3000,90000,500,0,12;1,0,5,20,20,0,0,0,0;9,1,6,16,14,0,0,0,0;10,1,6,24,26,0,0,0,0;11,2,6,10,14,0,0,0,0;2,6,7,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0;7,18,1,14,24,0,0,0,0;8,15,3,2,2,0,0,0,0#0,0,0,0,0,0,4,0##3,3,3,3,3,3,3,3,3,3,3,3,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#17,0###1,1,1,1,1,1,1#0;0;;1';
// A real Chrome if there is one, else Playwright's Chromium (the mini has only that).
function browserPath() {
  const chrome = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
  if (existsSync(chrome)) return chrome;
  const cache = join(homedir(), 'Library/Caches/ms-playwright');
  const dirs = existsSync(cache) ? readdirSync(cache).filter(d => /^chromium-\d+$/.test(d)).sort().reverse() : [];
  for (const d of dirs) for (const p of ['chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing', 'chrome-mac/Chromium.app/Contents/MacOS/Chromium', 'chrome-linux/chrome']) if (existsSync(join(cache, d, p))) return join(cache, d, p);
  return undefined;
}
// The village is set up and its HUD is up (the same mark on builds before onboarding A).
// The village is presented: the Keep's level ring (a returning player), or, for a new player
// (onboarding B: the ring waits for the tour's last reveal), the tour's first prompt tappable.
const drawn = () => { const l = document.querySelector('[data-testid="hud-level"]'); const t = document.querySelector('[data-testid="tut-pill"]'); return Boolean((l && l.innerText.trim() !== '0') || (t && t.getBoundingClientRect().width > 0)); };
async function once(flow, r) {
  const browser = await chromium.launch({ executablePath: browserPath(), headless: true, args: ['--enable-unsafe-webgpu', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1'] });
  const context = await browser.newContext({ viewport: { width: 1054, height: 722 } }); // new context = fresh profile
  const page = await context.newPage();
  await page.route('**/*', q => new URL(q.request().url()).hostname === '127.0.0.1' ? q.continue() : q.abort());
  if (flow === 'returning') await page.addInitScript(v => { localStorage.setItem('exact.state.guideSeen', 'true'); localStorage.setItem('exact.state.village', JSON.stringify(v)); }, `${KEEP5}@${Date.now()}`);
  const cdp = await context.newCDPSession(page);
  await cdp.send('Network.enable');
  await cdp.send('Network.setCacheDisabled', { cacheDisabled: true });
  await cdp.send('Network.emulateNetworkConditions', FAST_4G);
  await cdp.send('Emulation.setCPUThrottlingRate', { rate: 4 });
  const t0 = Date.now();
  await page.goto(url, { waitUntil: 'commit' });
  let tPlay = null, sawPlay = false;
  if (flow === 'new') {
    const play = page.getByRole('button', { name: 'Play' });
    await play.waitFor({ timeout: 120000 });
    tPlay = Date.now() - t0;
    await play.click();
  }
  if (flow === 'returning') {
    // A build from before onboarding A still shows Play to a returning player: click it, and say so.
    const play = page.getByRole('button', { name: 'Play' });
    const first = await Promise.race([page.waitForFunction(drawn, null, { timeout: 150000, polling: 50 }).then(() => 'drawn'), play.waitFor({ timeout: 150000 }).then(() => 'play')]);
    if (first === 'play') { sawPlay = true; await play.click(); }
  }
  await page.waitForFunction(drawn, null, { timeout: 150000, polling: 50 });
  const tVillage = Date.now() - t0;
  const bytes = await page.evaluate(() => performance.getEntriesByType('resource').reduce((s, e) => s + (e.transferSize || 0), 0));
  await page.screenshot({ path: `artifacts/first-play-${flow}-run${r}.png` });
  const row = { flow, run: r, play_button_ms: tPlay, village_ms: tVillage, ...(flow === 'returning' ? { play_seen: sawPlay } : {}), transferred_bytes: bytes };
  console.log(JSON.stringify(row));
  await browser.close();
  return row;
}
const results = [];
for (const flow of which === 'both' ? ['new', 'returning'] : [which]) for (let r = 0; r < runs; r++) results.push(await once(flow, r));
const med = (xs) => { const s = xs.filter(x => x != null).sort((a, b) => a - b); return s[Math.floor(s.length / 2)] ?? 'none'; };
for (const flow of new Set(results.map(r => r.flow))) {
  const rows = results.filter(r => r.flow === flow);
  console.log(`${flow}: median play_button_ms ${med(rows.map(r => r.play_button_ms))}, median village_ms ${med(rows.map(r => r.village_ms))}`);
}
