// OpenCode liest sonst bis zu 50 KB auf einmal. Bei kleinem Kontext wäre danach das halbe Gedächtnis voll.
// Hier bekommt jedes Lesen höchstens den Anteil, der zu diesem PC passt. Den Rest liest der Agent abschnittsweise.
import fs from "node:fs";
import path from "node:path";
import { execFile } from "node:child_process";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";
import "../office/office.js";

const config = path.join(path.dirname(fileURLToPath(import.meta.url)), "..", "opencode.json");

function lines(file, offset, max) {
  let size = 0, n = 0;
  for (const line of fs.readFileSync(file, "utf8").split("\n").slice(offset - 1)) {
    size += Buffer.byteLength(line) + 7; // Zeilennummer
    if (size > max) break;
    n++;
  }
  return Math.max(n, 1);
}

KolkOffice.codec.inflate = (u) => new Uint8Array(zlib.inflateRawSync(u));
KolkOffice.codec.deflate = (u) => new Uint8Array(zlib.deflateRawSync(u));

async function pdf(bytes) {
  globalThis.DOMMatrix ??= class {}; globalThis.Path2D ??= class {}; globalThis.ImageData ??= class {};
  const dir = path.join(path.dirname(fileURLToPath(import.meta.url)), "..", "office");
  globalThis.pdfjsWorker ??= await import(path.join(dir, "pdf.worker.min.mjs"));
  const { getDocument } = await import(path.join(dir, "pdf.min.mjs"));
  const doc = await getDocument({ data: bytes, verbosity: 0, isEvalSupported: false, useSystemFonts: false }).promise, out = [];
  for (let n = 1; n <= doc.numPages; n++) {
    let text = "", y = null, end = 0;
    for (const i of (await (await doc.getPage(n)).getTextContent()).items) {
      if (i.str === undefined) continue;
      const [, , , , x, at] = i.transform;
      // Große Lücken in einer Zeile sind meist Tabellenspalten.
      if (y !== null && Math.abs(at - y) > 2 && !text.endsWith("\n")) text += "\n"; else if (y !== null && i.str.trim() && x - end > 12 && !/\s$/.test(text)) text += " | ";
      text += i.str + (i.hasEOL ? "\n" : ""); y = at; end = x + i.width;
    }
    out.push(`# Seite ${n}`, text.trim() || "(kein Text, vermutlich ein eingescanntes Bild)", "");
  }
  await doc.destroy?.();
  return out.join("\n").trim();
}

