// Passt die Chat-Oberfläche von llama.cpp an: Farben von Kolk und die wichtigsten Texte auf Deutsch.
(() => {
  const css = `:root,.dark{--background:#001626;--card:#00243c;--popover:#00243c;--muted:#00304f;--secondary:#00304f;--accent:#00406e;--sidebar:#001d33;--sidebar-accent:#00304f;--border:#0d4166;--input:#0d4166;--primary:#9ad3fa;--primary-foreground:#001626;--ring:#1b75bb;--muted-foreground:#a9c4d8}
    aside[class*="--sidebar-reveal"]{display:none!important}[data-slot="input-area"]{background:#0b2a42!important}[role="dialog"]{background:#00243c!important}body{background:#001626}.cm-placeholder{font-size:0}.cm-placeholder::after{content:"Nachricht schreiben …";font-size:1rem;color:#a9c4d8}`;
  const texts = { 'Hello there': 'Womit kann ich helfen?', 'Type a message or upload files to get started': 'Alles bleibt auf diesem PC. Dateien kannst du einfach ins Fenster ziehen.', 'New chat': 'Neuer Chat', 'Search': 'Suchen', 'Settings': 'Einstellungen', 'Recent conversations': 'Letzte Unterhaltungen', 'ki': 'Kolk', 'Theme': 'Farben', 'Send message on Enter': 'Mit Enter senden', 'When off, Enter adds a new line and Ctrl/Cmd + Enter sends.': 'Ausgeschaltet macht Enter eine neue Zeile, gesendet wird mit Strg + Enter.', 'Show statistics': 'Tempo anzeigen', 'Speed and token counts under each reply.': 'Token und Tempo unter jeder Antwort.', 'System message': 'Anweisung an die KI', 'Tells the model how to respond.': 'Sagt der KI, wie sie antworten soll.', 'Show advanced settings': 'Erweiterte Einstellungen' };
  const fix = n => {
    if (n.nodeType !== 3) { n.childNodes.forEach(fix); return; }
    const t = texts[n.data.trim().replace(/\s+/g, ' ')];
    if (t && !n.parentElement?.closest('.markdown-content,pre,code,textarea,.cm-editor')) n.data = t;
  };
  // Lange Chats: llama.cpp bricht ab, sobald der Verlauf nicht mehr in den Kontext passt. Deshalb fallen vorher die ältesten Nachrichten weg.
  const send = window.fetch.bind(window);
  const note = () => {
    if (document.getElementById('kolk-note')) return;
    const d = document.createElement('div'); d.id = 'kolk-note'; d.textContent = 'Der Chat ist sehr lang. Die ältesten Nachrichten kennt die KI nicht mehr.';
    d.style.cssText = 'position:fixed;top:12px;left:50%;transform:translateX(-50%);background:#00406e;color:#fff;padding:8px 16px;border-radius:8px;font-size:14px;z-index:9999'; document.body.append(d); setTimeout(() => d.remove(), 8000);
  };
  const text = m => typeof m.content === 'string' ? m.content : (m.content || []).map(p => p.text || '').join('\n');
  const media = m => Array.isArray(m.content) ? m.content.filter(p => p.type !== 'text').length * 1200 : 0;
  const shorten = async body => {
    const ctx = (await (await send('./props')).json()).default_generation_settings.n_ctx, room = ctx - Math.min(8192, ctx / 4);
    if (body.messages.reduce((n, m) => n + text(m).length + media(m) * 4, 0) < room) return false;
    const size = await Promise.all(body.messages.map(async m => 12 + media(m) + (await (await send('./tokenize', { method: 'POST', body: JSON.stringify({ content: text(m) + (m.reasoning_content || '') + JSON.stringify(m.tool_calls || '') }) })).json()).tokens.length));
    let sum = size.reduce((a, b) => a + b, 0), cut = false; const first = body.messages[0].role === 'system' ? 1 : 0;
    // Immer bis zur nächsten Nutzernachricht kürzen, damit Frage und Antwort zusammenbleiben.
    while (sum > room && body.messages.slice(first + 1).some(m => m.role === 'user')) do { sum -= size.splice(first, 1)[0]; body.messages.splice(first, 1); cut = true; } while (body.messages[first].role !== 'user');
    return cut;
  };
  window.fetch = async (url, o) => {
    if (o?.method === 'POST' && typeof o.body === 'string' && String(url.url || url).includes('/chat/completions'))
      try { const b = JSON.parse(o.body); if (await shorten(b)) { o = { ...o, body: JSON.stringify(b) }; note(); } } catch (e) { console.warn('Kürzen nicht möglich', e); }
    return send(url, o);
  };
  const go = () => {
    const s = document.createElement('style'); s.textContent = css; document.head.append(s); fix(document.body);
    new MutationObserver(l => l.forEach(m => m.type === 'childList' ? m.addedNodes.forEach(fix) : fix(m.target))).observe(document.body, { childList: true, characterData: true, subtree: true });
  };
  // Die Seitenleiste von Kolk zeigt die Chats. Gespeichert sind sie hier im Browser-Speicher.
  const db = (mode, work) => new Promise((ok, no) => { const q = indexedDB.open('LlamaUi'); q.onerror = no; q.onupgradeneeded = () => { q.transaction.abort(); no(); }; q.onsuccess = () => { const d = q.result; try { const t = d.transaction(['conversations', 'messages'], mode); let out; work(t, x => out = x); t.oncomplete = () => { d.close(); ok(out); }; t.onerror = () => { d.close(); no(t.error); }; } catch (e) { d.close(); no(e); } }; });
  let last = '';
  const tell = async () => {
    try {
      const all = await db('readonly', (t, done) => { t.objectStore('conversations').getAll().onsuccess = e => done(e.target.result); });
      const chats = all.sort((a, b) => b.lastModified - a.lastModified).slice(0, 200).map(c => ({ id: c.id, name: c.name })), s = JSON.stringify(chats);
      if (s !== last) { last = s; window.chrome?.webview?.postMessage({ chats }); }
    } catch {}
  };
  setInterval(tell, 1500); tell();
  window.kolk = {
    settings(n = 20) { const b = document.querySelector('aside button[aria-label="Settings"]'); if (b) b.click(); else if (n) setTimeout(() => kolk.settings(n - 1), 250); },
    async rename(id, name) { await db('readwrite', t => { const s = t.objectStore('conversations'); s.get(id).onsuccess = e => { if (e.target.result) s.put({ ...e.target.result, name }); }; }); if (location.hash.includes(id)) location.reload(); tell(); },
    async remove(id) { await db('readwrite', t => { t.objectStore('conversations').delete(id); const m = t.objectStore('messages'); m.index('convId').getAllKeys(id).onsuccess = e => e.target.result.forEach(k => m.delete(k)); }); if (location.hash.includes(id)) location.replace('./#/'); tell(); },
  };
  document.readyState === 'loading' ? addEventListener('DOMContentLoaded', go) : go();
})();
