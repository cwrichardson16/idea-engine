// Stonehaven's device check (day-1 onboarding). app.json's host.web.head carries this file's
// text as an inline script (tools/sync-device-check.mjs writes it; tools/device-check.test.mjs
// checks they match and drives it in Chrome). When this browser can't run the game it covers
// the page with a friendly full screen: what's needed, Copy link, and the add-on install guide.
// It shows when: WebGPU is missing, requestAdapter gives no adapter or throws, the engine's own
// "needs WebGPU" page appears in the canvas (data-gpu-refusal), or the app never starts drawing.
// It lives outside #exact-root, which the engine owns.
(function () {
  var shown = false;
  var START_WAIT_MS = 60000;
  function show(reason) {
    if (shown || !document.body) return;
    shown = true;
    var d = document;
    var page = d.createElement("div");
    page.id = "device-check";
    page.setAttribute("role", "alert");
    page.setAttribute("data-reason", reason);
    page.style.cssText = "position:fixed;inset:0;z-index:2147483647;overflow:auto;display:flex;padding:16px;box-sizing:border-box;background:linear-gradient(180deg,#9fcdee 0%,#d6ecf7 100%);font:16px/1.45 system-ui,-apple-system,'Segoe UI',sans-serif;color:#1b2433";
    var card = d.createElement("div");
    card.style.cssText = "margin:auto;max-width:30rem;width:100%;background:#26324a;color:#ffffff;border:3px solid #f3f6fa;border-radius:16px;padding:20px;box-sizing:border-box;display:flex;flex-direction:column;gap:12px;box-shadow:0 6px 18px #1b243355";
    function el(tag, text, css) { var e = d.createElement(tag); if (text) e.textContent = text; if (css) e.style.cssText = css; card.appendChild(e); return e; }
    var stalled = reason === "no-start";
    el("h1", stalled ? "Stonehaven didn't start" : "Stonehaven can't run in this browser", "margin:0;font-size:24px;line-height:1.2");
    el("p", stalled ? "The game didn't load in this browser. Try reloading the page. If it still doesn't start, this browser or device may not support it." : "Stonehaven draws its 3D village with WebGPU, and this browser or device doesn't have it turned on. Nothing is wrong with your account or your village.", "margin:0;color:#dfe7f1");
    el("p", "Open this link on one of these instead:", "margin:0;font-weight:600");
    var list = el("ul", "", "margin:0;padding-left:20px;color:#dfe7f1");
    ["A computer with a recent Chrome or Edge (Windows, Mac or Chromebook)",
     "An Android phone with a recent Chrome (Android 12 or newer)",
     "An iPhone or iPad with Safari on iOS 26 or newer"].forEach(function (t) {
      var li = d.createElement("li"); li.textContent = t; list.appendChild(li);
    });
    var link = location.origin + "/";
    var row = el("div", "", "display:flex;flex-wrap:wrap;gap:10px;align-items:center");
    var copy = d.createElement("button");
    copy.type = "button";
    copy.id = "device-check-copy";
    copy.textContent = "Copy link";
    copy.style.cssText = "min-height:44px;padding:10px 18px;border-radius:12px;border:2px solid #ffffff;background:#ea7a3c;color:#ffffff;font:inherit;font-weight:700;cursor:pointer";
    var said = d.createElement("span");
    said.id = "device-check-copied";
    said.setAttribute("aria-live", "polite");
    said.style.cssText = "color:#9cffc4;font-size:14px";
    copy.addEventListener("click", function () {
      function done(ok) { said.textContent = ok ? "Link copied: paste it in Chrome or Edge." : "Copy this link: " + link; }
      function fallback() {
        try {
          var t = d.createElement("textarea"); t.value = link; t.style.cssText = "position:fixed;opacity:0";
          d.body.appendChild(t); t.select(); var ok = d.execCommand("copy"); t.remove(); done(ok);
        } catch (e) { done(false); }
      }
      if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(link).then(function () { done(true); }, fallback);
      else fallback();
    });
    row.appendChild(copy);
    row.appendChild(said);
    card.appendChild(row);
    el("p", link, "margin:0;font-size:14px;color:#c9d6e3;word-break:break-all");
    var help = el("p", "", "margin:0;font-size:14px;color:#dfe7f1");
    help.appendChild(d.createTextNode("Setting up Anki on your computer? "));
    var a = d.createElement("a");
    a.id = "device-check-install";
    a.href = "/install/";
    a.textContent = "How to install the Stonehaven add-on";
    a.style.cssText = "color:#9cffc4";
    help.appendChild(a);
    page.appendChild(card);
    d.body.appendChild(page);
  }
  function start() {
    // The engine's own refusal page (it couldn't get a GPU for the village).
    if (window.MutationObserver) {
      var watch = new MutationObserver(function () {
        if (document.querySelector("[data-gpu-refusal]")) { watch.disconnect(); show("engine-refused"); }
      });
      watch.observe(document.documentElement, { childList: true, subtree: true });
    }
    // The app never started drawing its screen (a script or the wasm failed to load).
    setTimeout(function () {
      var root = document.getElementById("exact-root");
      if (root && root.firstElementChild) return;
      show("no-start");
      // A slow connection: the game arrived after all, so the page goes.
      var late = setInterval(function () {
        var r = document.getElementById("exact-root"), page = document.getElementById("device-check");
        if (r && r.firstElementChild && page && page.getAttribute("data-reason") === "no-start") { page.remove(); shown = false; clearInterval(late); }
      }, 1000);
    }, START_WAIT_MS);
    if (typeof WebAssembly !== "object") return show("no-wasm");
    var gpu = navigator.gpu;
    if (!gpu || typeof gpu.requestAdapter !== "function") return show("no-webgpu");
    Promise.resolve().then(function () { return gpu.requestAdapter(); }).then(
      function (adapter) { if (!adapter) show("no-adapter"); },
      function () { show("no-adapter"); });
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})();