// Werkzeuge für Word, Excel, PowerPoint und PDF. Vor jedem Schreiben gelten dieselben Freigaben wie bei edit.
function office(ctx, full) {
  const text = (description) => ({ type: "string", description }), num = (description) => ({ type: "number", description });
  const ask = async (c, file, action) => {
    const root = path.resolve(ctx.location?.directory ?? "."), rel = path.relative(root, file), source = { type: "tool", messageID: c.messageID, id: c.id };
    if (rel.startsWith("..") || path.isAbsolute(rel)) await ctx.permission.assert({ sessionID: c.sessionID, agent: c.agent, action: "external_directory", resources: [path.join(path.dirname(file), "*")], source });
    await ctx.permission.assert({ sessionID: c.sessionID, agent: c.agent, action, resources: [rel.replaceAll("\\", "/")], source, metadata: { filepath: file } });
  };
  const images = (c) => async (src) => { const f = full(src); await ask(c, f, "read"); return new Uint8Array(fs.readFileSync(f)); };
  const save = (file, bytes) => {
    if (fs.existsSync(file)) { // Die vorige Fassung bleibt als Sicherung, auch in Ordnern ohne Git.
      const dir = path.join(path.dirname(config), "..", "..", "office-sicherung"); fs.mkdirSync(dir, { recursive: true });
      fs.copyFileSync(file, path.join(dir, new Date().toISOString().slice(0, 19).replace(/[T:]/g, "-") + " " + path.basename(file)));
      for (const old of fs.readdirSync(dir).sort().slice(0, -100)) fs.rmSync(path.join(dir, old), { force: true });
    }
    const tmp = file + ".kolk-neu"; fs.mkdirSync(path.dirname(file), { recursive: true });
    try { fs.writeFileSync(tmp, bytes); fs.renameSync(tmp, file); }
    catch (e) { fs.rmSync(tmp, { force: true }); throw new Error(["EBUSY", "EPERM", "EACCES"].includes(e.code) ? "Die Datei ist gerade in Word, Excel oder PowerPoint geöffnet oder schreibgeschützt. Bitte den Nutzer, sie zu schließen." : e.message); }
  };
  const read = async (file) => { if (!fs.existsSync(file)) throw new Error(missing(file)); const u = new Uint8Array(fs.readFileSync(file)); if (/\.pdf$/i.test(file)) return pdf(u); if (!KolkOffice.kind(file)) throw new Error("office_read liest .docx, .xlsx, .pptx, .odt, .ods, .odp und .pdf. Für andere Dateien gibt es read."); return KolkOffice.read(file, u); };
  const missing = (file) => { let l = []; try { l = fs.readdirSync(path.dirname(file)).filter((f) => KolkOffice.kind(f) || /\.pdf$/i.test(f)).slice(0, 30); } catch {} return `Die Datei ${path.basename(file)} gibt es nicht.` + (l.length ? ` In diesem Ordner liegen: ${l.join(", ")}` : ""); };
  const edit = { type: "object", properties: {
    find: text("Text, der ersetzt wird. Genau wie in der Datei und innerhalb eines Absatzes oder einer Zelle"), replace: text("Neuer Text"), all: { type: "boolean", description: "Alle Fundstellen ersetzen" },
    insert: text("Markdown, das eingefügt wird"), after: text("Text des Absatzes, hinter dem eingefügt wird. Ohne Angabe am Ende"), before: text("Text des Absatzes, vor dem eingefügt wird"), delete: text("Text des Absatzes oder der Tabellenzeile, die wegfällt"),
    row: { type: "array", items: { type: "string" }, description: "Word, PowerPoint: neue Tabellenzeile hinter der Zeile, in der der Text aus after steht" },
    sheet: text("Excel: Name des Blatts"), cell: text("Excel: Zelle wie B3"), value: { type: ["string", "number", "boolean"], description: "Excel: neuer Wert oder Formel wie =SUM(B2:B9)" }, rows: { type: "array", items: { type: "array", items: { type: ["string", "number", "boolean", "null"] } }, description: "Excel: mehrere Zeilen ab cell, ohne cell unter den vorhandenen Daten" }, newSheet: text("Excel: neues Blatt mit diesem Namen, Inhalt in rows"),
    slide: num("PowerPoint: nur diese Folie"), afterSlide: num("PowerPoint: insert hinter dieser Folie"), deleteSlide: num("PowerPoint: diese Folie löschen"),
  } };
  return [
    { name: "office_read", options: { codemode: false }, description: "Liest Word, Excel, PowerPoint, OpenDocument und PDF als Text. Excel zeigt Zeilennummern, Spaltenbuchstaben und Formeln in {…}. Mit search kommen nur die Zeilen mit diesem Wort.",
      input: { type: "object", properties: { path: text("Datei"), offset: num("Ab dieser Zeile weiterlesen"), search: text("Nur Zeilen mit diesem Text") }, required: ["path"] },
      async execute(i, c) {
        const file = full(i.path); await ask(c, file, "read"); let lines = (await read(file)).split("\n").map((l, n) => [n + 1, l]); const total = lines.length;
        if (i.search) { lines = lines.filter(([, l]) => l.toLowerCase().includes(i.search.toLowerCase())); if (!lines.length) return { content: `„${i.search}“ kommt in der Datei nicht vor.` }; } else if (i.offset > 1) lines = lines.slice(i.offset - 1);
        const max = JSON.parse(fs.readFileSync(config, "utf8")).tool_output.max_bytes * 0.9; let size = 0, out = [], last = 0;
        for (const [n, l] of lines) { const t = l.length > max / 2 ? l.slice(0, max / 2) + " …" : l; size += Buffer.byteLength(t) + 1; if (size > max) break; out.push(i.search ? `${n}: ${t}` : t); last = n; }
        if (out.length < lines.length) out.push(`[UNVOLLSTÄNDIG: Die Datei hat ${total} Zeilen, hier endet der Text bei Zeile ${last}. Weiter mit offset ${last + 1} oder gezielt mit search.]`);
        return { content: out.join("\n") || "(Die Datei ist leer.)", metadata: { title: path.basename(file) } };
      } },
    { name: "office_create", options: { codemode: false, permission: "edit" }, description: "Erstellt eine neue .docx, .xlsx oder .pptx aus Markdown. Word: Überschriften, Listen, Tabellen, Bilder ![Text](bild.png). Excel: jede Überschrift # ist ein Blatt, darunter eine Tabelle mit Kopfzeile. Formeln wie =SUM(B2:B5), Zeile 1 ist die Kopfzeile. Zahlen ohne Tausenderpunkt. PowerPoint: jede Überschrift # ist eine Folie, die erste ist die Titelfolie. Höchstens 6 kurze Punkte je Folie.",
      input: { type: "object", properties: { path: text("Neue Datei, Endung .docx, .xlsx oder .pptx"), content: text("Inhalt als Markdown"), overwrite: { type: "boolean", description: "true ersetzt eine vorhandene Datei komplett" } }, required: ["path", "content"] },
      async execute(i, c) { const file = full(i.path); if (fs.existsSync(file) && !i.overwrite) throw new Error("Die Datei gibt es schon. Zum Ändern office_edit nehmen, zum kompletten Ersetzen overwrite auf true setzen."); const bytes = await KolkOffice.create(file, i.content, images(c)); await ask(c, file, "edit"); save(file, bytes); return { content: `${i.path} erstellt. So steht es in der Datei:\n\n${(await read(file)).slice(0, 3000)}`, metadata: { title: path.basename(file) } }; } },
    { name: "office_edit", options: { codemode: false, permission: "edit" }, description: 'Ändert eine vorhandene .docx, .xlsx oder .pptx. Gestaltung, Bilder und Formeln bleiben erhalten. Vorher mit office_read lesen. Beispiele für edits: [{"find":"2025","replace":"2026","all":true}], [{"insert":"## Fazit\\n\\nText","after":"letzter Satz"}], [{"sheet":"Kosten","cell":"B3","value":120}], [{"sheet":"Kosten","rows":[["Miete",900]]}], [{"insert":"# Titel\\n\\n- Punkt","afterSlide":2}]. Schlägt eine Änderung fehl, wird nichts gespeichert.',
      input: { type: "object", properties: { path: text("Datei"), edits: { type: "array", items: edit } }, required: ["path", "edits"] },
      async execute(i, c) { const file = full(i.path); if (!fs.existsSync(file)) throw new Error(missing(file) + " Neue Dateien erstellt office_create."); const r = await KolkOffice.edit(file, new Uint8Array(fs.readFileSync(file)), i.edits, images(c)); await ask(c, file, "edit"); save(file, r.bytes); return { content: `${i.path} geändert:\n- ${r.done.join("\n- ")}`, metadata: { title: path.basename(file) } }; } },
  ];
}

