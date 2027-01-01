// Prüft das Office-Modul: erstellen, lesen, ändern. Aufruf: node tests/office.mjs
import assert from "node:assert/strict";
import "../opencode/office/office.js";

const K = globalThis.KolkOffice;
const edit = async (name, bytes, edits) => { const r = await K.edit(name, bytes, edits); return [r.bytes, await K.read(name, r.bytes)]; };
const fails = async (name, bytes, edits, text) => assert.rejects(K.edit(name, bytes, edits), (e) => e.message.includes(text));

let doc = await K.create("a.docx", "# Bericht\n\nEin **wichtiger** Satz & <mehr>.\n\n- eins\n  - unter\n\n| Posten | Betrag |\n|---|---|\n| Miete | 900 € |\n");
let text = await K.read("a.docx", doc);
for (const t of ["# Bericht", "Ein wichtiger Satz & <mehr>.", "- eins\n  - unter", "| Miete | 900 € |"]) assert.ok(text.includes(t), t);
[doc, text] = await edit("a.docx", doc, [{ find: "Ein wichtiger Satz", replace: "Der Satz" }, { after: "Miete", row: ["Strom", "80 €"] }, { insert: "## Ende\n\nSchluss" }, { delete: "unter" }]);
assert.ok(text.includes("Der Satz & <mehr>.") && text.includes("| Strom | 80 € |") && text.endsWith("## Ende\nSchluss") && !text.includes("unter"));
await fails("a.docx", doc, [{ find: "gibt es nicht", replace: "" }], "kommt nicht vor");

let book = await K.create("a.xlsx", "# Kosten\n\n| Posten | Datum | Menge | Preis | Summe |\n|---|---|---|---|---|\n| Stuhl | 03.02.2026 | 4 | 89,90 € | =C2*D2 |\n| Tisch | 04.02.2026 | 2 | 1.250,00 € | =C3*D3 |\n| Gesamt | | | | =SUMME(E2:E3) |\n\n# Info\n\n| PLZ | Anteil |\n|---|---|\n| 01067 | 19% |");
text = await K.read("a.xlsx", book);
for (const t of ["| 2 | Stuhl | 03.02.2026 | 4 | 89.9 | 359.6 {=C2*D2} |", "2859.6 {=SUM(E2:E3)}", "| 2 | 01067 | 19 % |"]) assert.ok(text.includes(t), t);
[book, text] = await edit("a.xlsx", book, [{ sheet: "Kosten", cell: "C2", value: 10 }, { sheet: "Info", rows: [["04109", "7%"]] }, { newSheet: "Neu", rows: [["a"], [1]] }]);
assert.ok(text.includes("3399 {=SUM(E2:E3)}") && text.includes("| 3 | 04109 | 7 % |") && text.includes("# Blatt: Neu"));
await fails("a.xlsx", book, [{ sheet: "Fehlt", cell: "A1", value: 1 }], "Vorhanden: Kosten, Info, Neu");

let deck = await K.create("a.pptx", "# Titel\n\nUntertitel\n\n# Ziele\n\n- schnell\n- gut\n\n# Zahlen\n\n| Jahr | Wert |\n|---|---|\n| 2026 | 12 |");
[deck, text] = await edit("a.pptx", deck, [{ find: "schnell", replace: "flott" }, { insert: "# Fazit\n\n- fertig", afterSlide: 2 }, { deleteSlide: 1 }]);
assert.ok(text.startsWith("# Folie 1: Ziele\n- flott\n- gut") && text.includes("# Folie 2: Fazit") && text.includes("| 2026 | 12 |") && !text.includes("Untertitel"));

await assert.rejects(K.read("alt.xls", new Uint8Array(9)), /alte Format/);
await assert.rejects(K.read("kaputt.docx", new Uint8Array(99)), /keine gültige/);
console.log("Office: alles bestanden");
