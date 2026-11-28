/*! evani-loader v3 | The standard Evani loading screen | MIT licence | https://evani.app/loader
 *
 * Every game made with Evani.Dev shows this while it loads, unless its evani.toml says otherwise
 * ([loader] use = "none" or "own"; README "Loading screen"): the Evani logo dropping in (the same
 * spring as the evani.app home page), a progress bar, the game's title, and its creator's @handle.
 * It is Sugarpeak Rally's load-in (evani-loader v1), made the engine's one shared loader.
 *
 * The engine puts it in every page it builds (cargo xtask build / live / dev / publish): this file
 * beside index.html, `<script src="evani-loader.js"></script>` as the first script in <head>, and
 * the title line below set to the game's title. Your @handle is filled in by evani.app from your
 * account: you never type it.
 *
 * Optional, from the page, a host or the game (all are safe to call any time):
 *   EvaniLoader.stage('building', 0.4, 'Building the game')   // a named stage, 0 to 1 inside it, optional words
 *        stages: preparing (bar 0-10 %), building (10-45 %), fetching (45-80 %), starting (80-99 %), ready (done)
 *   EvaniLoader.progress(0.5)   // 0 to 1: how far loading has got
 *   EvaniLoader.done()          // the world is ready: the screen fades away
 *   EvaniLoader.landed          // a promise: settles once the logo has finished dropping in (3.5 s at most)
 *   var release = EvaniLoader.hold()   // keep the screen up (still following the page) until release() is called
 *   EvaniLoader.handoff()       // just before this tab goes to the game page: that page's loader carries on
 *                               // (logo landed, bar where it was) instead of dropping in again
 *   EvaniLoader.note('Trying again…')   // a short line under the title (no change to who leads the bar)
 *   EvaniLoader.fail({ code, title, reason, details })   // the game cannot run: this screen stays (or comes back)
 *                               // with the reason in plain words and a Try again button; the first failure wins.
 *                               // Also window.EvaniFail. The engine calls it (download, graphics, crash), and
 *                               // the page gets <html data-evani-fail="code"> and #evani-message.
 * If the game has not started after GIVE_UP_MS, the screen says the download stopped responding (it never fades
 * to an empty page).
 * A parent frame may post { evaniLoader: { stage, fraction, label } } to the game's window.
 * The engine's boot group (models/stream.json `boot`) shows as <html data-evani-boot="done/total">;
 * the bar follows it.
 *
 * The logo and the bar move with transform and opacity only, and the logo runs as Web Animations, so the
 * browser plays it on its compositor thread. The engine's smooth start waits on EvaniLoader.landed
 * before starting the wasm and holds the screen until frames flow, so it fades to the game.
 * Presentation time only: nothing here touches the game's simulation.
 */
var EVANI_BIOME_TITLE = 'Evani';

