// Stonehaven's patient paintings. app.json's host.web.head carries this file's text as an inline
// script (tools/sync-device-check.mjs writes it; tools/paint-fetch.test.mjs checks they match and
// drives it). The engine's page host gives each asset 5 s a try, 3 tries, 20 s in all, then marks
// it failed for good: on a slow phone a painted building's texture never arrived and the village
// stayed 3D until a reload. This wraps the page's fetch for the paintings only
// (assets/paint_*.tex): their request outlasts the host's 5 s timer and gets 30 s a try instead
// (the whole body read inside it, so a stalled connection fails rather than hanging); a failed
// try (network error, 5xx, a stall or a cut-off body) waits for the phone to be online, backs off
// (1 s doubling to 30 s) and tries again, for up to 5 minutes, then fails as before. A cancel (the
// host aborts a painting nobody needs any more, before its 5 s timer) ends it at once and frees
// its load slot. The host's signal can't say which abort is which: one that lands before the
// timer could have fired (4.9 s) is a cancel. Every other request is untouched. The building
// draws its stand-in meanwhile, so nothing shows blank.
(function () {
  var g = typeof window !== "undefined" ? window : globalThis;
  var real = g.fetch;
  if (typeof real !== "function" || real.stonehavenPatient) return;
  var PAINT = /\/assets\/paint_[^\/?#]+\.tex(?:[?#]|$)/;
  var CAP_MS = 5 * 60 * 1000;
  var TRY_MS = 30 * 1000;
  var HOST_TIMER_MS = 4900;
  function urlOf(input) {
    if (typeof input === "string") return input;
    if (input && typeof input.url === "string") return input.url;
    return input ? String(input) : "";
  }
  function cancelled() {
    var e = new Error("painting cancelled");
    e.name = "AbortError";
    return e;
  }
  function patient(input, init) {
    var url = urlOf(input);
    if (!PAINT.test(url)) return real.apply(g, arguments);
    var host = init && init.signal;
    var opts = {};
    for (var k in init || {}) if (k !== "signal") opts[k] = init[k];
    var start = Date.now();
    if (host && host.aborted) return Promise.reject(cancelled());
    return new Promise(function (resolve, reject) {
      var over = false, controller = null, timers = [], wakes = [];
      function later(fn, ms) { var t = setTimeout(fn, ms); timers.push(t); return t; }
      function end(fn, value) {
        if (over) return;
        over = true;
        timers.forEach(clearTimeout);
        if (host) host.removeEventListener("abort", onAbort);
        if (g.removeEventListener) wakes.forEach(function (w) { g.removeEventListener("online", w); });
        fn(value);
      }
      function onAbort() {
        if (Date.now() - start >= HOST_TIMER_MS) return; // the host's 5 s timer: carry on
        if (controller) controller.abort();
        end(reject, cancelled());
      }
      if (host) host.addEventListener("abort", onAbort);
      // Online again, or the time left runs out (then the next try fails at once and ends it).
      function online(left, go) {
        if (!g.navigator || g.navigator.onLine !== false || typeof g.addEventListener !== "function") return go();
        var once = false;
        function on() { if (once) return; once = true; g.removeEventListener("online", on); if (!over) go(); }
        wakes.push(on);
        g.addEventListener("online", on);
        later(on, Math.max(0, left));
      }
      function attempt(n) {
        if (over) return;
        var tryOpts = {};
        for (var k in opts) tryOpts[k] = opts[k];
        controller = typeof AbortController === "function" ? new AbortController() : null;
        if (controller) tryOpts.signal = controller.signal;
        var mine = controller;
        var timer = mine ? later(function () { mine.abort(); }, TRY_MS) : null;
        real.call(g, url, tryOpts).then(function (res) {
          if (res.status >= 500) throw new Error("HTTP " + res.status);
          if (!res.ok) return res;
          // Read it all here, inside this try's 30 s: a body that stalls or breaks is retried too.
          return res.arrayBuffer().then(function (bytes) {
            return new Response(bytes, { status: res.status, statusText: res.statusText, headers: res.headers });
          });
        }).then(function (res) {
          clearTimeout(timer);
          end(resolve, res);
        }, function (error) {
          clearTimeout(timer);
          if (over) return;
          var left = CAP_MS - (Date.now() - start);
          if (left <= 0) return end(reject, error);
          online(left, function () {
            later(function () { attempt(n + 1); }, Math.min(30000, 1000 * Math.pow(2, n)));
          });
        });
      }
      attempt(0);
    });
  }
  patient.stonehavenPatient = true;
  g.fetch = patient;
})();
