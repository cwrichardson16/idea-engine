// Stonehaven's early start. app.json's host.web.head carries this file's text as an inline script
// (tools/sync-device-check.mjs writes it; tools/warm-assets.test.mjs checks they match and that its
// lists are the game's). Wave 4: the village can't draw until the engine's setup runs, and setup
// waits for Game::ASSETS (the seven troop models and their textures, logic/src/lib.rs ANIMATED).
// The engine asks for them only after gpu_bg.wasm arrives and its GPU starts, and the texture only
// after the models are read, so on a slow phone the network sat idle for seconds after app.wasm and
// then fetched these one after another (village at ~10 s on Fast 4G). This asks the browser for the
// same files as soon as app.wasm is in (never before, so the Play button isn't slowed), as preloads
// the engine's own fetches then take over: gpu_bg.wasm, the seven models, and their textures in the
// family this GPU will use (BC, else ASTC, else plain, the engine's order). A browser with no
// WebGPU asks for nothing (it can't run the game). Nothing changes if a preload fails: the engine
// fetches as before.
(function () {
  var d = typeof document !== "undefined" ? document : null;
  var g = typeof window !== "undefined" ? window : null;
  if (!d || !g || !g.navigator || !g.navigator.gpu || typeof g.navigator.gpu.requestAdapter !== "function") return;
  var MODELS = ["knight", "bowman", "lancer", "cutpurse", "sapper", "wizard", "t1a"];
  var TEXTURES = ["knight_texture", "t1a"];
  var started = false;
  function preload(href, first) {
    var l = d.createElement("link");
    // gpu_bg.wasm first: the engine's GPU start (and its next scripts) overlaps the rest.
    l.fetchPriority = first ? "high" : "low";
    l.rel = "preload";
    l.as = "fetch";
    l.href = href;
    // The engine's fetch() is same-origin "cors": a preload matches it only with crossorigin.
    l.crossOrigin = "anonymous";
    d.head.appendChild(l);
  }
  function go() {
    if (started || !d.head) return;
    started = true;
    preload("gpu_bg.wasm", true);
    for (var i = 0; i < MODELS.length; i++) preload("assets/" + MODELS[i] + ".model");
    Promise.resolve().then(function () { return g.navigator.gpu.requestAdapter(); }).then(function (a) {
      if (!a || !a.features) return;
      var f = a.features;
      var family = f.has("texture-compression-bc") ? ".bc" : f.has("texture-compression-astc") ? ".astc" : "";
      for (var j = 0; j < TEXTURES.length; j++) preload("assets/" + TEXTURES[j] + family + ".tex");
    }, function () {});
  }
  function isAppWasm(e) { return /\/app\.wasm(?:[?#]|$)/.test(e.name || ""); }
  // Already in (a fast or cached load)?
  try {
    if (g.performance && g.performance.getEntriesByType && g.performance.getEntriesByType("resource").some(isAppWasm)) return go();
  } catch (e) {}
  if (typeof g.PerformanceObserver === "function") {
    try {
      var watch = new g.PerformanceObserver(function (list) {
        if (list.getEntries().some(isAppWasm)) { watch.disconnect(); go(); }
      });
      watch.observe({ type: "resource", buffered: true });
    } catch (e) {}
  }
  // However the page loads, start by 10 s.
  setTimeout(go, 10000);
})();