(function () {
  'use strict';
  if (window.EvaniLoader) return;

  var doc = document;
  var root = doc.documentElement;
  var INK = '#111111';
  var CREAM = '#fff4d6';
  // The home page's letters: E pink, v blue, a lime, n orange, i violet (platform/site/style.css).
  var LETTERS = [['E', '#ff4fa3'], ['v', '#2f6bff'], ['a', '#b6f23a'], ['n', '#ff7a1a'], ['i', '#8a4dff']];
  var DISPLAY = '"Arial Black", "Segoe UI Black", "Helvetica Neue", Impact, sans-serif';
  var BODY = '"Segoe UI", system-ui, -apple-system, Roboto, sans-serif';
  var HOLD_MS = 350; // the finished screen (logo landed, bar full) stays this long before it fades
  var QUIET_MS = 800; // no new files for this long after the page loaded: done
  var GIVE_UP_MS = 60000; // never stay up longer than this
  var HANDOFF = 'evani-loader-handoff';
  // Where each named stage sits on the one bar, and its words when a host gives none.
  var STAGES = {
    preparing: [0, 0.1, 'Getting ready'],
    building: [0.1, 0.45, 'Building the game'],
    fetching: [0.45, 0.8, 'Downloading'],
    starting: [0.8, 0.99, 'Starting']
  };
  var reduced = false;
  try { reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches; } catch (e) { /* old browser */ }

  var now = function () { return (window.performance && performance.now) ? performance.now() : Date.now(); };
  // A page that handed over (EvaniLoader.handoff) just before this one: carry on from it.
  var resumed = null;
  try {
    var h = JSON.parse(sessionStorage.getItem(HANDOFF) || 'null');
    sessionStorage.removeItem(HANDOFF);
    if (h && Date.now() - h.at < 30000) resumed = h;
  } catch (e) { /* no storage (a sandboxed frame): drop in as usual */ }
  var still = reduced || !!resumed; // no entrance to play

  // evani.app sets this when the game plays there: { creator: "@handle" }.
  var given = window.EVANI_DEMO || {};
  var handle = typeof given.creator === 'string' && /^@[A-Za-z0-9][A-Za-z0-9_-]{0,38}$/.test(given.creator) ? given.creator : '';
  var title = String(typeof EVANI_BIOME_TITLE === 'string' ? EVANI_BIOME_TITLE : '').trim().slice(0, 100);

  // 22 px tile with one dot (ink at 12 %), the same look as the home page's dotted cream.
  var DOTS = "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='22' height='22'%3E%3Ccircle cx='11' cy='11' r='1.5' fill='%23111111' fill-opacity='.12'/%3E%3C/svg%3E\")";

  function el(tag, css, text) {
    var n = doc.createElement(tag);
    n.style.cssText = css;
    if (text) n.textContent = text;
    return n;
  }

  var overlay = el('div',
    'position:fixed;inset:0;z-index:2147483647;display:flex;flex-direction:column;align-items:center;justify-content:center;' +
    'padding:24px;box-sizing:border-box;margin:0;background-color:' + CREAM + ';' +
    // The dot pattern is a tiny picture, not a radial-gradient: a gradient makes the browser build a new gradient
    // shader on first use, which stalled the first frames by 100 ms or more on a cold start.
    'background-image:' + DOTS + ';background-size:22px 22px;' +
    'color:' + INK + ';font:600 17px/1.5 ' + BODY + ';text-align:center;cursor:progress;user-select:none;-webkit-user-select:none;' +
    'opacity:1;transition:opacity 0.45s ease;');
  overlay.id = 'evani-loader';
  overlay.setAttribute('role', 'status');
  overlay.setAttribute('aria-label', 'Loading ' + (title || 'this game'));

  var logo = el('div', 'display:flex;margin:0;font:clamp(64px, 15vw, 190px)/0.86 ' + DISPLAY + ';letter-spacing:-0.06em;');
  logo.setAttribute('aria-hidden', 'true');
  var letters = [];
  for (var i = 0; i < LETTERS.length; i++) {
    var l = el('span',
      'display:inline-block;color:' + LETTERS[i][1] + ';-webkit-text-stroke:4px ' + INK + ';paint-order:stroke fill;' +
      'text-shadow:8px 8px 0 ' + INK + ';will-change:transform;' + (still ? '' : 'opacity:0;'), LETTERS[i][0]);
    letters.push(l);
    logo.appendChild(l);
  }

  // The bar's hard shadow is a plain pill behind it, not box-shadow (a first-use shadow shader stalled the first frames).
  var barWrap = el('div', 'position:relative;width:min(520px, 78vw);height:26px;margin-top:38px;');
  barWrap.appendChild(el('div', 'position:absolute;left:4px;top:4px;right:-4px;bottom:-4px;border-radius:999px;background:' + INK + ';'));
  var bar = el('div',
    'position:relative;width:100%;height:100%;box-sizing:border-box;border:3px solid ' + INK + ';border-radius:999px;' +
    'background:#ffffff;overflow:hidden;');
  bar.setAttribute('role', 'progressbar');
  bar.setAttribute('aria-valuemin', '0');
  bar.setAttribute('aria-valuemax', '100');
  bar.setAttribute('aria-valuenow', '0');
  // The fill is always full width and slides in with transform (no layout per update): at 0 it sits fully off to the left.
  var fill = el('div', 'height:100%;width:100%;background:#ff4fa3;border-right:3px solid ' + INK + ';box-sizing:border-box;border-radius:999px;transform:translate3d(-100%,0,0);will-change:transform;');
  bar.appendChild(fill);
  barWrap.appendChild(bar);

  var titleEl = el('div',
    'margin-top:26px;max-width:90vw;font:clamp(22px, 3.4vw, 40px)/1.1 ' + DISPLAY + ';letter-spacing:-0.01em;overflow-wrap:anywhere;', title);
  titleEl.className = 'evani-loader-title';
  var handleEl = el('div', 'margin-top:8px;font:800 clamp(15px, 1.8vw, 20px)/1.3 ' + BODY + ';color:#4a4a4a;', handle);
  handleEl.className = 'evani-loader-handle';
  if (!handle) handleEl.style.display = 'none';
  // A host's stage words (only when a host names a stage: a plain game load shows none, as v1 did).
  var stageEl = el('div', 'margin-top:10px;min-height:1.3em;max-width:90vw;font:600 clamp(13px, 1.6vw, 17px)/1.3 ' + BODY + ';color:#4a4a4a;');
  stageEl.className = 'evani-loader-stage';
  stageEl.style.display = 'none'; // takes no room until a host names a stage, so a game's screen is v1's to the pixel

  overlay.appendChild(logo);
  overlay.appendChild(barWrap);
  overlay.appendChild(titleEl);
  overlay.appendChild(handleEl);
  overlay.appendChild(stageEl);
  // In <head> there is no body yet: the screen goes on the page itself, so it shows before anything else.
  (doc.body || root).appendChild(overlay);

  // ---- The drop-in: the same spring as the evani.app home page (platform/site/fx.js hero():
  // from 220 px up, turned 40 degrees and at 0.4 size, stiffness 300, damping 13, one letter every 0.07 s). ----
  var W0 = Math.sqrt(300);
  var ZETA = 13 / (2 * W0);
  var WD = W0 * Math.sqrt(1 - ZETA * ZETA);
  function spring(t) {
    return 1 - Math.exp(-ZETA * W0 * t) * (Math.cos(WD * t) + (ZETA * W0 / WD) * Math.sin(WD * t));
  }
  var t0 = now();
  var running = 0; // letter animations still playing
  var landedNow; // resolves landed
  // EvaniLoader.landed: a promise that settles once the logo has finished dropping in (at most 3.5 s after start).
  // A game may wait on it before the heavy start-up work, so nothing competes with the entrance.
  var landed = typeof Promise === 'function' ? new Promise(function (r) { landedNow = r; }) : null;
  function land() { if (landedNow) landedNow(); }
  setTimeout(land, 3500);
  // Only transform and opacity move, and they run as Web Animations, so the browser plays them on the
  // compositor thread: engine start-up on the main thread (wasm, WebGPU, shaders) can no longer stall them.
  // The spring is sampled into keyframes; linear between 60 per second is the same motion to the eye.
  var STEP = 1 / 60;
  var SPAN = 1.4; // seconds, the spring has settled by then
  function frames(j) {
    var out = [];
    var n = Math.round(SPAN / STEP);
    for (var k = 0; k <= n; k++) {
      var lt = k * STEP;
      var p = k === n ? 1 : spring(lt);
      out.push({
        offset: k / n,
        opacity: Math.min(1, lt / 0.2),
        transform: 'translateY(' + (-220 * (1 - p)).toFixed(2) + 'px) scale(' + (0.4 + 0.6 * p).toFixed(4) + ') rotate(' + ((j % 2 ? 40 : -40) * (1 - p)).toFixed(2) + 'deg)'
      });
    }
    return out;
  }
  function settle(node) {
    node.style.transform = 'none';
    node.style.opacity = '1';
  }
  function dropIn() {
    if (letters[0].animate) {
      letters.forEach(function (node, j) {
        var anim;
        try {
          anim = node.animate(frames(j), { duration: SPAN * 1000, delay: (0.05 + j * 0.07) * 1000, easing: 'linear', fill: 'both' });
        } catch (e) { settle(node); return; }
        running++;
        anim.onfinish = function () { settle(node); anim.cancel(); if (--running <= 0) land(); };
      });
    } else {
      letters.forEach(settle); // a browser without Web Animations (none that runs WebGPU): the logo just shows
    }
  }
  if (!still) dropIn();
  if (still || running <= 0) land();
  try { root.setAttribute('data-evani-loader', 'shown'); } catch (e) { /* old browser */ }

  // ---- Progress ----
  var shown = resumed ? Math.min(0.95, Math.max(0, Number(resumed.shown) || 0)) : 0; // what the bar shows
  var shownQ = -1; // the same in tenths of a percent, as last written
  var shownPct = 0;
  var target = shown; // where it is heading
  var manual = false; // a host or the game reports its own progress
  var finished = false;
  var pageLoaded = doc.readyState === 'complete';
  var lastFile = t0;
  var files = 0;
  var gone = false;
  var readyAt = 0; // when the logo had landed and the bar was full
  var holds = 0; // EvaniLoader.hold() calls not yet released: the screen stays while any is open
  var fast = false; // a hold was released: finish the bar briskly
  var bootBusy = false; // the engine's boot group is still downloading
  var staged = false; // a host named a stage: it says when it is ready

  try {
    new PerformanceObserver(function (list) {
      files += list.getEntries().length;
      lastFile = now();
    }).observe({ type: 'resource', buffered: true });
  } catch (e) { /* no observer: the page's load event alone decides */ }
  window.addEventListener('load', function () { pageLoaded = true; lastFile = Math.max(lastFile, now()); });

  function hide() {
    if (gone || failure) return;
    gone = true;
    fill.style.transform = 'translate3d(0,0,0)';
    bar.setAttribute('aria-valuenow', '100');
    overlay.style.opacity = '0';
    overlay.style.pointerEvents = 'none';
    setTimeout(function () {
      if (failure) return;
      if (overlay.parentNode) overlay.parentNode.removeChild(overlay);
      try { root.setAttribute('data-evani-loader', 'done'); } catch (e) { /* old browser */ }
      try { doc.dispatchEvent(new Event('evani-loader-done')); } catch (e) { /* old browser */ }
    }, reduced ? 0 : 480);
  }

  // The engine's boot group, from <html data-evani-boot="done/total">: the starting band.
  function boot() {
    var m = /^(\d+)\/(\d+)$/.exec(root.getAttribute('data-evani-boot') || '');
    if (!m || +m[2] <= 0) { bootBusy = false; return; }
    var f = Math.min(1, +m[1] / +m[2]);
    bootBusy = f < 1;
    target = Math.max(target, STAGES.starting[0] + (STAGES.starting[1] - STAGES.starting[0]) * f);
  }

  function tick() {
    if (gone || failure) return;
    var t = now();
    var age = t - t0;
    boot();
    if (!manual) {
      // Follows the page: creeps up while files arrive, waits near the end until the page has loaded and gone quiet.
      var guess = 0.85 * (1 - Math.exp(-age / 2500)) + Math.min(0.05, files * 0.004);
      if (pageLoaded) guess = Math.max(guess, 0.9);
      target = Math.max(target, Math.min(0.95, guess));
      if (pageLoaded && t - lastFile > QUIET_MS && holds <= 0 && !bootBusy) { target = 1; finished = true; }
    }
    if (age > GIVE_UP_MS) {
      // A game that never started (its download hung somewhere nothing else noticed): say so, never an empty page.
      if (!started()) return fail({ code: 'stalled', title: 'Couldn’t load the game', reason: 'The download stopped responding. Your connection may be slow or busy: try again in a moment.', details: 'the game did not start within ' + Math.round(GIVE_UP_MS / 1000) + ' s' });
      target = 1; finished = true;
    }
    shown += (target - shown) * (reduced ? 1 : fast ? 0.35 : 0.14);
    if (target - shown < 0.002) shown = target;
    var q = Math.round(shown * 1000); // tenths of a percent: write the bar only when it moved
    if (q !== shownQ) {
      shownQ = q;
      fill.style.transform = 'translate3d(' + ((q / 10) - 100).toFixed(1) + '%,0,0)';
      var pct = Math.round(shown * 100);
      if (pct !== shownPct) { shownPct = pct; bar.setAttribute('aria-valuenow', String(pct)); }
    }
    // The logo lands before the screen goes (up to 4 s: a stalled start never holds the game back for long).
    var settled = still || running <= 0 || age > 4000;
    // Fades only once the finished picture (every letter landed, bar full) has been up for HOLD_MS: a fast load
    // waits for the entrance instead of cutting it short.
    if (finished && shown >= 0.999 && settled) {
      if (!readyAt) readyAt = t;
      if (t - readyAt >= HOLD_MS) return hide();
    }
    setTimeout(tick, 33);
  }
  tick();

  // ---- When the game cannot run ----
  var failure = null; // the reason shown (the first wins)
  var gameStarted = false;
  window.addEventListener('TrunkApplicationStarted', function () { gameStarted = true; });
  function started() {
    var e = window.__engine;
    return gameStarted || !!(e && e.started);
  }
  // The reason screen: this loader's own screen (back on the page if it had gone), the bar swapped for the reason,
  // its details and a Try again button. Text only (textContent): a reason never carries markup.
  function fail(o) {
    if (failure) return;
    if (typeof o === 'string') o = { reason: o };
    o = o || {};
    failure = {
      code: String(o.code || 'stopped').slice(0, 40),
      title: String(o.title || 'The game can’t start').slice(0, 120),
      reason: String(o.reason || 'Something stopped the game from starting.').slice(0, 600),
      details: String(o.details || '').slice(0, 600)
    };
    finished = false;
    gone = false;
    if (letters[0].getAnimations) letters.forEach(function (n) { n.getAnimations().forEach(function (a) { a.cancel(); }); });
    letters.forEach(settle);
    logo.style.fontSize = 'clamp(44px, min(11vw, 14vh), 130px)';
    barWrap.style.display = 'none';
    handleEl.style.display = 'none';
    stageEl.style.display = 'none';
    titleEl.textContent = failure.title;
    titleEl.style.marginTop = '22px';
    var box = el('div', 'display:flex;flex-direction:column;align-items:center;gap:12px;margin-top:14px;max-width:min(36em, 92vw);');
    box.id = 'evani-message';
    box.setAttribute('role', 'alert');
    box.appendChild(el('p', 'margin:0;font:600 clamp(15px, 1.7vw, 19px)/1.45 ' + BODY + ';color:' + INK + ';', failure.reason));
    if (failure.details) box.appendChild(el('p', 'margin:0;max-width:min(44em, 92vw);font:500 13px/1.4 ui-monospace, Consolas, monospace;color:#4a4a4a;overflow-wrap:anywhere;', failure.details));
    if (o.retry !== false) {
      // The button's hard shadow is a plain box-shadow: this screen shows once, so a first-use stall does not matter.
      var again = el('button', 'margin-top:8px;padding:10px 30px;border:3px solid ' + INK + ';border-radius:999px;background:#ff4fa3;color:' + INK + ';' +
        'font:800 clamp(16px, 1.8vw, 20px)/1.2 ' + BODY + ';cursor:pointer;box-shadow:4px 4px 0 ' + INK + ';', 'Try again');
      again.type = 'button';
      again.onclick = function () { again.disabled = true; again.textContent = 'Loading…'; location.reload(); };
      box.appendChild(again);
    }
    overlay.appendChild(box);
    overlay.setAttribute('role', 'alert');
    overlay.setAttribute('aria-label', failure.title);
    overlay.style.justifyContent = 'safe center';
    overlay.style.overflow = 'auto';
    overlay.style.cursor = 'default';
    overlay.style.pointerEvents = 'auto';
    overlay.style.opacity = '1';
    overlay.style.transition = 'none';
    if (!overlay.parentNode) (doc.body || root).appendChild(overlay);
    try { root.setAttribute('data-evani-loader', 'failed'); root.setAttribute('data-evani-fail', failure.code); } catch (e) { /* old browser */ }
    try { if (doc.exitPointerLock) doc.exitPointerLock(); } catch (e) { /* none held */ }
    try { console.error('evani: ' + failure.title + ': ' + failure.reason + (failure.details ? ' (' + failure.details + ')' : '')); } catch (e) { /* no console */ }
  }

  function finish() {
    if (gone || failure) return;
    manual = true;
    target = 1;
    finished = true;
  }

  var api = window.EvaniLoader = {
    version: 3,
    title: title,
    landed: landed,
    resumed: !!resumed,
    // How far loading has got, 0 to 1. Once called, the game leads: the screen stays until 1 or done().
    progress: function (f) {
      f = Number(f);
      if (gone || !isFinite(f)) return;
      manual = true;
      target = Math.max(target, Math.min(1, Math.max(0, f)));
      if (target >= 1) finished = true;
    },
    // A named stage (STAGES above), how far inside it (0 to 1, optional) and optional plain words.
    // Once called, the host leads: the screen stays until 'ready' or done().
    stage: function (name, fraction, label) {
      if (gone) return;
      name = String(name || '');
      if (name === 'ready' || name === 'done') return finish();
      staged = true;
      var band = STAGES[name];
      var f = Number(fraction);
      if (!isFinite(f)) f = 0;
      f = Math.min(1, Math.max(0, f));
      manual = true;
      if (band) target = Math.max(target, band[0] + (band[1] - band[0]) * f);
      var words = typeof label === 'string' && label ? label : band ? band[2] : name;
      stageEl.textContent = String(words).slice(0, 120);
      stageEl.style.display = '';
    },
    // Keeps the screen up (it still follows the page) until the returned function is called: for a game
    // that starts its engine late, so the screen does not fade away on an empty canvas. Never longer than 60 s.
    hold: function () {
      if (gone) return function () {};
      var open = true;
      holds++;
      // The last release means the game is drawing (the smooth start's hold): the screen goes, without waiting for
      // background downloads (a game's later groups can stream for minutes). A host that named a stage still leads.
      return function () { if (!open) return; open = false; holds--; if (holds <= 0) { fast = true; if (!staged) finish(); } };
    },
    // The world is ready.
    done: finish,
    // A short line under the title ('Trying again…'), without taking the lead of the bar.
    note: function (text) {
      if (gone || failure) return;
      stageEl.textContent = String(text || '').slice(0, 120);
      stageEl.style.display = text ? '' : 'none';
    },
    // The game cannot run: the reason screen (see the header). The first failure wins.
    fail: fail,
    failed: function () { return failure; },
    // This tab is about to load the game page: that page's loader carries on from here.
    handoff: function () {
      try { sessionStorage.setItem(HANDOFF, JSON.stringify({ at: Date.now(), shown: shown })); } catch (e) { /* no storage */ }
    }
  };

  // The engine's start-up script and the engine itself show their reasons through this one screen.
  window.EvaniFail = fail;

  // A parent frame (a host that frames the game) feeds stages with postMessage.
  window.addEventListener('message', function (e) {
    var m = e.data && e.data.evaniLoader;
    if (e.source !== window.parent || !m || typeof m !== 'object') return;
    if (m.stage) api.stage(m.stage, m.fraction, m.label);
    else if (m.progress !== undefined) api.progress(m.progress);
  });
})();
