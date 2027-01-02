// Passt die Chat-Oberfläche von llama.cpp an: Farben von Kolk und die wichtigsten Texte auf Deutsch.
(() => {
  // Die Oberfläche leitet alle Flächen aus einer Reihe von Grautönen ab. Hier wird die ganze Reihe blau, sonst bleiben schwarze Ränder stehen.
  const css = `:root,.dark{--neutral-50:oklch(97% 0.008 245);--neutral-100:oklch(94% 0.012 245);--neutral-150:oklch(91% 0.016 245);--neutral-200:oklch(88% 0.05 245);--neutral-300:oklch(84% 0.03 245);--neutral-400:oklch(74% 0.045 245);--neutral-500:oklch(60% 0.06 245);--neutral-600:oklch(47% 0.065 245);--neutral-700:oklch(39% 0.065 245);--neutral-750:oklch(32% 0.055 245);--neutral-800:oklch(28.5% 0.05 245);--neutral-900:oklch(23.5% 0.045 245);--neutral-925:oklch(18.5% 0.04 245);--neutral-950:oklch(16% 0.035 245);--green-450:#5ab4f5;--green-550:#2f8fd6;--green-650:#1b75bb;--line-default:#2b5f86;--line-field:#2b5f86;--brand-ink:#001d33}
    html,body{background:#011627!important}:root,.dark{--surface-page:#011627}
    .chat-message-user .info{display:none!important}.chat-message-user .justify-between>.right-0{opacity:0!important}.chat-message-user:hover .justify-between>.right-0,.chat-message-user:focus-within .justify-between>.right-0{opacity:1!important}
    button[type=submit]{background:#1c74b6!important;color:#fff!important}button[type=submit]:hover{background:#2484ca!important}
    aside[class*="--sidebar-reveal"]{display:none!important}.sidebar-reveal-pin-top:is(.left-4,.left-16){display:none!important}.cm-placeholder{font-size:0}.cm-placeholder::after{content:"Nachricht schreiben …";font-size:1rem;color:#a9c4d8}
    .kolk-save{font-size:13px;color:var(--fg-muted);padding:2px 8px;border-radius:6px;margin-left:4px;cursor:pointer}.kolk-save:hover{color:var(--fg-default);background:var(--neutral-800)}.kolk-menu{position:fixed;z-index:9999;background:var(--neutral-900);border:1px solid #2b5f86;border-radius:10px;padding:4px;display:flex;flex-direction:column;box-shadow:0 8px 24px #0006}.kolk-menu button{padding:7px 18px 7px 12px;text-align:left;font-size:14px;border-radius:7px;cursor:pointer}.kolk-menu button:hover{background:var(--neutral-700)}`;
  const texts = { 'Hello there': 'Womit kann ich helfen?', 'Type a message or upload files to get started': 'Das Modell läuft auf diesem PC. Dateien kannst du einfach ins Fenster ziehen.', 'New chat': 'Neuer Chat', 'Search': 'Suchen', 'Settings': 'Einstellungen', 'Recent conversations': 'Letzte Unterhaltungen', 'ki': 'Kolk', 'Theme': 'Farben', 'Send message on Enter': 'Mit Enter senden', 'When off, Enter adds a new line and Ctrl/Cmd + Enter sends.': 'Ausgeschaltet macht Enter eine neue Zeile, gesendet wird mit Strg + Enter.', 'Show statistics': 'Tempo anzeigen', 'Speed and token counts under each reply.': 'Token und Tempo unter jeder Antwort.', 'System message': 'Anweisung an die KI', 'Tells the model how to respond.': 'Sagt der KI, wie sie antworten soll.', 'Show advanced settings': 'Erweiterte Einstellungen', 'Reasoning': 'Überlegungen', 'Reasoning...': 'Überlegt …', 'Copy': 'Kopieren', 'Edit': 'Bearbeiten', 'Regenerate': 'Neu antworten', 'Continue': 'Weiterschreiben', 'Fork conversation': 'Ab hier abzweigen', 'Fork': 'Abzweigen', 'Share': 'Teilen', 'Delete': 'Löschen', 'Cancel': 'Abbrechen', 'Save': 'Speichern', 'Processing...': 'Liest …', 'Generating...': 'Schreibt …', 'Images': 'Bilder', 'Files': 'Dateien', 'Text Files': 'Textdateien', 'PDF Files': 'PDF-Dateien', 'Add files': 'Dateien anhängen', 'System Message': 'Anweisung an die KI', 'Off': 'Aus', 'Low': 'Kurz', 'Medium': 'Mittel', 'High': 'Lang', 'Max': 'Maximal', 'Allow once': 'Einmal erlauben', 'Deny': 'Ablehnen', 'Always allow': 'Immer erlauben', 'in progress': 'läuft', 'Tools': 'Werkzeuge', 'Arguments': 'Anfrage', 'Result': 'Ergebnis', 'Output': 'Ergebnis', 'Input': 'Anfrage' };
  // Die Rückfrage vor Websuche und Webabruf
  const netz = [[/Allow use of/, 'Darf die KI das nutzen:'], [/Always allow all tools from Internet/, 'Internet immer erlauben'], [/Always allow (?=Internet_web)/, 'Immer erlauben: '], [/^(\s*)Using (?=Internet_web)/, '$1'], [/^(\s*)Used (?=Internet_web)/, '$1'], [/Used (\d+) tools?/, (_, n) => n === '1' ? '1 Werkzeug benutzt' : n + ' Werkzeuge benutzt'], [/Internet_web_suche/, 'Websuche'], [/Internet_web_lesen/, 'Webseite lesen']];
  const fix = n => {
    if (n.nodeType !== 3) { n.childNodes.forEach(fix); return; }
    const t = texts[n.data.trim().replace(/\s+/g, ' ')];
    const k = /^(\d[\d.,]*) tokens$/.exec(n.data.trim()); if (k) { n.data = k[1] + ' Token'; return; }
    const wort = n.data.trim(); if (wort === 'Internet_web_suche' || wort === 'Internet_web_lesen') { n.data = wort.endsWith('suche') ? 'Websuche' : 'Webseite lesen'; return; } if (wort === 'tool' && n.parentElement?.closest('[role=menuitem]')) { n.data = ''; return; }
    if (/Internet|tool|^\s*from\s*$|Allow/.test(n.data) && !n.parentElement?.closest('.markdown-content,pre,code,textarea,.cm-editor')) { const v = netz.reduce((s, [r, z]) => s.replace(r, z), n.data); if (v !== n.data) { n.data = v; return; } if (wort === 'from' && /Darf die KI|Allow use of/.test(n.parentElement.parentElement.textContent)) { n.data = ' im '; return; } }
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
      try {
        const b = JSON.parse(o.body), eigen = window.kolkAnweisung; // Eigene Anweisungen aus den Kolk-Einstellungen
        if (eigen && Array.isArray(b.messages)) { const m = b.messages[0]; if (m?.role === 'system' && typeof m.content === 'string') m.content = eigen + '\n\n' + m.content; else b.messages.unshift({ role: 'system', content: eigen }); o = { ...o, body: JSON.stringify(b) }; }
        if (await shorten(b)) { o = { ...o, body: JSON.stringify(b) }; note(); }
      } catch (e) { console.warn('Kürzen nicht möglich', e); }
    return send(url, o);
  };
  // Word, Excel und PowerPoint: Kolk liest die Datei und hängt ihren Inhalt als Text an. PDF und Bilder kann die Oberfläche selbst.
  const say = t => { const d = document.createElement('div'); d.textContent = t; d.style.cssText = 'position:fixed;top:12px;left:50%;transform:translateX(-50%);max-width:80%;background:#00406e;color:#fff;padding:8px 16px;border-radius:8px;font-size:14px;z-index:9999'; document.body.append(d); setTimeout(() => d.remove(), 9000); };
  const office = async files => {
    const dt = new DataTransfer(); let max = 60000; try { const c = (await (await send('./props')).json()).default_generation_settings.n_ctx; max = Math.floor(c * 1.6); } catch {}
    for (const f of files) {
      if (!KolkOffice.kind(f.name)) { dt.items.add(f); continue; }
      try {
        let t = await KolkOffice.read(f.name, new Uint8Array(await f.arrayBuffer())); if (!t) t = '(Die Datei enthält keinen Text.)';
        if (t.length > max) { const all = t.length; t = t.slice(0, max); t = t.slice(0, t.lastIndexOf('\n') + 1 || max) + `\n[UNVOLLSTÄNDIG: Hier stehen nur die ersten ${Math.round(max / all * 100)} % der Datei.]`; say(`„${f.name}“ ist zu lang für das Gedächtnis der KI. Sie sieht nur die ersten ${Math.round(max / all * 100)} %.`); }
        dt.items.add(new File([`Inhalt der Datei „${f.name}“:\n\n${t}`], f.name + '.txt', { type: 'text/plain' }));
      } catch (e) { say(`„${f.name}“: ${e.message}`); }
    }
    return dt;
  };
  const has = l => [...(l || [])].some(f => KolkOffice.kind(f.name));
  addEventListener('change', async e => { const i = e.target; if (i.type !== 'file' || !e.isTrusted && i.kolk || !has(i.files)) return; e.stopImmediatePropagation(); const dt = await office([...i.files]); if (!dt.files.length) { i.value = ''; return; } i.kolk = 1; i.files = dt.files; i.dispatchEvent(new Event('change', { bubbles: true })); i.kolk = 0; }, true);
  for (const k of ['drop', 'paste']) addEventListener(k, async e => {
    const d = e.dataTransfer || e.clipboardData; if (!has(d?.files)) return; e.preventDefault(); e.stopImmediatePropagation(); const at = e.target.closest?.('.cm-editor')?.parentElement ?? e.target, dt = await office([...d.files]);
    // Ohne passende Dateien trotzdem ein Ende melden, sonst bleibt die Ablagefläche stehen.
    if (k === 'drop') return at.dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: dt }));
    const i = [...document.querySelectorAll('input[type=file]')].pop(); if (i && dt.files.length) { i.files = dt.files; i.dispatchEvent(new Event('change', { bubbles: true })); }
  }, true);
  // Antworten als Word-, Excel- oder PowerPoint-Datei speichern
  const md = n => {
    const line = x => [...x.childNodes].map(c => c.nodeType === 3 ? c.data : c.nodeType !== 1 || /^(BUTTON|SVG|STYLE)$/i.test(c.tagName) ? '' : c.matches('.katex') ? c.querySelector('annotation')?.textContent ?? '' : /^(STRONG|B)$/.test(c.tagName) ? `**${line(c).trim()}**` : /^(EM|I)$/.test(c.tagName) ? `*${line(c).trim()}*` : c.tagName === 'CODE' ? '`' + c.textContent + '`' : c.tagName === 'BR' ? ' ' : /^(UL|OL)$/.test(c.tagName) ? '' : line(c)).join('');
    const list = (l, d) => [...l.children].flatMap((li, i) => ['  '.repeat(d) + (l.tagName === 'OL' ? `${i + 1}. ` : '- ') + line(li).replace(/\s+/g, ' ').trim(), ...[...li.children].filter(c => /^(UL|OL)$/.test(c.tagName)).flatMap(c => list(c, d + 1))]);
    return [...n.children].flatMap(c => { const t = c.tagName; if (/^H[1-6]$/.test(t)) return ['#'.repeat(+t[1]) + ' ' + line(c).trim(), '']; if (/^(UL|OL)$/.test(t)) return [...list(c, 0), '']; if (t === 'P') return [line(c).replace(/\s+/g, ' ').trim(), '']; if (t === 'HR') return ['---', '']; if (t === 'BLOCKQUOTE') return ['> ' + line(c).replace(/\s+/g, ' ').trim(), '']; if (t === 'TABLE') { const r = [...c.rows].map(r => '| ' + [...r.cells].map(x => line(x).replace(/\s+/g, ' ').replace(/\|/g, '/').trim()).join(' | ') + ' |'); return [r[0], '|' + ' --- |'.repeat(c.rows[0].cells.length), ...r.slice(1), '']; } const pre = t === 'PRE' ? c : !c.querySelector('p,ul,ol,table,h1,h2,h3') && c.querySelector('pre'); if (pre) return ['```', pre.textContent.replace(/\n$/, ''), '```', '']; return /^(BUTTON|STYLE)$/.test(t) ? [] : md(c).split('\n'); }).join('\n');
  };
  const store = async (text, ext) => {
    try {
      if (ext === 'xlsx') { if (!/^\|/m.test(text)) return say('Für Excel braucht die Antwort eine Tabelle. Bitte die KI um eine Tabelle.'); text = text.split('\n').filter(l => /^(\||#)/.test(l) || !l.trim()).join('\n').replace(/(^|\n)#[^\n]*\n(?=\s*(#|$))/g, '$1'); }
      const name = ((/^#+\s+(.+)$/m.exec(text)?.[1] ?? document.title.replace(/ - [^-]*$/, '')).replace(/[*`\\/:?"<>|]/g, '').trim().slice(0, 60) || 'Antwort') + '.' + ext;
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([await KolkOffice.create(name, text)])); a.download = name; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 60000);
    } catch (e) { say(e.message); }
  };
  const saver = () => { for (const c of document.querySelectorAll('button[aria-label="Copy"]')) {
    if (c.parentElement.querySelector('.kolk-save')) continue; let box = c; while (box && !box.querySelector('.markdown-content')) box = box.parentElement; if (!box || box.querySelectorAll('button[aria-label="Copy"]').length > 1 || !box.querySelector('button[aria-label="Regenerate"]')) continue;
    const b = document.createElement('button'); b.type = 'button'; b.className = 'kolk-save'; b.textContent = 'Speichern als …'; b.onclick = e => {
      e.stopPropagation(); document.querySelector('.kolk-menu')?.remove(); const m = document.createElement('div'); m.className = 'kolk-menu'; const r = b.getBoundingClientRect(); m.style.left = r.left + 'px'; m.style[r.top > 170 ? 'bottom' : 'top'] = (r.top > 170 ? innerHeight - r.top + 6 : r.bottom + 6) + 'px';
      for (const [t, x] of [['Word', 'docx'], ['Excel', 'xlsx'], ['PowerPoint', 'pptx']]) { const i = document.createElement('button'); i.type = 'button'; i.textContent = t; i.onclick = () => store([...box.querySelectorAll('.markdown-content')].filter(n => !n.parentElement.closest('.markdown-content')).map(md).join('\n'), x); m.append(i); }
      document.body.append(m); setTimeout(() => addEventListener('click', () => m.remove(), { once: true }));
    }; c.parentElement.append(b);
  } };
  setInterval(saver, 700);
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
      // Ein Chat von der Startseite heißt sonst nur "Chat" mit Datum. Die erste Frage sagt mehr.
      for (const c of all) if (/^Chat \d/.test(c.name)) {
        const m = await db('readonly', (t, done) => { t.objectStore('messages').index('convId').getAll(c.id).onsuccess = e => done(e.target.result); }), q = m.filter(x => x.role === 'user').sort((a, b) => a.timestamp - b.timestamp)[0]?.content;
        const n = typeof q === 'string' && q.replace(/\s+/g, ' ').trim(); if (n) { c.name = n.length > 60 ? n.slice(0, 57).trimEnd() + ' …' : n; await db('readwrite', t => { const s = t.objectStore('conversations'); s.get(c.id).onsuccess = e => { if (e.target.result) s.put({ ...e.target.result, name: c.name }); }; }); }
      }
      const chats = all.sort((a, b) => b.lastModified - a.lastModified).slice(0, 200).map(c => ({ id: c.id, name: c.name, zeit: c.lastModified })), s = JSON.stringify(chats);
      if (s !== last) { last = s; window.ipc?.postMessage(JSON.stringify({ chats })); }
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