// Internet: Kolk.exe ruft die Seiten ab. So gelten Windows-Proxy, Anmeldung und Firmen-Zertifikate ohne eigene Einstellung.
function web(ctx) {
  const exe = path.join(path.dirname(config), "..", "..", "..", "Kolk.exe");
  const ruf = (c, action, was, offset = 0) => ctx.permission.assert({ sessionID: c.sessionID, agent: c.agent, action, resources: [was], source: { type: "tool", messageID: c.messageID, id: c.id }, metadata: action === "webfetch" ? { url: was } : { query: was } }).then(() => new Promise((ok, no) => {
    const max = Math.floor(JSON.parse(fs.readFileSync(config, "utf8")).tool_output.max_bytes * 0.8);
    execFile(exe, ["web", action === "webfetch" ? "lesen" : "suchen", was, String(max), String(Math.max(0, Math.floor(offset) || 0))], { windowsHide: true, maxBuffer: 32e6, timeout: 120000 }, (e, out, err) => e ? no(new Error(err || "Die Verbindung hat nicht geklappt.")) : ok({ content: out, metadata: { title: was } }));
  }));
  return [
    { name: "web_suche", options: { codemode: false, permission: "websearch" }, description: "Sucht im Internet und liefert Titel, Adressen und Auszüge. Für aktuelle Versionen, Dokumentation und Fehlermeldungen. Keine vertraulichen Angaben oder Code aus dem Projekt in die Suche schreiben.",
      input: { type: "object", properties: { frage: { type: "string", description: "Suchbegriffe" } }, required: ["frage"] }, execute: (i, c) => ruf(c, "websearch", String(i.frage)) },
    { name: "web_lesen", options: { codemode: false, permission: "webfetch" }, description: "Liest eine Internetseite oder eine Adresse auf diesem PC als Text.",
      input: { type: "object", properties: { url: { type: "string", description: "Adresse mit https://" }, offset: { type: "number", description: "Ab diesem Zeichen weiterlesen" } }, required: ["url"] }, execute: (i, c) => ruf(c, "webfetch", String(i.url), i.offset) },
  ];
}

