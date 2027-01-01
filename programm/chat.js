// Passt die Chat-Oberfläche von llama.cpp an: Farben von Kolk und die wichtigsten Texte auf Deutsch.
(() => {
  const css = `:root,.dark{--background:#001626;--card:#00243c;--popover:#00243c;--muted:#00304f;--secondary:#00304f;--accent:#00406e;--sidebar:#001d33;--sidebar-accent:#00304f;--border:#0d4166;--input:#0d4166;--primary:#9ad3fa;--primary-foreground:#001626;--ring:#1b75bb;--muted-foreground:#a9c4d8}
    body{background:#001626}.cm-placeholder{font-size:0}.cm-placeholder::after{content:"Nachricht schreiben …";font-size:1rem;color:#a9c4d8}`;
  const texts = { 'Hello there': 'Womit kann ich helfen?', 'Type a message or upload files to get started': 'Alles bleibt auf diesem PC. Dateien kannst du einfach ins Fenster ziehen.', 'New chat': 'Neuer Chat', 'Search': 'Suchen', 'Settings': 'Einstellungen', 'Recent conversations': 'Letzte Unterhaltungen', 'ki': 'Kolk' };
  const fix = n => {
    if (n.nodeType !== 3) { n.childNodes.forEach(fix); return; }
    const t = texts[n.data.trim().replace(/\s+/g, ' ')];
    if (t && !n.parentElement?.closest('.markdown-content,pre,code,textarea,.cm-editor')) n.data = t;
  };
  const go = () => {
    const s = document.createElement('style'); s.textContent = css; document.head.append(s); fix(document.body);
    new MutationObserver(l => l.forEach(m => m.type === 'childList' ? m.addedNodes.forEach(fix) : fix(m.target))).observe(document.body, { childList: true, characterData: true, subtree: true });
  };
  document.readyState === 'loading' ? addEventListener('DOMContentLoaded', go) : go();
})();
