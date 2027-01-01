// Kolk-Name und Kolk-Schriftzug im Fenster von Kolk Code. Die Oberfläche darunter ist OpenCode, siehe LIZENZEN.md.
// Passt etwas nach einem Update nicht mehr, bleibt die Oberfläche unverändert und läuft normal weiter.
(() => {
  try {
    const key = "opencode.global.dat:rune.settings";
    if (!localStorage[key]) localStorage[key] = JSON.stringify({ theme: "nightowl", appearance: "dark" });
  } catch {}

  // Texte. Dateinamen, Befehle und die Lizenzhinweise des Herstellers bleiben, wie sie sind.
  const text = (s) => /Anomaly|Open-Source|open source/i.test(s) ? s : s.replace(/OpenCode(?! (?:Go|Console|Zen)\b)/g, "Kolk Code");
  const walk = (x) => typeof x === "string" ? text(x) : Array.isArray(x) ? x.map(walk) : x && typeof x === "object" ? Object.fromEntries(Object.entries(x).map(([k, v]) => [k, walk(v)])) : x;
  const load = window.fetch;
  window.fetch = async function (input, init) {
    const r = await load.call(this, input, init);
    const path = new URL(typeof input === "string" ? input : input.url ?? input, location.href).pathname;
    // Kolk arbeitet nur lokal. Die Liste der Cloud-Anbieter bliebe ohne Funktion.
    if (r.ok && path === "/api/integration") try { return new Response(JSON.stringify({ ...await r.clone().json(), data: [] }), { status: 200, headers: { "content-type": "application/json" } }); } catch { return r; }
    if (!r.ok || !path.startsWith("/i18n/")) return r;
    const raw = await r.clone().text();
    try { return new Response(JSON.stringify(walk(JSON.parse(raw))), { status: 200, headers: { "content-type": "application/json" } }); } catch { return r; }
  };

  // Der Schriftzug besteht aus 40 Rechtecken: x, y, Breite, Höhe. Höhe + 128 heißt blasse Farbe.
  const old = [0, 6, 24, 6, 0, 12, 6, 24, 18, 12, 6, 24, 6, 30, 12, 6], pale = 128;
  const k = (x) => [[x, 0, 6, 36], [x + 6, 18, 12, 6], [x + 18, 6, 6, 12], [x + 18, 24, 6, 12]];
  const o = (x) => [[x, 6, 24, 6], [x, 12, 6, 24], [x + 18, 12, 6, 24], [x + 6, 30, 12, 6], [x + 6, 18, 12, 12 + pale]];
  const c = (x) => [[x, 6, 24, 6], [x, 12, 6, 18], [x, 30, 24, 6], [x + 6, 18, 18, 12 + pale]];
  const d = (x) => [[x, 6, 18, 6], [x + 18, 0, 6, 36], [x, 12, 6, 24], [x + 6, 30, 12, 6], [x + 6, 18, 12, 12 + pale]];
  const e = (x) => [[x, 6, 24, 6], [x, 12, 6, 24], [x + 18, 12, 6, 12], [x + 6, 18, 12, 6], [x + 6, 30, 18, 6], [x + 6, 24, 18, 6 + pale]];
  const logo = [...k(3), ...o(33), [63, 0, 6, 36], ...k(75), ...c(117), ...o(147), ...d(177), ...e(207)];
  while (logo.length < 40) logo.push([0, 0, 0, 0]);
  // Die Rückfragen vor Änderungen stehen fest auf Englisch im Programm und fehlen in der Sprachdatei. Der deutsche Text darf nicht länger sein als der alte.
  const fragen = [["Edit this file?", "Datei ändern?"], ["Edit these files?", "Dateien ändern?"], ["Read this file?", "Datei lesen?"], ["Read these files?", "Dateien lesen?"], ["Run this command?", "Befehl starten?"], ["Run these commands?", "Befehle starten?"], ["Access this external directory?", "Auf fremden Ordner zugreifen?"], ["Find matching files?", "Dateien suchen?"], ["Search file contents?", "In Dateien suchen?"], ["Fetch this URL?", "Seite abrufen?"], ["Search the web?", "Im Web suchen?"], ["Load this skill?", "Skill laden?"], ["Ask a question?", "Frage stellen?"]];
  const deutsch = (m) => {
    const b = (t) => new TextEncoder().encode(t), suche = (t, von, bis) => { for (let i = m.indexOf(t[0], von); i >= 0 && i < bis; i = m.indexOf(t[0], i + 1)) if (t.every((v, n) => m[i + n] === v)) return i; return -1; };
    const mitte = suche(b(fragen[0][0]), 0, m.length); if (mitte < 0) return;
    for (const [alt, neu] of fragen) { const a = b(alt), i = suche(a, Math.max(0, mitte - 8192), mitte + 8192); if (i >= 0) m.set(b(neu.padEnd(neu.length + a.length - b(neu).length)), i); }
  };
  const patch = (memory) => {
    const m = new Uint8Array(memory.buffer, 0, Math.min(memory.buffer.byteLength, 32 << 20));
    deutsch(m);
    for (let i = m.indexOf(6, 1); i > 0; i = m.indexOf(6, i + 1)) if (old.every((v, n) => m[i - 1 + n] === v)) { m.set(logo.flat(), i - 1); return; }
  };
  for (const name of ["instantiate", "instantiateStreaming"]) {
    const real = WebAssembly[name];
    WebAssembly[name] = async function (source, imports) {
      const r = await real.call(this, source, imports);
      try { const memory = (r.instance ?? r).exports.memory; if (memory && !patch.done) { patch.done = true; patch(memory); } } catch {}
      return r;
    };
  }

  const title = () => { if (document.title.includes("OpenCode")) document.title = text(document.title); };
  addEventListener("DOMContentLoaded", () => { title(); new MutationObserver(title).observe(document.head, { childList: true, subtree: true, characterData: true }); });
})();