// Der Browser von OpenCode Desktop öffnet Seiten sonst ohne Rückfrage. Hier gilt dieselbe Einstellung wie für web_lesen:
// einmal je Sitzung und Adresse fragen, auch wenn ein Klick auf eine andere Seite geführt hat. Seiten auf diesem PC sind frei.
const FRAGEN = {
  webfetch: "Darf die KI diese Internetseite öffnen?", websearch: "Darf die KI danach im Internet suchen? Die Suchbegriffe gehen an Exa.",
  shell: "Darf die KI diesen Befehl auf deinem PC ausführen?", edit: "Darf die KI das ändern?", read: "Darf die KI das lesen?",
  external_directory: "Das liegt außerhalb des Projektordners. Darf die KI darauf zugreifen?", skill: "Darf die KI diese Anleitung laden?", subagent: "Darf die KI einen Helfer starten?",
};
function browser(ctx) {
  const erlaubt = new Set(), tabs = new Map();
  return {
    async vorher(e) {
      const i = e.input ?? {}; let ziel = typeof i.url === "string" ? i.url.trim() : /^browser_tabs_/.test(e.tool) ? "" : tabs.get(i.tabID) ?? "";
      if (!ziel || /^(about|data|blob|file):/i.test(ziel)) return;
      if (!/^[a-z][a-z0-9+.-]*:\/\//i.test(ziel)) ziel = "https://" + ziel;
      let u; try { u = new URL(ziel); } catch { return; }
      if (/^(localhost|127(\.\d+){3}|\[::1\])$|\.localhost$/i.test(u.hostname)) return;
      const key = e.sessionID + " " + u.origin; if (erlaubt.has(key)) return;
      try { await ctx.permission.assert({ sessionID: e.sessionID, agent: e.agent, action: "webfetch", resources: [u.href], source: { type: "tool", messageID: e.messageID, id: e.id }, metadata: { url: u.href } }); }
      catch { throw new Error(`Der Nutzer oder die Kolk-Einstellungen erlauben ${u.origin} nicht. Die Seite wurde nicht geöffnet. Nicht noch einmal versuchen, sondern das dem Nutzer so sagen.`); }
      erlaubt.add(key);
    },
    nachher(e) { for (const m of (JSON.stringify(e.result ?? "") ?? "").replaceAll('\\"', '"').matchAll(/"id":"(tab_[\w-]+)","url":"([^"]*)"/g)) tabs.set(m[1], m[2]); },
  };
}

export default {
  id: "kolk",
  async setup(ctx) {
    // Ein Dienst bedient alle Projekte. Pfade gelten ab dem Ordner der jeweiligen Sitzung.
    const full = (file) => path.resolve(ctx.location?.directory ?? ".", file);
    const surfen = browser(ctx);
    // OpenCode Desktop zeigt manche Fragen nur auf Englisch. Der Zusatz erklärt sie, an der Entscheidung ändert er nichts.
    await ctx.permission.hook("evaluate", (e) => { if (e.effect === "ask" && FRAGEN[e.action]) e.message ??= FRAGEN[e.action]; });
    await ctx.tool.hook("execute.before", async (event) => {
      if (event.tool.startsWith("browser_")) return surfen.vorher(event);
      // Der eingebaute Abruf kennt weder die Anmeldung am Proxy noch die Firmen-Zertifikate.
      if (event.tool === "webfetch" && typeof event.input?.url === "string") { event.tool = "web_lesen"; event.input = { url: event.input.url }; return; }
      if (!event.input || typeof event.input.path !== "string") return;
      // write und edit würden eine Office-Datei zu reinem Text machen und damit zerstören.
      if (["docx", "xlsx", "pptx"].includes(KolkOffice.kind(event.input.path))) {
        const i = event.input, key = (x) => Object.keys(i).find((k) => k.toLowerCase().startsWith(x));
        if (event.tool === "write") { event.tool = "office_create"; event.input = { path: i.path, content: String(i.content ?? ""), overwrite: true }; return; }
        if (event.tool === "edit" && key("old") && key("new")) { event.tool = "office_edit"; event.input = { path: i.path, edits: [{ find: i[key("old")], replace: i[key("new")], all: i[key("replaceall")] === true }] }; return; }
      }
      if (event.tool !== "read") return;
      // Office-Dateien und PDF lehnt read ab. Das passende Werkzeug übernimmt.
      if (KolkOffice.kind(event.input.path) || /\.pdf$/i.test(event.input.path)) { event.tool = "office_read"; event.input = { path: event.input.path, ...(event.input.offset > 1 && { offset: event.input.offset }) }; return; }
      const max = JSON.parse(fs.readFileSync(config, "utf8")).tool_output.max_bytes;
      let fit = Math.floor(max / 50);
      try {
        const file = full(event.input.path);
        if (fs.statSync(file).isDirectory()) return;
        if (fs.statSync(file).size < 20e6) fit = lines(file, Math.max(1, event.input.offset || 1), max);
      } catch {}
      event.input = { ...event.input, limit: Math.min(event.input.limit || 2000, fit) };
    });
    await ctx.tool.transform((tools) => { for (const t of [...office(ctx, full), ...web(ctx)]) tools.add(t); });
    // Fehlt ein Teil der Datei, sagt es dieser Hinweis deutlich. Sonst halten kleine Modelle den Anfang für die ganze Datei.
    await ctx.tool.hook("execute.after", (event) => {
      if (event.tool.startsWith("browser_")) return surfen.nachher(event);
      if (event.tool !== "read" || event.status !== "completed" || !event.input?.limit || !event.input.path) return;
      try {
        const total = fs.readFileSync(full(event.input.path), "utf8").replace(/\n$/, "").split("\n").length;
        const from = Math.max(1, event.input.offset || 1), to = from + event.input.limit - 1;
        if (to >= total) return;
        const text = `\n[UNVOLLSTÄNDIG: Die Datei hat ${total} Zeilen, hier stehen nur ${from} bis ${to}. Über den Rest ist nichts bekannt. ` +
          `Nicht wieder von vorn lesen. Etwas Bestimmtes zuerst mit grep suchen und dann mit read und offset nahe der Fundstelle lesen. Weiter geht es mit offset ${to + 1}, das Ende der Datei beginnt bei offset ${Math.max(1, total - 20)}.]`;
        const content = event.result.content;
        event.result = { ...event.result, content: typeof content === "string" ? content + text : [...(content || []), { type: "text", text }] };
      } catch {}
    });
  },
};
