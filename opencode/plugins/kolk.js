// OpenCode liest sonst bis zu 50 KB auf einmal. Bei kleinem Kontext wäre danach das halbe Gedächtnis voll.
// Hier bekommt jedes Lesen höchstens den Anteil, der zu diesem PC passt. Den Rest liest der Agent abschnittsweise.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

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

export default {
  id: "kolk",
  async setup(ctx) {
    // Ein Dienst bedient alle Projekte. Pfade gelten ab dem Ordner der jeweiligen Sitzung.
    const full = (file) => path.resolve(ctx.location?.directory ?? ".", file);
    await ctx.tool.hook("execute.before", (event) => {
      if (event.tool !== "read" || !event.input || typeof event.input.path !== "string") return;
      const max = JSON.parse(fs.readFileSync(config, "utf8")).tool_output.max_bytes;
      let fit = Math.floor(max / 50);
      try {
        const file = full(event.input.path);
        if (fs.statSync(file).isDirectory()) return;
        if (fs.statSync(file).size < 20e6) fit = lines(file, Math.max(1, event.input.offset || 1), max);
      } catch {}
      event.input = { ...event.input, limit: Math.min(event.input.limit || 2000, fit) };
    });
    // Fehlt ein Teil der Datei, sagt es dieser Hinweis deutlich. Sonst halten kleine Modelle den Anfang für die ganze Datei.
    await ctx.tool.hook("execute.after", (event) => {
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
