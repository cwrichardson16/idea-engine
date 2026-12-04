// Stonehaven's patient paintings. app.json's host.web.head carries this file's text as an inline
// script (tools/sync-device-check.mjs writes it; tools/paint-fetch.test.mjs checks they match and
// drives it). The engine's page host gives each asset 5 s a try, 3 tries, 20 s in all, then marks
// it failed for good: on a slow phone a painted building's texture never arrived and the village
// stayed 3D until a reload. This wraps the page's fetch for the paintings only
// (assets/paint_*.tex): their request ignores the host's abort, and a failed one (network error,
// 5xx, a cut-off body) waits for the phone to be online, backs off (1 s doubling to 30 s) and tries
// again, for up to 15 minutes. The whole body is read before the host sees the answer, so a slow
// body can't trip the host's timer either. Every other request is untouched. The building draws
// its stand-in meanwhile, so nothing shows blank.
(function () {
  var g = typeof window !== "undefined" ? window : globalThis;
  var real = g.fetch;
  if (typeof real !== "function" || real.stonehavenPatient) return;
  var PAINT = /\/assets\/paint_[^\/?#]+\.tex(?:[?#]|$)/;
  var CAP_MS = 15 * 60 * 1000;
  function urlOf(input) {
    if (typeof input === "string") return input;
    if (input && typeof input.url === "string") return input.url;
    return input ? String(input) : "";
  }
  function wait(ms) { return new Promise(function (done) { setTimeout(done, ms); }); }
  function online() {
    if (!g.navigator || g.navigator.onLine !== false || typeof g.addEventListener !== "function") return Promise.resolve();
    return new Promise(function (done) {
      function on() { g.removeEventListener("online", on); done(); }
      g.addEventListener("online", on);
    });
  }
  function patient(input, init) {
    var url = urlOf(input);
    if (!PAINT.test(url)) return real.apply(g, arguments);
    var opts = {};
    for (var k in init || {}) if (k !== "signal") opts[k] = init[k];
    var start = Date.now();
    function attempt(n) {
      return real.call(g, url, opts).then(function (res) {
        if (res.status >= 500) throw new Error("HTTP " + res.status);
        if (!res.ok) return res;
        // Read it all here: a body that stalls or breaks is retried too.
        return res.arrayBuffer().then(function (bytes) {
          return new Response(bytes, { status: res.status, statusText: res.statusText, headers: res.headers });
        });
      }).catch(function (error) {
        if (Date.now() - start >= CAP_MS) throw error;
        return online()
          .then(function () { return wait(Math.min(30000, 1000 * Math.pow(2, n))); })
          .then(function () { return attempt(n + 1); });
      });
    }
    return attempt(0);
  }
  patient.stonehavenPatient = true;
  g.fetch = patient;
})();
