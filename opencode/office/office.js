// Liest, ändert und erstellt Word-, Excel- und PowerPoint-Dateien ohne Office und ohne fremde Bibliotheken.
// Läuft im Chat (Browser) und in Kolk Code. Geändert wird nur die betroffene Stelle im XML, alles andere bleibt Byte für Byte gleich.
(() => {
  const enc = new TextEncoder(), dec = new TextDecoder();
  const pipe = async (u, s) => new Uint8Array(await new Response(new Blob([u]).stream().pipeThrough(s)).arrayBuffer());
  const codec = { inflate: u => pipe(u, new DecompressionStream('deflate-raw')), deflate: u => pipe(u, new CompressionStream('deflate-raw')) };

  // ---- ZIP
  const table = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0; });
  const crc = u => { let c = ~0; for (const b of u) c = table[(c ^ b) & 255] ^ (c >>> 8); return ~c >>> 0; };
  class Zip {
    files = new Map();
    static async open(u) {
      if (u[0] === 0xd0 && u[1] === 0xcf) throw new Error('Die Datei ist mit einem Passwort geschützt oder hat das alte Format (.doc, .xls, .ppt). Bitte in Office ohne Passwort als .docx, .xlsx oder .pptx speichern.');
      const v = new DataView(u.buffer, u.byteOffset, u.length), z = new Zip(); let p = u.length - 22, sum = 0;
      while (p >= 0 && v.getUint32(p, true) !== 0x06054b50) p--;
      if (p < 0) throw new Error('Das ist keine gültige Office-Datei oder sie ist beschädigt.');
      const n = v.getUint16(p + 10, true); let q = v.getUint32(p + 16, true);
      for (let i = 0; i < n; i++) {
        const how = v.getUint16(q + 10, true), size = v.getUint32(q + 20, true), full = v.getUint32(q + 24, true), a = v.getUint16(q + 28, true), b = v.getUint16(q + 30, true), c = v.getUint16(q + 32, true), at = v.getUint32(q + 42, true);
        const name = dec.decode(u.subarray(q + 46, q + 46 + a)), from = at + 30 + v.getUint16(at + 26, true) + v.getUint16(at + 28, true), raw = u.subarray(from, from + size);
        if ((sum += full) > 1.5e9) throw new Error('Die Datei ist zu groß.');
        if (!name.endsWith('/')) z.files.set(name, { raw, how, full, crc: v.getUint32(q + 16, true) });
        q += 46 + a + b + c;
      }
      return z;
    }
    has(n) { return this.files.has(n); }
    async bytes(n) { const f = this.files.get(n); if (!f) return null; return f.data ??= f.how ? await codec.inflate(f.raw) : f.raw; }
    async text(n) { const b = await this.bytes(n); return b && dec.decode(b).replace(/^\ufeff/, ''); }
    set(n, d) { this.files.set(n, { data: typeof d === 'string' ? enc.encode(d) : d, fresh: true }); }
    async save() {
      const out = [], dir = []; let at = 0;
      for (const [name, f] of this.files) {
        const n = enc.encode(name), raw = f.fresh ? await codec.deflate(f.data) : f.raw, how = f.fresh ? 8 : f.how, sum = f.fresh ? crc(f.data) : f.crc, full = f.fresh ? f.data.length : f.full;
        const h = new DataView(new ArrayBuffer(30)), c = new DataView(new ArrayBuffer(46));
        h.setUint32(0, 0x04034b50, true); c.setUint32(0, 0x02014b50, true); c.setUint16(4, 20, true);
        for (const [d, o] of [[h, 4], [c, 6]]) { d.setUint16(o, 20, true); d.setUint16(o + 2, 0x800, true); d.setUint16(o + 4, how, true); d.setUint16(o + 8, 0x21, true); d.setUint32(o + 10, sum, true); d.setUint32(o + 14, raw.length, true); d.setUint32(o + 18, full, true); d.setUint16(o + 22, n.length, true); }
        c.setUint32(42, at, true); out.push(new Uint8Array(h.buffer), n, raw); dir.push(new Uint8Array(c.buffer), n); at += 30 + n.length + raw.length;
      }
      const size = dir.reduce((s, x) => s + x.length, 0), e = new DataView(new ArrayBuffer(22));
      e.setUint32(0, 0x06054b50, true); e.setUint16(8, this.files.size, true); e.setUint16(10, this.files.size, true); e.setUint32(12, size, true); e.setUint32(16, at, true);
      const all = [...out, ...dir, new Uint8Array(e.buffer)], r = new Uint8Array(all.reduce((s, x) => s + x.length, 0)); let o = 0; for (const x of all) { r.set(x, o); o += x.length; } return r;
    }
  }

  // ---- XML: ein kleiner Baum, der sich die Stellen im Text merkt. n = Name ohne Präfix, s/e = Anfang/Ende, i/o = Inhalt.
  const esc = s => String(s).replace(/[\0-\x08\x0b\x0c\x0e-\x1f]/g, '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  const un = s => s.replace(/&(#x?[\da-f]+|\w+);/gi, (m, c) => c[0] === '#' ? String.fromCodePoint(c[1] === 'x' || c[1] === 'X' ? parseInt(c.slice(2), 16) : +c.slice(1)) : { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'" }[c] ?? m);
  const parse = x => {
    const root = { n: '', c: [], i: 0 }, st = [root], re = /<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<!\[CDATA\[([\s\S]*?)\]\]>|<(\/?)([\w.:-]+)((?:"[^"]*"|'[^']*'|[^"'>])*?)(\/?)>|[^<]+/g; let m;
    while ((m = re.exec(x))) {
      const top = st[st.length - 1];
      if (m[3]) {
        if (m[2]) { top.o = m.index; top.e = re.lastIndex; if (st.length > 1) st.pop(); continue; }
        const k = { n: m[3].replace(/^.*:/, ''), q: m[3], at: m[4], c: [], up: top, s: m.index, i: re.lastIndex, o: re.lastIndex, e: re.lastIndex, self: !!m[5] }; top.c.push(k); if (!m[5]) st.push(k);
      } else if (m[1] !== undefined || m[0][0] !== '<') top.c.push({ n: '#', t: m[1] ?? un(m[0]), c: [], up: top, s: m.index, e: re.lastIndex });
    }
    root.e = root.o = x.length; return root;
  };
  const attr = (k, n) => { const m = k && new RegExp(`(?:^|\\s)(?:[\\w.-]+:)?${n}\\s*=\\s*(?:"([^"]*)"|'([^']*)')`).exec(k.at); return m ? un(m[1] ?? m[2]) : undefined; };
  const all = (k, n, out = []) => { for (const c of k.c) { if (c.n === n) out.push(c); all(c, n, out); } return out; };
  const kid = (k, ...p) => { for (const n of p) k = k?.c.find(c => c.n === n); return k; };
  const inner = k => k ? k.c.map(c => c.n === '#' ? c.t : inner(c)).join('') : '';
  const inside = (k, n) => { for (k = k.up; k; k = k.up) if (k.n === n) return k; };
  const splice = (x, list) => { list.sort((a, b) => b[0] - a[0]); for (const [s, e, t] of list) x = x.slice(0, s) + t + x.slice(e); return x; };
  const norm = (base, t) => { if (t[0] === '/') return t.slice(1); const p = base.split('/').slice(0, -1); for (const s of t.split('/')) s === '..' ? p.pop() : s !== '.' && p.push(s); return p.join('/'); };
  const relsOf = f => f.replace(/([^/]*)$/, '_rels/$1.rels');
  const rels = async (z, f) => { const x = await z.text(relsOf(f)); return x ? all(parse(x), 'Relationship').map(r => ({ id: attr(r, 'Id'), type: attr(r, 'Type').replace(/.*\//, ''), to: attr(r, 'TargetMode') === 'External' ? null : norm(f, attr(r, 'Target')), link: attr(r, 'Target') })) : []; };
  const REL = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships', HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n';
  const addRel = async (z, f, type, target) => {
    const n = relsOf(f), x = await z.text(n) ?? `${HEAD}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"></Relationships>`;
    let i = 1; while (x.includes(`"rId${i}"`)) i++;
    z.set(n, x.replace(/<Relationships([^>]*)\/>/, '<Relationships$1></Relationships>').replace('</Relationships>', `<Relationship Id="rId${i}" Type="${REL}/${type}" Target="${target}"/></Relationships>`)); return 'rId' + i;
  };
  const addType = async (z, part, type) => { const n = '[Content_Types].xml', x = await z.text(n); if (!x.includes(`"/${part}"`)) z.set(n, x.replace('</Types>', `<Override PartName="/${part}" ContentType="${type}"/></Types>`)); };
  const addExt = async (z, ext, type) => { const n = '[Content_Types].xml', x = await z.text(n); if (!new RegExp(`Extension="${ext}"`, 'i').test(x)) z.set(n, x.replace(/(<Types[^>]*>)/, `$1<Default Extension="${ext}" ContentType="${type}"/>`)); };
  const drop = async (z, part, from) => {
    z.files.delete(part); z.files.delete(relsOf(part)); const t = '[Content_Types].xml', cut = (x, hit) => splice(x, all(parse(x), hit[0]).filter(hit[1]).map(k => [k.s, k.e, '']));
    z.set(t, cut(await z.text(t), ['Override', k => attr(k, 'PartName') === '/' + part]));
    if (from) z.set(relsOf(from), cut(await z.text(relsOf(from)), ['Relationship', k => norm(from, attr(k, 'Target')) === part]));
  };
  const mainPart = async z => (await rels(z, '')).find(r => r.type === 'officeDocument')?.to;
  const free = (z, f) => { let i = 1; while (z.has(f(i))) i++; return i; };

  // ---- Text in Word und PowerPoint. Ein Satz ist oft auf mehrere Stücke mit eigener Formatierung verteilt.
  const pieces = (p, tag) => { const out = []; const go = k => { for (const c of k.c) { if (c.n === 'p' || c.n === 'del' || c.n === 'Fallback' || c.n === 'tabs') continue; if (c.n === 't') out.push({ k: c, t: inner(c) }); else if (c.n === 'tab' && tag === 'w') out.push({ k: c, t: '\t', fix: 1 }); else if (c.n === 'br' || c.n === 'cr') out.push({ k: c, t: '\n', fix: 1 }); else go(c); } }; go(p); return out; };
  const textOf = (p, tag) => pieces(p, tag).map(x => x.t).join('');
  const flat = s => s.replace(/[\u00a0\u202f]/g, ' ').replace(/[\u2010\u2011]/g, '-');
  const swapIn = (segs, from, to, every, done) => {
    const full = flat(segs.map(s => s.t).join('')), hits = []; let i = -1; from = flat(from);
    while ((i = full.indexOf(from, i < 0 ? 0 : i + from.length)) >= 0) hits.push(i);
    const use = every ? hits : hits.slice(0, 1); if (!use.length) return hits.length;
    let pos = 0; const text = segs.map(s => { const at = pos; pos += s.t.length; let r = '', c = 0; for (const h of use) { const a = Math.max(h, at) - at, b = Math.min(h + from.length, pos) - at; if (a >= b) continue; r += s.t.slice(c, a) + (h >= at && !s.fix ? to : h >= at ? to : ''); c = b; } return c ? r + s.t.slice(c) : s.t; });
    segs.forEach((s, j) => text[j] !== s.t && done(s, text[j])); return hits.length;
  };
  const replaceText = (x, block, tag, e, count) => {
    const edits = [], tree = parse(x), nl = tag === 'w' ? '</w:t><w:br/><w:t xml:space="preserve">' : ' ';
    for (const p of all(tree, block)) {
      if (count.n && !e.all) { count.n += flat(textOf(p, tag)).split(flat(e.find)).length - 1; continue; }
      count.n += swapIn(pieces(p, tag), e.find, e.replace, e.all, (s, t) => { const body = esc(t).replace(/\r?\n/g, nl); edits.push([s.k.s, s.k.e, s.fix ? (t ? `<${tag}:t xml:space="preserve">${body}</${tag}:t>` : '') : tag === 'w' ? `<w:t xml:space="preserve">${body}</w:t>` : `<${s.k.q}>${body}</${s.k.q}>`]); });
    }
    return edits.length ? splice(x, edits) : x;
  };
  const grid = rows => { const w = Math.max(...rows.map(r => r.length)); return rows.flatMap((r, i) => { const l = '| ' + Array.from({ length: w }, (_, j) => (r[j] ?? '').replace(/\s*\n\s*/g, ' ').replace(/\|/g, '/')).join(' | ') + ' |'; return i ? [l] : [l, '|' + ' --- |'.repeat(w)]; }); };

  // ---- Markdown in Blöcke zerlegen
  const spans = s => { const out = [], re = /\*\*(.+?)\*\*|__(.+?)__|\*(?=\S)(.+?)(?<=\S)\*|`([^`]+)`|!?\[([^\]]*)\]\(([^)\s]+)\)/g; let i = 0, m; while ((m = re.exec(s))) { if (m.index > i) out.push({ t: s.slice(i, m.index) }); out.push(m[1] ?? m[2] ? { t: m[1] ?? m[2], b: 1 } : m[3] ? { t: m[3], i: 1 } : m[4] ? { t: m[4], m: 1 } : { t: !m[5] || m[5] === m[6] ? m[6] : `${m[5]} (${m[6]})` }); i = re.lastIndex; } if (i < s.length || !out.length) out.push({ t: s.slice(i) }); return out; };
  const cells = l => l.trim().replace(/^\||\|$/g, '').split(/(?<!\\)\|/).map(c => c.trim().replace(/\\\|/g, '|').replace(/<br\s*\/?>/gi, '\n'));
  const blocks = md => {
    const out = [], ls = String(md).replace(/\r/g, '').split('\n'); let m;
    for (let i = 0; i < ls.length; i++) {
      const l = ls[i];
      if (/^\s*```/.test(l)) { const c = []; while (++i < ls.length && !/^\s*```/.test(ls[i])) c.push(ls[i]); out.push({ k: 'code', lines: c }); }
      else if (!l.trim()) continue;
      else if ((m = /^(#{1,6})\s+(.*?)\s*#*$/.exec(l))) out.push({ k: 'h', l: m[1].length, t: m[2] });
      else if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(l)) out.push({ k: 'hr' });
      else if (/^\s*\|.*\|\s*$/.test(l)) { const r = [cells(l)]; while (/^\s*\|.*\|\s*$/.test(ls[i + 1] ?? '')) { i++; if (!/^[\s|:-]+$/.test(ls[i]) || !ls[i].includes('-')) r.push(cells(ls[i])); } out.push({ k: 'table', rows: r }); }
      else if ((m = /^\s*!\[([^\]]*)\]\((.+?)\)\s*$/.exec(l))) out.push({ k: 'img', alt: m[1], src: m[2] });
      else if ((m = /^(\s*)(?:[-*+•]|(\d+)[.)])\s+(.*)$/.exec(l))) out.push({ k: 'li', l: Math.min(3, Math.floor(m[1].replace(/\t/g, '  ').length / 2)), num: m[2] !== undefined, t: m[3] });
      else if ((m = /^\s*>\s?(.*)$/.exec(l))) out.push({ k: 'quote', t: m[1] });
      else { let t = l.trim(); while (ls[i + 1]?.trim() && !/^\s*(#{1,6}\s|```|\||[-*+•]\s|\d+[.)]\s|>|!\[)/.test(ls[i + 1])) t += ' ' + ls[++i].trim(); out.push({ k: 'p', t }); }
    }
    return out;
  };
  const size = u => { const v = new DataView(u.buffer, u.byteOffset, u.length); if (v.getUint32(0) === 0x89504e47) return { ext: 'png', w: v.getUint32(16), h: v.getUint32(20) }; if (v.getUint16(0) === 0xffd8) for (let p = 2; p < u.length - 9; p += 2 + v.getUint16(p + 2)) { const m = u[p + 1]; if (m >= 0xc0 && m <= 0xcf && ![0xc4, 0xc8, 0xcc].includes(m)) return { ext: 'jpeg', h: v.getUint16(p + 5), w: v.getUint16(p + 7) }; } throw new Error('Bilder gehen nur als PNG oder JPG.'); };
  const picture = async (z, part, src, load) => { if (!load) throw new Error('Bilder gehen hier nicht.'); const u = await load(src), s = size(u), dir = part.split('/')[0], f = i => `${dir}/media/kolk${i}.${s.ext}`, n = f(free(z, f)); z.set(n, u); await addExt(z, s.ext, 'image/' + s.ext); return { ...s, id: await addRel(z, part, 'image', (part.split('/').length > 2 ? '../' : '') + n.slice(dir.length + 1)) }; };
  const pic = (id, name, w, h, ns = 'pic') => `<${ns}:blipFill><a:blip xmlns:r="${REL}" r:embed="${id}"/><a:stretch><a:fillRect/></a:stretch></${ns}:blipFill><${ns}:spPr><a:xfrm><a:off x="${name.x ?? 0}" y="${name.y ?? 0}"/><a:ext cx="${w}" cy="${h}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></${ns}:spPr>`;

  // ---- Word
  const W = 'http://schemas.openxmlformats.org/wordprocessingml/2006/main', WT = 'application/vnd.openxmlformats-officedocument.wordprocessingml.';
  const docParts = async z => { const m = await mainPart(z), r = await rels(z, m); return [m, ...r.filter(x => ['header', 'footer', 'footnotes', 'endnotes'].includes(x.type) && z.has(x.to)).map(x => x.to)]; };
  const headings = async (z, m) => { const f = (await rels(z, m)).find(r => r.type === 'styles')?.to, by = {}, li = new Set(), x = f && await z.text(f); if (x) for (const s of all(parse(x), 'style')) { const n = (attr(kid(s, 'name'), 'val') ?? '').toLowerCase(), h = /^(?:heading|überschrift) (\d)$/.exec(n); by[attr(s, 'styleId')] = h ? +h[1] : n === 'title' ? 1 : 0; if (kid(s, 'pPr', 'numPr') && !h) li.add(attr(s, 'styleId')); } return { f, by, li }; };
  const readDocx = async z => {
    const [m, ...more] = await docParts(z), { by, li: lists } = await headings(z, m), notes = [], rs = await rels(z, m);
    const para = p => { const t = textOf(p, 'w').trim(); if (!t) return ''; const pr = kid(p, 'pPr'), h = by[attr(kid(pr ?? { c: [] }, 'pStyle'), 'val')], li = kid(pr ?? { c: [] }, 'numPr'); return h ? '#'.repeat(h) + ' ' + t : li || lists.has(attr(kid(pr ?? { c: [] }, 'pStyle'), 'val')) ? '  '.repeat(+(li && attr(kid(li, 'ilvl'), 'val') || 0)) + '- ' + t : t; };
    const walk = k => k.c.flatMap(c => c.n === 'p' ? [para(c), ...all(c, 'txbxContent').filter(b => !inside(b, 'Fallback')).flatMap(walk)] : c.n === 'tbl' ? ['', ...grid(all(c, 'tr').filter(r => inside(r, 'tbl') === c).map(r => all(r, 'tc').filter(x => inside(x, 'tr') === r).map(x => walk(x).filter(Boolean).join(' ')))), ''] : ['sdt', 'sdtContent', 'body', 'ins', 'hdr', 'ftr', 'footnotes', 'endnotes', 'footnote', 'endnote', 'document', 'comments', 'comment'].includes(c.n) ? walk(c) : []);
    const out = walk(parse(await z.text(m)));
    for (const f of more) { const t = walk(parse(await z.text(f))).filter(Boolean); if (t.length) notes.push(`[${/header/.test(f) ? 'Kopfzeile' : /footer/.test(f) ? 'Fußzeile' : 'Fußnoten'}] ${t.join(' / ')}`); }
    const c = rs.find(r => r.type === 'comments' && z.has(r.to)); if (c) for (const k of all(parse(await z.text(c.to)), 'comment')) notes.push(`[Kommentar von ${attr(k, 'author') ?? '?'}] ${walk(k).filter(Boolean).join(' ')}`);
    return [...out, ...(notes.length ? ['', ...new Set(notes)] : [])].join('\n').replace(/\n{3,}/g, '\n\n').trim();
  };
  const wr = (s, extra = '') => spans(s).map(r => { const pr = (r.m ? '<w:rFonts w:ascii="Consolas" w:hAnsi="Consolas" w:cs="Consolas"/>' : '') + (r.b ? '<w:b/>' : '') + (r.i ? '<w:i/>' : '') + extra; return `<w:r>${pr ? `<w:rPr>${pr}</w:rPr>` : ''}<w:t xml:space="preserve">${esc(r.t).replace(/\n/g, '</w:t><w:br/><w:t xml:space="preserve">')}</w:t></w:r>`; }).join('');
  const hstyle = l => `<w:style w:type="paragraph" w:styleId="Heading${l}"><w:name w:val="heading ${l}"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="${[360, 280, 220, 200][l - 1]}" w:after="${[120, 100, 80, 80][l - 1]}"/><w:outlineLvl w:val="${l - 1}"/></w:pPr><w:rPr><w:b/><w:color w:val="${l < 3 ? '003A66' : '1B75BB'}"/><w:sz w:val="${[36, 28, 24, 22][l - 1]}"/></w:rPr></w:style>`;
  const toDocx = async (z, m, md, load) => {
    const bl = blocks(md), { f, by } = await headings(z, m), ids = {}; let out = '', num = null;
    for (const [id, l] of Object.entries(by)) if (l && !(l in ids)) ids[l] = id;
    for (const l of new Set(bl.filter(b => b.k === 'h').map(b => Math.min(4, b.l)))) if (!ids[l] && f) { const x = await z.text(f); z.set(f, x.replace('</w:styles>', hstyle(l).replace(`Heading${l}"`, `Kolk${l}"`).replace(/<w:basedOn[^>]*><w:next[^>]*>/, '') + '</w:styles>')); ids[l] = 'Kolk' + l; }
    const list = async ordered => {
      let n = (await rels(z, m)).find(r => r.type === 'numbering')?.to;
      if (!n) { n = m.replace(/[^/]*$/, 'numbering.xml'); z.set(n, `${HEAD}<w:numbering xmlns:w="${W}"></w:numbering>`); await addRel(z, m, 'numbering', 'numbering.xml'); await addType(z, n, WT + 'numbering+xml'); }
      let x = (await z.text(n)).replace(/<w:numbering([^>]*)\/>/, '<w:numbering$1></w:numbering>'); const t = parse(x), next = (k, a) => Math.max(0, ...all(t, k).map(y => +attr(y, a) || 0)) + 1, a = next('abstractNum', 'abstractNumId'), i = next('num', 'numId');
      const abs = `<w:abstractNum w:abstractNumId="${a}"><w:multiLevelType w:val="hybridMultilevel"/>${[0, 1, 2, 3].map(l => `<w:lvl w:ilvl="${l}"><w:start w:val="1"/><w:numFmt w:val="${ordered ? ['decimal', 'lowerLetter', 'lowerRoman', 'decimal'][l] : 'bullet'}"/><w:lvlText w:val="${ordered ? `%${l + 1}.` : '•–•–'[l]}"/><w:lvlJc w:val="left"/><w:pPr><w:ind w:left="${(l + 1) * 425}" w:hanging="357"/></w:pPr></w:lvl>`).join('')}</w:abstractNum>`;
      const at = all(t, 'num')[0]?.s ?? x.lastIndexOf('</w:numbering>'), nums = all(t, 'num'), end = nums.length ? nums[nums.length - 1].e : at;
      z.set(n, x.slice(0, at) + abs + x.slice(at, end) + `<w:num w:numId="${i}"><w:abstractNumId w:val="${a}"/></w:num>` + x.slice(end)); return i;
    };
    let kind; const width = async () => { const s = all(parse(await z.text(m)), 'sectPr').pop(), g = s && kid(s, 'pgSz'), r = s && kid(s, 'pgMar'); return (+attr(g, 'w') || 11906) - (+attr(r, 'left') || 1417) - (+attr(r, 'right') || 1417); };
    for (const b of bl) {
      if (b.k !== 'li') num = null;
      if (b.k === 'h') { const l = Math.min(4, b.l); out += `<w:p><w:pPr><w:pStyle w:val="${ids[l]}"/></w:pPr>${wr(b.t)}</w:p>`; }
      else if (b.k === 'li') { if (!num || (b.l === 0 && kind !== b.num)) { num = await list(b.num); kind = b.num; } out += `<w:p><w:pPr><w:numPr><w:ilvl w:val="${b.l}"/><w:numId w:val="${num}"/></w:numPr><w:spacing w:after="60"/></w:pPr>${wr(b.t)}</w:p>`; }
      else if (b.k === 'code') out += b.lines.map(l => `<w:p><w:pPr><w:shd w:val="clear" w:color="auto" w:fill="EAF2F9"/><w:spacing w:after="0"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii="Consolas" w:hAnsi="Consolas" w:cs="Consolas"/><w:sz w:val="19"/></w:rPr><w:t xml:space="preserve">${esc(l)}</w:t></w:r></w:p>`).join('') + '<w:p><w:pPr><w:spacing w:after="60"/></w:pPr></w:p>';
      else if (b.k === 'hr') out += '<w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="6" w:space="1" w:color="1B75BB"/></w:pBdr></w:pPr></w:p>';
      else if (b.k === 'quote') out += `<w:p><w:pPr><w:pBdr><w:left w:val="single" w:sz="18" w:space="10" w:color="1B75BB"/></w:pBdr><w:ind w:left="284"/></w:pPr>${wr(b.t)}</w:p>`;
      else if (b.k === 'img') { const p = await picture(z, m, b.src, load), max = await width() * 635, w = Math.round(Math.min(max, p.w * 9525)), h = Math.round(w * p.h / p.w), i = 9000 + z.files.size; out += `<w:p><w:r><w:drawing><wp:inline xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" distT="0" distB="0" distL="0" distR="0"><wp:extent cx="${w}" cy="${h}"/><wp:docPr id="${i}" name="Bild ${i}" descr="${esc(b.alt)}"/><a:graphic xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:nvPicPr><pic:cNvPr id="${i}" name="Bild ${i}"/><pic:cNvPicPr/></pic:nvPicPr>${pic(p.id, {}, w, h)}</pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>`; }
      else if (b.k === 'table') {
        const n = Math.max(...b.rows.map(r => r.length)), len = Array.from({ length: n }, (_, j) => Math.min(40, Math.max(6, ...b.rows.map(r => (r[j] ?? '').length)))), sum = len.reduce((s, v) => s + v, 0), full = await width(), w = len.map(v => Math.round(v / sum * full));
        out += `<w:tbl><w:tblPr><w:tblW w:w="${full}" w:type="dxa"/><w:tblBorders>${['top', 'left', 'bottom', 'right', 'insideH', 'insideV'].map(s => `<w:${s} w:val="single" w:sz="4" w:space="0" w:color="9DBAD1"/>`).join('')}</w:tblBorders><w:tblLayout w:type="fixed"/><w:tblCellMar><w:top w:w="50" w:type="dxa"/><w:left w:w="100" w:type="dxa"/><w:bottom w:w="50" w:type="dxa"/><w:right w:w="100" w:type="dxa"/></w:tblCellMar></w:tblPr><w:tblGrid>${w.map(v => `<w:gridCol w:w="${v}"/>`).join('')}</w:tblGrid>${b.rows.map((r, i) => `<w:tr><w:trPr><w:cantSplit/>${i ? '' : '<w:tblHeader/>'}</w:trPr>${w.map((v, j) => { const t = r[j] ?? '', right = i && /^[-+]?[\d.,]+\s*(?:€|%|EUR)?$/.test(t); return `<w:tc><w:tcPr><w:tcW w:w="${v}" w:type="dxa"/>${i ? '' : '<w:shd w:val="clear" w:color="auto" w:fill="003A66"/>'}</w:tcPr><w:p><w:pPr><w:spacing w:before="0" w:after="0"/>${right ? '<w:jc w:val="right"/>' : ''}</w:pPr>${wr(t, i ? '' : '<w:b/><w:color w:val="FFFFFF"/>').replace('<w:b/><w:b/>', '<w:b/>')}</w:p></w:tc>`; }).join('')}</w:tr>`).join('')}</w:tbl><w:p><w:pPr><w:spacing w:after="60"/></w:pPr></w:p>`;
      } else out += `<w:p>${wr(b.t)}</w:p>`;
    }
    return out;
  };
  const row = (tr, vals, tag, x) => { // Kopiert eine Tabellenzeile samt Formatierung und füllt sie neu.
    const edits = [], tcs = tr.c.filter(c => c.n === 'tc'); if (vals.length > tcs.length) throw new Error(`Die Tabelle hat nur ${tcs.length} Spalten.`);
    tcs.forEach((tc, i) => { const ps = all(tc, 'p'), v = esc(vals[i] ?? ''), seg = ps.flatMap(p => pieces(p, tag)); if (seg.length) seg.forEach((s, j) => edits.push([s.k.s - tr.s, s.k.e - tr.s, j ? '' : `<${tag}:t${tag === 'w' ? ' xml:space="preserve"' : ''}>${v}</${tag}:t>`])); else if (ps[0]) { const p = ps[0], end = kid(p, 'endParaRPr'), at = end ? end.s : p.self ? p.s : p.o, run = `<${tag}:r><${tag}:t>${v}</${tag}:t></${tag}:r>`; edits.push(p.self ? [p.s - tr.s, p.e - tr.s, `<${tag}:p>${run}</${tag}:p>`] : [at - tr.s, at - tr.s, run]); } });
    return splice(x.slice(tr.s, tr.e), edits).replace(/ w14:(?:paraId|textId)="[^"]*"/g, '');
  };
  const findPara = (tree, tag, text) => { const ps = all(tree, 'p'), want = flat(text.trim()), hit = ps.filter(p => flat(textOf(p, tag)).includes(want)), best = hit.find(p => flat(textOf(p, tag)).trim() === want) ?? hit[0]; if (!best) throw new Error(`Der Text „${text}“ kommt nicht vor. Er muss genau so in einem einzigen Absatz stehen. Lies die Datei noch einmal.`); return best; };
  const editDocx = async (z, e, load) => {
    const parts = await docParts(z), m = parts[0];
    if (e.find) { const c = { n: 0 }; for (const f of parts) { const x = await z.text(f), y = replaceText(x, 'p', 'w', e, c); if (x !== y) z.set(f, y); } return found(e, c.n); }
    if (e.delete) { const x = await z.text(m), p = findPara(parse(x), 'w', e.delete), tr = inside(p, 'tr'), k = tr ?? p; if (kid(p, 'pPr', 'sectPr')) throw new Error('An diesem Absatz hängt ein Abschnittswechsel, er bleibt deshalb stehen.'); const last = tr && tr.up.c.filter(c => c.n === 'tr').length === 1 ? tr.up : k; z.set(m, splice(x, [[last.s, last.e, '']])); return tr ? 'Tabellenzeile gelöscht' : 'Absatz gelöscht'; }
    const anchor = e.after ?? e.before;
    if (e.row) { const x = await z.text(m), tr = anchor && inside(findPara(parse(x), 'w', anchor), 'tr'); if (!tr) throw new Error('„after“ muss Text aus einer Tabellenzeile sein.'); const at = e.after ? tr.e : tr.s; z.set(m, x.slice(0, at) + row(tr, e.row, 'w', x) + x.slice(at)); return 'Tabellenzeile eingefügt'; }
    if (e.insert) { const neu = await toDocx(z, m, e.insert, load), x = await z.text(m), t = parse(x); let at; if (anchor) { let p = findPara(t, 'w', anchor); for (let u; (u = inside(p, 'tbl')); ) p = u; at = e.after ? p.e : p.s; } else { const b = all(t, 'body')[0], s = b.c.filter(c => c.n === 'sectPr').pop(); at = s ? s.s : b.o; } z.set(m, x.slice(0, at) + neu + x.slice(at)); return 'Inhalt eingefügt'; }
    throw new Error(HELP);
  };
  const HELP = 'Diese Änderung ist unklar. Für Text: find und replace, delete, insert mit after oder before, row mit after. Für Excel: sheet, cell und value oder rows. Für PowerPoint: insert mit afterSlide oder deleteSlide.';
  const found = (e, n) => { if (!n) throw new Error(`Der Text „${e.find}“ kommt nicht vor. Er muss genau so in einem einzigen Absatz oder einer Zelle stehen. Lies die Datei noch einmal.`); if (n > 1 && !e.all) throw new Error(`Der Text „${e.find}“ kommt ${n}-mal vor. Nimm mehr Text dazu oder setze all auf true.`); return `${n}-mal ersetzt`; };
  const newDocx = async (md, load) => {
    const z = new Zip(), m = 'word/document.xml';
    z.set('[Content_Types].xml', `${HEAD}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>`);
    await addType(z, m, WT + 'document.main+xml'); await addRel(z, '', 'officeDocument', m);
    z.set('word/styles.xml', `${HEAD}<w:styles xmlns:w="${W}"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="Calibri" w:cs="Calibri"/><w:sz w:val="22"/><w:szCs w:val="22"/><w:lang w:val="de-DE"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="140" w:line="269" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style>${[1, 2, 3, 4].map(hstyle).join('')}</w:styles>`);
    z.set('word/footer1.xml', `${HEAD}<w:ftr xmlns:w="${W}"><w:p><w:pPr><w:jc w:val="right"/></w:pPr><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p></w:ftr>`);
    await addType(z, 'word/styles.xml', WT + 'styles+xml'); await addType(z, 'word/footer1.xml', WT + 'footer+xml'); await addRel(z, m, 'styles', 'styles.xml'); const fo = await addRel(z, m, 'footer', 'footer1.xml');
    z.set(m, `${HEAD}<w:document xmlns:w="${W}" xmlns:r="${REL}"><w:body><w:sectPr><w:footerReference w:type="default" r:id="${fo}"/><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1417" w:right="1417" w:bottom="1134" w:left="1417" w:header="708" w:footer="708" w:gutter="0"/></w:sectPr></w:body></w:document>`);
    await editDocx(z, { insert: md }, load); return z;
  };

  // ---- Excel
  const S = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main', XT = 'application/vnd.openxmlformats-officedocument.spreadsheetml.';
  const colN = s => [...s].reduce((n, c) => n * 26 + c.charCodeAt(0) - 64, 0), colS = n => { let s = ''; for (; n > 0; n = (n - 1) / 26 | 0) s = String.fromCharCode(65 + (n - 1) % 26) + s; return s; };
  const addr = r => { const m = /^\$?([A-Z]{1,3})\$?(\d+)$/i.exec(String(r).trim()); if (!m) throw new Error(`„${r}“ ist keine Zelle. Beispiel: B3`); return [colN(m[1].toUpperCase()), +m[2]]; };
  const DE = { SUMME: 'SUM', MITTELWERT: 'AVERAGE', ANZAHL: 'COUNT', ANZAHL2: 'COUNTA', WENN: 'IF', WENNFEHLER: 'IFERROR', SUMMEWENN: 'SUMIF', SUMMEWENNS: 'SUMIFS', ZÄHLENWENN: 'COUNTIF', ZÄHLENWENNS: 'COUNTIFS', MITTELWERTWENN: 'AVERAGEIF', RUNDEN: 'ROUND', AUFRUNDEN: 'ROUNDUP', ABRUNDEN: 'ROUNDDOWN', SVERWEIS: 'VLOOKUP', WVERWEIS: 'HLOOKUP', XVERWEIS: '_xlfn.XLOOKUP', VERGLEICH: 'MATCH', UND: 'AND', ODER: 'OR', NICHT: 'NOT', HEUTE: 'TODAY', JETZT: 'NOW', JAHR: 'YEAR', MONAT: 'MONTH', TAG: 'DAY', DATUM: 'DATE', LINKS: 'LEFT', RECHTS: 'RIGHT', TEIL: 'MID', LÄNGE: 'LEN', GLÄTTEN: 'TRIM', VERKETTEN: 'CONCATENATE', GROSS: 'UPPER', KLEIN: 'LOWER', WURZEL: 'SQRT', REST: 'MOD', GANZZAHL: 'INT', SUMMENPRODUKT: 'SUMPRODUCT', WERT: 'VALUE', KKLEINSTE: 'SMALL', KGRÖSSTE: 'LARGE', WAHR: 'TRUE', FALSCH: 'FALSE', PRODUKT: 'PRODUCT', XLOOKUP: '_xlfn.XLOOKUP' };
  const outside = (f, fn) => f.split(/("[^"]*"|'[^']*')/).map((s, i) => i % 2 ? s : fn(s)).join('');
  const english = f => { const de = outside(f, s => s).replace(/"[^"]*"|'[^']*'/g, '').includes(';'); return outside(f, s => { s = s.replace(/[A-ZÄÖÜ][A-ZÄÖÜ\d.]*(?=\s*\()/gi, n => DE[n.toUpperCase()] ?? n); return de ? s.replace(/(\d),(\d)/g, '$1.$2').replace(/;/g, ',') : s; }); };
  const shift = (f, dx, dy) => outside(f, s => s.replace(/(?<![\w.$])(\$?)([A-Z]{1,3})(\$?)(\d+)(?![\w(])/g, (m, a, c, b, r) => a + (a ? c : colS(colN(c) + dx)) + b + (b ? r : +r + dy)));
  const serial = (y, m, d) => Math.round(Date.UTC(y, m - 1, d) / 864e5) + 25569, day = n => { const d = new Date(Math.round((n - 25569) * 86400) * 1000), p = x => String(x).padStart(2, '0'), t = Math.abs(n % 1) > 1e-6 ? ` ${p(d.getUTCHours())}:${p(d.getUTCMinutes())}` : ''; return n < 1 ? t.trim() || '00:00' : `${p(d.getUTCDate())}.${p(d.getUTCMonth() + 1)}.${d.getUTCFullYear()}${t}`; };
  // Was ist gemeint: Zahl, Datum, Prozent, Euro, Formel oder Text? f ist die Darstellung.
  const value = (v, de) => {
    if (v === null || v === undefined || v === '') return { k: '' }; if (typeof v === 'number') return Number.isFinite(v) ? { k: 'n', v } : { k: '' }; if (typeof v === 'boolean') return { k: 'b', v: +v };
    const s = String(v).trim(); let m; if (/^=./.test(s)) return { k: 'f', v: english(s.slice(1)) };
    if ((m = /^(\d{1,2})\.(\d{1,2})\.(\d{4})$/.exec(s)) && m[1] < 32 && m[2] < 13) return { k: 'n', v: serial(+m[3], +m[2], +m[1]), f: 'date' }; if ((m = /^(\d{4})-(\d\d)-(\d\d)$/.exec(s)) && m[3] < 32 && m[2] < 13) return { k: 'n', v: serial(+m[1], +m[2], +m[3]), f: 'date' };
    m = /^([-+]?)([\d.,]+)\s*(€|EUR|%)?$/.exec(s); if (!m || !/\d/.test(m[2])) return { k: 's', v: s };
    let d = m[2]; if (/^\d{1,3}(\.\d{3})*,\d+$/.test(d) || /^\d+,\d+$/.test(d)) d = d.replace(/\./g, '').replace(',', '.'); else if (/^\d{1,3}(\.\d{3}){2,}$/.test(d) || (/^\d{1,3}\.\d{3}$/.test(d) && (de || /€|EUR/.test(m[3] ?? '') || d.endsWith('.000')))) d = d.replace(/\./g, '');
    if (!/^(0|[1-9]\d*)(\.\d+)?$/.test(d) || (d.length > 15 && !m[3])) return { k: 's', v: s }; const n = +(m[1] + d); return m[3] === '%' ? { k: 'n', v: +(n / 100).toPrecision(15), f: 'pct' } : { k: 'n', v: n, f: m[3] ? 'eur' : undefined };
  };
  const FMT = { date: 'dd\\.mm\\.yyyy', pct: '0.##%', eur: '#,##0.00\\ "€"' };
  class Book {
    static async open(z) {
      const b = new Book(); b.z = z; b.main = await mainPart(z); b.rels = await rels(z, b.main); const t = parse(await z.text(b.main)); b.sheets = [];
      for (const s of all(t, 'sheet')) { const r = b.rels.find(r => r.id === (/\s[\w.-]+:id\s*=\s*["']([^"']*)/.exec(s.at) ?? [])[1]); if (r && z.has(r.to) && r.type === 'worksheet') b.sheets.push({ name: attr(s, 'name'), file: r.to, hidden: /hidden/i.test(attr(s, 'state') ?? '') }); }
      const ss = b.rels.find(r => r.type === 'sharedStrings')?.to, st = b.rels.find(r => r.type === 'styles')?.to; b.strings = ss && z.has(ss) ? all(parse(await z.text(ss)), 'si').map(si => all(si, 't').filter(x => !inside(x, 'rPh')).map(inner).join('')) : []; b.styleFile = st; await b.styles(); b.base = attr(all(t, 'workbookPr')[0], 'date1904') ? 1462 : 0; return b;
    }
    async styles() { if (!this.styleFile) { this.xfs = []; return; } const t = parse(await this.z.text(this.styleFile)), codes = Object.fromEntries(all(t, 'numFmt').map(k => [attr(k, 'numFmtId'), attr(k, 'formatCode') ?? ''])); this.xfs = (all(t, 'cellXfs')[0]?.c ?? []).filter(k => k.n === 'xf').map(k => { const id = +attr(k, 'numFmtId') || 0, c = (codes[id] ?? '').replace(/"[^"]*"|\\.|\[[^\]]*\]/g, ''); return (id >= 14 && id <= 22) || (id >= 45 && id <= 47) || /[dmyhs]/i.test(c) && !/general/i.test(c) ? 'date' : id === 9 || id === 10 || c.includes('%') ? 'pct' : ''; }); }
    async load(s) {
      if (s.cells) return s; s.xml = await this.z.text(s.file); s.tree = parse(s.xml); s.cells = new Map(); s.rows = new Map(); const shared = {}; let r = 0;
      for (const k of (all(s.tree, 'sheetData')[0]?.c ?? []).filter(k => k.n === 'row')) {
        r = +attr(k, 'r') || r + 1; s.rows.set(r, k); let c = 0;
        for (const x of k.c.filter(x => x.n === 'c')) {
          const ref = attr(x, 'r'); c = ref ? addr(ref)[0] : c + 1; const t = attr(x, 't'), f = kid(x, 'f'), v = kid(x, 'v'), o = { k: x, r, c, s: +attr(x, 's') || 0, v: t === 's' ? this.strings[+inner(v)] ?? '' : t === 'inlineStr' ? all(x, 't').map(inner).join('') : !v || (inner(v) === '' && t !== 'str') ? null : t === 'str' || t === 'e' ? inner(v) : t === 'b' ? inner(v) === '1' : +inner(v), text: t === 's' || t === 'inlineStr' };
          if (f) { o.f = inner(f); const si = attr(f, 'si'); if (attr(f, 't') === 'shared') { o.shared = 1; if (o.f) shared[si] = o; else if (shared[si]) o.f = shift(shared[si].f, c - shared[si].c, r - shared[si].r); } if (attr(f, 't') === 'array') o.array = 1; }
          s.cells.set(r * 20000 + c, o);
        }
      }
      return s;
    }
    sheet(n) { if (n === undefined && this.sheets.length === 1) return this.sheets[0]; const s = this.sheets.find(x => x.name.toLowerCase() === String(n ?? '').toLowerCase()); if (!s) throw new Error(`Das Blatt „${n ?? ''}“ gibt es nicht. Vorhanden: ${this.sheets.map(x => x.name).join(', ')}`); return s; }
    show(o) { let v = o.v; if (typeof v === 'number') v = this.xfs[o.s] === 'date' ? day(v + this.base) : this.xfs[o.s] === 'pct' ? +(v * 100).toPrecision(12) + ' %' : String(+v.toPrecision(14)); else if (typeof v === 'boolean') v = v ? 'WAHR' : 'FALSCH'; return o.f ? `${v ?? '(noch nicht berechnet)'} {=${o.f}}` : v ?? ''; }
  }
  const readXlsx = async z => {
    const b = await Book.open(z), out = [];
    for (const s of b.sheets) {
      await b.load(s); const cs = [...s.cells.values()].filter(o => o.f || (o.v !== null && o.v !== '')); out.push(`# Blatt: ${s.name}${s.hidden ? ' (ausgeblendet)' : ''}`); if (!cs.length) { out.push('(leer)', ''); continue; }
      let w = 0, by = new Map(); for (const o of cs) { w = Math.max(w, o.c); (by.get(o.r) ?? by.set(o.r, []).get(o.r))[o.c - 1] = b.show(o); } w = Math.min(w, 200);
      out.push('| Zeile | ' + Array.from({ length: w }, (_, i) => colS(i + 1)).join(' | ') + ' |', '|' + ' --- |'.repeat(w + 1)); for (const [r, l] of [...by].sort((a, c) => a[0] - c[0])) out.push(`| ${r} | ` + Array.from({ length: w }, (_, i) => (l[i] ?? '').replace(/\s*\n\s*/g, ' ').replace(/\|/g, '/')).join(' | ') + ' |'); out.push('');
    }
    return out.join('\n').trim();
  };
  // Rechnet die üblichen Formeln selbst aus, damit Ergebnisse sofort dastehen. Was fehlt, rechnet Excel beim Öffnen.
  const calc = async b => {
    for (const s of b.sheets) await b.load(s); const busy = new Set(), seen = new Map(), NO = Symbol(), no = () => { throw NO; }, num = v => v === null || v === '' ? (v === '' ? no() : 0) : typeof v === 'boolean' ? +v : typeof v === 'number' ? v : /^-?\d+(\.\d+)?$/.test(v) ? +v : no(), str = v => v === null ? '' : typeof v === 'boolean' ? (v ? 'WAHR' : 'FALSCH') : String(v), one = v => Array.isArray(v) ? (v.length === 1 && v[0].length === 1 ? v[0][0] : no()) : v;
    const cell = (s, c, r) => { const o = s.cells.get(r * 20000 + c); if (!o) return null; if (!o.f) return typeof o.v === 'string' && /^#/.test(o.v) ? no() : o.v; if (seen.has(o)) { const v = seen.get(o); return v === NO ? no() : v; } if (busy.has(o)) no(); busy.add(o); let v; try { v = o.array ? no() : run(o.f, s); if (typeof v === 'number' && !Number.isFinite(v)) no(); } catch (e) { if (e !== NO) v = NO; v = NO; } busy.delete(o); seen.set(o, v); return v === NO ? no() : v; };
    const crit = c => { c = one(c); const m = typeof c === 'string' && /^(<=|>=|<>|=|<|>)(.*)$/.exec(c), op = m ? m[1] : '=', w = m ? m[2] : c, n = w !== '' && w !== null && !isNaN(w) ? +w : null; if (/[*?~]/.test(String(w))) no(); return v => n !== null ? typeof v === 'number' && { '=': v === n, '<>': v !== n, '<': v < n, '>': v > n, '<=': v <= n, '>=': v >= n }[op] || (op === '<>' && typeof v !== 'number') : op === '=' ? str(v).toLowerCase() === String(w).toLowerCase() : op === '<>' ? str(v).toLowerCase() !== String(w).toLowerCase() : no(); };
    const flatN = a => a.flatMap(x => Array.isArray(x) ? x.flat().filter(v => typeof v === 'number') : [num(x)]), rnd = (x, d, f) => { const p = 10 ** d, y = Math.abs(x) * p; return Math.sign(x) * f(+y.toPrecision(15)) / p; }, sum = a => +a.reduce((s, v) => s + v, 0).toPrecision(15);
    const ifs = (pairs, i) => pairs.every(([r, f]) => f(r[i])), two = a => { const p = []; for (let i = 0; i + 1 < a.length; i += 2) p.push([a[i].flat(), crit(a[i + 1])]); return p; };
    const F = { SUM: a => sum(flatN(a)), AVERAGE: a => { const n = flatN(a); return n.length ? sum(n) / n.length : no(); }, MIN: a => { const n = flatN(a); return n.length ? Math.min(...n) : 0; }, MAX: a => { const n = flatN(a); return n.length ? Math.max(...n) : 0; }, COUNT: a => flatN(a).length, COUNTA: a => a.flatMap(x => Array.isArray(x) ? x.flat() : [x]).filter(v => v !== null).length, PRODUCT: a => flatN(a).reduce((p, v) => p * v, 1), ROUND: ([x, d]) => rnd(num(one(x)), num(one(d ?? 0)), Math.round), ROUNDUP: ([x, d]) => rnd(num(one(x)), num(one(d)), Math.ceil), ROUNDDOWN: ([x, d]) => rnd(num(one(x)), num(one(d)), Math.floor), ABS: ([x]) => Math.abs(num(one(x))), INT: ([x]) => Math.floor(num(one(x))), SQRT: ([x]) => Math.sqrt(num(one(x))), MOD: ([x, y]) => { const n = num(one(y)); return n ? num(one(x)) - n * Math.floor(num(one(x)) / n) : no(); }, AND: a => a.flat(3).every(v => !!num(v)), OR: a => a.flat(3).some(v => !!num(v)), NOT: ([x]) => !num(one(x)),
      SUMIF: ([r, c, v]) => { const f = crit(c), t = (v ?? r).flat(); if (t.length !== r.flat().length) no(); return sum(r.flat().flatMap((x, i) => f(x) && typeof t[i] === 'number' ? [t[i]] : [])); }, COUNTIF: ([r, c]) => r.flat().filter(crit(c)).length, AVERAGEIF: ([r, c, v]) => { const f = crit(c), t = (v ?? r).flat(), n = r.flat().flatMap((x, i) => f(x) && typeof t[i] === 'number' ? [t[i]] : []); return n.length ? sum(n) / n.length : no(); }, SUMIFS: ([v, ...a]) => { const p = two(a); return sum(v.flat().filter((x, i) => typeof x === 'number' && ifs(p, i))); }, COUNTIFS: a => { const p = two(a); return p[0][0].filter((_, i) => ifs(p, i)).length; }, VLOOKUP: ([k, t, c, e]) => { if (e === undefined || num(one(e))) no(); const w = one(k), h = t.find(r => typeof r[0] === typeof w && str(r[0]).toLowerCase() === str(w).toLowerCase()); return h ? h[num(one(c)) - 1] ?? no() : no(); }, LEN: ([x]) => str(one(x)).length, UPPER: ([x]) => str(one(x)).toUpperCase(), LOWER: ([x]) => str(one(x)).toLowerCase(), TRIM: ([x]) => str(one(x)).trim().replace(/ +/g, ' '), LEFT: ([x, n]) => str(one(x)).slice(0, num(one(n ?? 1))), CONCATENATE: a => a.map(x => str(one(x))).join(''), YEAR: ([x]) => new Date((num(one(x)) - 25569) * 864e5).getUTCFullYear(), MONTH: ([x]) => new Date((num(one(x)) - 25569) * 864e5).getUTCMonth() + 1, DAY: ([x]) => new Date((num(one(x)) - 25569) * 864e5).getUTCDate(), DATE: ([y, m, d]) => serial(num(one(y)), num(one(m)), num(one(d))) };
    const run = (f, home) => {
      const re = /\s*(?:(\d+\.?\d*(?:E[-+]?\d+)?|\.\d+)|"((?:[^"]|"")*)"|(?:(?:'((?:[^']|'')+)'|([\wÄÖÜäöüß.]+))!)?(\$?[A-Z]{1,3}\$?\d+)(?::(\$?[A-Z]{1,3}\$?\d+))?(?![\w(])|([A-Z_][\w.]*)\s*(\()|(TRUE|FALSE)\b|(<=|>=|<>|[-+*/^&=<>(),%]))/giy, tk = []; let m; re.lastIndex = 0; f = f.trim(); while (re.lastIndex < f.length) { m = re.exec(f); if (!m) no(); tk.push(m); } let i = 0; const op = (...o) => tk[i]?.[10] !== undefined && o.includes(tk[i][10]) ? tk[i++][10] : null;
      const cmp = () => { let a = cat(), o; while ((o = op('=', '<>', '<', '>', '<=', '>='))) { let x = one(a), y = one(cat()); if (x === null) x = typeof y === 'string' ? '' : 0; if (y === null) y = typeof x === 'string' ? '' : 0; if (typeof x === 'string' && typeof y === 'string') { x = x.toLowerCase(); y = y.toLowerCase(); } else if (typeof x !== typeof y) { if (o === '=') { a = false; continue; } if (o === '<>') { a = true; continue; } no(); } a = o === '=' ? x === y : o === '<>' ? x !== y : o === '<' ? x < y : o === '>' ? x > y : o === '<=' ? x <= y : x >= y; } return a; };
      const cat = () => { let a = add(); while (op('&')) a = str(one(a)) + str(one(add())); return a; }, add = () => { let a = mul(), o; while ((o = op('+', '-'))) { const y = num(one(mul())); a = +(o === '+' ? num(one(a)) + y : num(one(a)) - y).toPrecision(15); } return a; }, mul = () => { let a = pow(), o; while ((o = op('*', '/'))) { const y = num(one(pow())); if (o === '/' && !y) no(); a = +(o === '*' ? num(one(a)) * y : num(one(a)) / y).toPrecision(15); } return a; }, pow = () => { let a = una(); while (op('^')) a = num(one(a)) ** num(one(una())); return a; }, una = () => { const o = op('-', '+'); if (o) { const v = num(one(una())); return o === '-' ? -v : v; } let a = atom(); while (op('%')) a = num(one(a)) / 100; return a; };
      const skip = () => { let d = 0; for (; i < tk.length; i++) { const t = tk[i]; if (t[8] || t[10] === '(') d++; else if (t[10] === ')') { if (!d) return; d--; } else if (t[10] === ',' && !d) return; } };
      const atom = () => {
        if (op('(')) { const v = cmp(); if (!op(')')) no(); return v; } const t = tk[i++]; if (!t) no(); if (t[1] !== undefined) return +t[1]; if (t[2] !== undefined) return t[2].replace(/""/g, '"'); if (t[9]) return /true/i.test(t[9]);
        if (t[5]) { const n = (t[3]?.replace(/''/g, "'") ?? t[4])?.toLowerCase(), s = n ? b.sheets.find(x => x.name.toLowerCase() === n) ?? no() : home, [c, r] = addr(t[5]); if (!t[6]) return cell(s, c, r); const [d, e] = addr(t[6]); if ((d - c + 1) * (e - r + 1) > 2e5) no(); return Array.from({ length: e - r + 1 }, (_, y) => Array.from({ length: d - c + 1 }, (_, x) => cell(s, c + x, r + y))); }
        if (t[7]) { const n = t[7].toUpperCase(), a = []; if (n === 'IF') { const c = num(one(cmp())); let v = !c ? false : null; if (op(',')) { if (c) v = one(cmp()); else skip(); } if (op(',')) { if (!c) v = one(cmp()); else skip(); } if (!op(')')) no(); return v ?? 0; } if (!F[n]) no(); if (!op(')')) { do a.push(cmp()); while (op(',')); if (!op(')')) no(); } return F[n](a); } no();
      };
      const v = cmp(); if (i < tk.length) no(); return one(v) ?? 0;
    };
    for (const s of b.sheets) for (const o of s.cells.values()) if (o.f) { let v; try { v = cell(s, o.c, o.r); } catch { v = undefined; } o.res = v; }
  };
  const cx = (p, ref, s, v, res) => { const a = `<${p}c r="${ref}"${s ? ` s="${s}"` : ''}`; return v.k === 'f' ? `${a}${typeof res === 'string' ? ' t="str"' : typeof res === 'boolean' ? ' t="b"' : ''}><${p}f>${esc(v.v)}</${p}f>${res === undefined ? '' : `<${p}v>${esc(typeof res === 'boolean' ? +res : res)}</${p}v>`}</${p}c>` : v.k === 's' ? `${a} t="inlineStr"><${p}is><${p}t xml:space="preserve">${esc(v.v)}</${p}t></${p}is></${p}c>` : v.k === 'n' ? `${a}><${p}v>${v.v}</${p}v></${p}c>` : v.k === 'b' ? `${a} t="b"><${p}v>${v.v}</${p}v></${p}c>` : s ? a + '/>' : ''; };
  const styled = async (b, base, kind) => { // Neue Darstellung auf Grundlage einer vorhandenen: Datum, Prozent oder Euro.
    if (!kind || !b.styleFile || (kind === 'date' && b.xfs[base] === 'date') || (kind === 'pct' && b.xfs[base] === 'pct')) return base; const key = base + kind; b.made ??= {}; if (key in b.made) return b.made[key];
    let x = await b.z.text(b.styleFile), t = parse(x); const root = t.c.find(k => k.n === 'styleSheet'), p = root.q.replace('styleSheet', ''), xfs = all(t, 'cellXfs')[0], xf = xfs.c.filter(k => k.n === 'xf'), nf = all(t, 'numFmts')[0], id = Math.max(163, ...all(t, 'numFmt').map(k => +attr(k, 'numFmtId'))) + 1, fmt = `<${p}numFmt numFmtId="${id}" formatCode="${esc(FMT[kind])}"/>`;
    const src = xf[base] ?? xf[0], neu = x.slice(src.s, src.e).replace(/\s(?:numFmtId|applyNumberFormat)="[^"]*"/g, '').replace(/^<[\w:]+/, `$& numFmtId="${id}" applyNumberFormat="1"`);
    z2(b).set(b.styleFile, splice(x, [[xfs.s, xfs.i, `<${p}cellXfs count="${xf.length + 1}">`], [xfs.o, xfs.o, neu], nf ? [nf.s, nf.i, `<${p}numFmts count="${all(nf, 'numFmt').length + 1}">`] : [root.i, root.i, `<${p}numFmts count="1">${fmt}</${p}numFmts>`], ...(nf ? [[nf.o, nf.o, fmt]] : [])])); await b.styles(); return b.made[key] = xf.length;
  }, z2 = b => b.z;
  // Schreibt alle geänderten Zellen eines Blatts auf einmal zurück.
  const flush = async (b, touched) => {
    const ch = new Map(); for (const [s, c, r, v, st] of touched) { await b.load(s); const old = s.cells.get(r * 20000 + c); if (old?.array || (old?.f && attr(kid(old.k ?? { c: [] }, 'f'), 't') === 'array')) throw new Error(`${colS(c)}${r} gehört zu einer Matrixformel und bleibt deshalb unverändert.`); const o = { r, c, new: v, s: st ?? old?.s ?? 0, k: old?.k, f: v.k === 'f' ? v.v : undefined, v: v.k === 'f' || !v.k ? null : v.k === 'b' ? !!v.v : v.v }; s.cells.set(r * 20000 + c, o); (ch.get(s) ?? ch.set(s, 1).get(s)); }
    await calc(b); let killed = false;
    for (const s of b.sheets) {
      if (!ch.has(s) && ![...s.cells.values()].some(o => o.f && o.res !== o.v)) continue; const root = s.tree.c.find(k => k.n === 'worksheet'), p = root.q.replace('worksheet', ''), edits = [], add = new Map();
      for (const o of s.cells.values()) {
        const ref = colS(o.c) + o.r; if (!o.new && !o.f) continue; if (!o.new) { if (o.array) { const v = kid(o.k, 'v'); if (v) edits.push([v.s, v.e, '']); continue; } o.new = { k: 'f', v: o.f }; }
        if (o.k) { if (kid(o.k, 'f')) killed = true; edits.push([o.k.s, o.k.e, cx(p, ref, o.s, o.new, o.res)]); } else (add.get(o.r) ?? add.set(o.r, []).get(o.r)).push(o);
      }
      const sd = all(s.tree, 'sheetData')[0], rows = [...s.rows].sort((a, c) => a[0] - c[0]); let blocks = '';
      for (const [r, list] of [...add].sort((a, c) => a[0] - c[0])) {
        list.sort((a, c) => a.c - c.c); const k = s.rows.get(r), body = o => cx(p, colS(o.c) + o.r, o.s, o.new, o.res);
        if (k) { if (k.self) edits.push([k.s, k.e, x0(s.xml, k).replace(/\/>$/, '>') + list.map(body).join('') + `</${k.q}>`]); else for (const o of list) { const nx = k.c.find(x => x.n === 'c' && addr(attr(x, 'r') ?? 'A1')[0] > o.c); edits.push([nx ? nx.s : k.o, nx ? nx.s : k.o, body(o), o.c]); } const sp = /\sspans="[^"]*"/.exec(x0(s.xml, k)); if (sp && !k.self) edits.push([k.s + sp.index, k.s + sp.index + sp[0].length, '']); }
        else { const t = `<${p}row r="${r}">${list.map(body).join('')}</${p}row>`, nx = rows.find(x => x[0] > r); if (nx) edits.push([nx[1].s, nx[1].s, t, r]); else blocks += t; }
      }
      // Mehrere Einfügungen an derselben Stelle müssen in der richtigen Reihenfolge landen.
      const same = new Map(), rest = []; for (const e of edits) if (e.length === 4) (same.get(e[0]) ?? same.set(e[0], []).get(e[0])).push(e); else rest.push(e); for (const [at, l] of same) rest.push([at, at, l.sort((a, c) => a[3] - c[3]).map(e => e[2]).join('')]);
      if (blocks || sd.self) rest.push(sd.self ? [sd.s, sd.e, `<${sd.q}>${blocks}</${sd.q}>`] : [sd.o, sd.o, blocks]);
      const dim = all(s.tree, 'dimension')[0]; if (dim) { const k = [...s.cells.values()]; if (k.length) { let a = 1e9, c = 0, d = 1e9, e = 0; for (const o of k) { a = Math.min(a, o.c); c = Math.max(c, o.c); d = Math.min(d, o.r); e = Math.max(e, o.r); } rest.push([dim.s, dim.e, `<${dim.q} ref="${colS(a)}${d}:${colS(c)}${e}"/>`]); } }
      // Einfügen vor Ersetzen an gleicher Stelle: von hinten nach vorn, bei Gleichstand zuerst die Ersetzung.
      rest.sort((a, c) => c[0] - a[0] || (c[1] - c[0]) - (a[1] - a[0])); let x = s.xml; for (const [f, t, n] of rest) x = x.slice(0, f) + n + x.slice(t); b.z.set(s.file, x); delete s.cells;
    }
    if (killed) { const c = b.rels.find(r => r.type === 'calcChain')?.to; if (c && b.z.has(c)) await drop(b.z, c, b.main); }
    let w = await b.z.text(b.main); const t = parse(w), cp = all(t, 'calcPr')[0]; if (cp && !/fullCalcOnLoad/.test(cp.at)) b.z.set(b.main, w.slice(0, cp.s) + w.slice(cp.s, cp.e).replace(/\/?>$/, m => ' fullCalcOnLoad="1"' + m) + w.slice(cp.e));
  }, x0 = (x, k) => x.slice(k.s, k.i);
  const addSheet = async (b, name) => {
    name = String(name).replace(/[\\/?*[\]:]/g, ' ').trim().slice(0, 31) || 'Tabelle'; if (b.sheets.some(s => s.name.toLowerCase() === name.toLowerCase())) throw new Error(`Das Blatt „${name}“ gibt es schon.`); const f = i => `xl/worksheets/sheet${i}.xml`, n = f(free(b.z, f)); b.z.set(n, `${HEAD}<worksheet xmlns="${S}"><sheetData/></worksheet>`); await addType(b.z, n, XT + 'worksheet+xml');
    const id = await addRel(b.z, b.main, 'worksheet', n.replace('xl/', '')), x = await b.z.text(b.main), t = parse(x), sh = all(t, 'sheets')[0], p = sh.q.replace('sheets', ''), no = Math.max(0, ...all(t, 'sheet').map(k => +attr(k, 'sheetId'))) + 1, tag = `<${p}sheet name="${esc(name)}" sheetId="${no}" xmlns:r="${REL}" r:id="${id}"/>`; b.z.set(b.main, sh.self ? splice(x, [[sh.s, sh.e, `<${sh.q}>${tag}</${sh.q}>`]]) : splice(x, [[sh.o, sh.o, tag]])); const s = { name, file: n }; b.sheets.push(s); return s;
  };
  const layout = async (b, s, rows, head) => { // Kopfzeile fixieren und Spalten passend breit machen
    const w = Array.from({ length: Math.max(...rows.map(r => r.length)) }, (_, j) => Math.min(60, Math.max(10, ...rows.map(r => /^=/.test(String(r[j] ?? '')) ? 14 : String(r[j] ?? '').split('\n').reduce((m, l) => Math.max(m, l.length), 0) + 3)))), x = await b.z.text(s.file), view = head ? `<sheetViews><sheetView workbookViewId="0"><pane ySplit="${head}" topLeftCell="A${head + 1}" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews>` : '';
    b.z.set(s.file, x.replace('<sheetData', `${view}<cols>${w.map((v, i) => `<col min="${i + 1}" max="${i + 1}" width="${v}" customWidth="1"/>`).join('')}</cols><sheetData`)); delete s.cells;
  };
  const german = rows => rows.some(r => r.some(c => typeof c === 'string' && /^[-+]?(\d{1,3}(\.\d{3})*|\d+),\d+\s*(€|EUR|%)?$/.test(c.trim())));
  const fill = async (b, s, at, rows, headStyle) => { const out = [], de = german(rows), [c0, r0] = at; await b.load(s); for (const [i, r] of rows.entries()) for (const [j, v] of r.entries()) { const val = value(typeof v === 'string' ? v.replace(/^\*\*(.*)\*\*$/, '$1') : v, de), c = c0 + j, y = r0 + i, old = s.cells.get(y * 20000 + c); let st = old?.s; if (st === undefined) { const up = r0 > 1 && s.cells.get((r0 - 1) * 20000 + c), up2 = r0 > 2 && s.cells.get((r0 - 2) * 20000 + c); st = headStyle !== undefined && !i ? headStyle : up && up2 && up.s === up2.s ? up.s : 0; } if (val.k === 'f' && !st && i && headStyle !== undefined) { const fs = rows.slice(1, i).map(q => value(q[j], de)).filter(q => q.k && q.k !== 'f'); if (fs.length && fs.every(q => q.k === 'n' && q.f === fs[0].f)) val.f = fs[0].f; else if (!fs.length && /^[A-Z]+\d+\*/.test(val.v)) { const q = value(rows[i][colN(/\*([A-Z]+)/.exec(val.v)?.[1] ?? 'A') - c0], de); if (q.f === 'eur') val.f = 'eur'; } else if (!fs.length && /^SUM\(/.test(val.v)) val.f = out.filter(o => o[1] === c0 + j && o[5]).pop()?.[5]; } out.push([s, c, y, val, await styled(b, st, val.f), val.f]); } return out; };
  const growTable = async (b, s, r0, n) => { for (const r of (await rels(b.z, s.file)).filter(r => r.type === 'table')) { const x = await b.z.text(r.to), t = all(parse(x), 'table')[0], ref = attr(t, 'ref'), [a, e] = ref.split(':'), [c, y] = addr(e); if (y === r0 - 1 && !+(attr(t, 'totalsRowCount') ?? 0)) b.z.set(r.to, x.split(`ref="${ref}"`).join(`ref="${a}:${colS(c)}${y + n}"`)); } };
  const editXlsx = async (z, e, list) => {
    const b = await Book.open(z);
    if (e.find) { const s0 = e.sheet !== undefined ? [b.sheet(e.sheet)] : b.sheets, t = []; let n = 0; for (const s of s0) { await b.load(s); for (const o of s.cells.values()) if (!o.f && typeof o.v === 'string' && flat(o.v).includes(flat(e.find))) { const k = flat(o.v).split(flat(e.find)).length - 1; n += k; const neu = e.all ? flat(o.v).split(flat(e.find)).join(e.replace) : flat(o.v).replace(flat(e.find), () => e.replace); t.push([s, o.c, o.r, { k: 's', v: neu }]); } } const msg = found(e, n); await flush(b, t); return msg; }
    if (e.newSheet) { const s = await addSheet(b, e.newSheet); if (e.rows?.length) { const hs = await head(b); await flush(b, await fill(b, s, [1, 1], e.rows, hs)); await layout(b, s, e.rows, 1); } return `Blatt „${s.name}“ angelegt`; }
    const s = b.sheet(e.sheet); await b.load(s);
    if (e.rows) { const last = Math.max(0, ...[...s.cells.values()].filter(o => o.f || (o.v !== null && o.v !== '')).map(o => o.r)), at = e.cell ? addr(e.cell) : [Math.min(...[...s.cells.values()].filter(o => o.r === last && (o.f || o.v !== null)).map(o => o.c), last ? 1e5 : 1), last + 1]; if (!e.rows.length) throw new Error('rows ist leer.'); const t = await fill(b, s, at, e.rows); await flush(b, t); if (!e.cell) await growTable(b, s, at[1], e.rows.length); return `${e.rows.length} Zeilen ab ${colS(at[0])}${at[1]} geschrieben`; }
    if (e.cell && e.value !== undefined) { const at = addr(e.cell); await flush(b, await fill(b, s, at, [[e.value]])); await b.load(s); const o = s.cells.get(at[1] * 20000 + at[0]); return `${e.cell} = ${o ? (await Book.open(z), b.show(o)) : '(leer)'}`; }
    throw new Error(HELP);
  };
  const head = async b => { // Blaue Kopfzeile in der vorhandenen Datei anlegen
    if (!b.styleFile) return 0; if (b.headStyle) return b.headStyle; const x = await b.z.text(b.styleFile), t = parse(x), [fo, fi, xf] = ['fonts', 'fills', 'cellXfs'].map(n => all(t, n)[0]), p = fo.q.replace('fonts', ''), n = k => k.c.filter(c => c.n !== '#').length, up = (k, tag) => [[k.s, k.i, `<${k.q} count="${n(k) + 1}">`], [k.o, k.o, tag]];
    b.z.set(b.styleFile, splice(x, [...up(fo, `<${p}font><${p}b/><${p}sz val="11"/><${p}color rgb="FFFFFFFF"/><${p}name val="Calibri"/></${p}font>`), ...up(fi, `<${p}fill><${p}patternFill patternType="solid"><${p}fgColor rgb="FF003A66"/></${p}patternFill></${p}fill>`), ...up(xf, `<${p}xf numFmtId="0" fontId="${n(fo)}" fillId="${n(fi)}" borderId="0" xfId="0" applyFont="1" applyFill="1"/>`)])); await b.styles(); return b.headStyle = n(xf);
  };
  const newXlsx = async md => {
    const z = new Zip(), m = 'xl/workbook.xml'; z.set('[Content_Types].xml', `${HEAD}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>`);
    await addType(z, m, XT + 'sheet.main+xml'); await addRel(z, '', 'officeDocument', m); z.set(m, `${HEAD}<workbook xmlns="${S}"><sheets></sheets><calcPr calcId="191029"/></workbook>`); await addRel(z, m, 'styles', 'styles.xml'); await addType(z, 'xl/styles.xml', XT + 'styles+xml');
    z.set('xl/styles.xml', `${HEAD}<styleSheet xmlns="${S}"><fonts count="1"><font><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/></cellXfs><cellStyles count="1"><cellStyle name="Standard" xfId="0" builtinId="0"/></cellStyles></styleSheet>`);
    const b = await Book.open(z), sheets = []; let cur; for (const k of blocks(md)) { if (k.k === 'h') { cur = { name: k.t.replace(/^Blatt:\s*/i, ''), rows: [] }; sheets.push(cur); continue; } if (!cur) sheets.push(cur = { name: 'Tabelle1', rows: [] }); if (k.k === 'table') { let r = k.rows; if (/^zeile$/i.test(r[0][0]) && r[0].slice(1).every((c, i) => c === colS(i + 1))) r = r.slice(1).map(q => q.slice(1).map(c => c.replace(/^.*\{(=.+)\}$/, '$1'))); if (cur.rows.length) cur.rows.push([]); else cur.head = 1; cur.rows.push(...r); } else cur.rows.push([k.t ?? (k.lines ?? []).join('\n')]); }
    const full = sheets.filter(s => s.rows.length); if (!full.length) throw new Error('Für Excel braucht der Inhalt mindestens eine Markdown-Tabelle.'); let t = []; const hs = await head(b); for (const s of full) { const x = await addSheet(b, s.name); await layout(b, x, s.rows, s.head); t.push(...await fill(b, x, [1, 1], s.rows, s.head ? hs : undefined)); } await flush(b, t); return z;
  };

  // ---- PowerPoint
  const A = 'http://schemas.openxmlformats.org/drawingml/2006/main', P = 'http://schemas.openxmlformats.org/presentationml/2006/main', PT = 'application/vnd.openxmlformats-officedocument.presentationml.';
  const slides = async z => { const m = await mainPart(z), rs = await rels(z, m); return { m, list: all(parse(await z.text(m)), 'sldId').map(k => ({ k, f: rs.find(r => r.id === (/r:id="([^"]*)"/.exec(k.at) ?? [])[1])?.to })).filter(s => z.has(s.f)) }; };
  const readPptx = async z => { const out = []; for (const [i, s] of (await slides(z)).list.entries()) { const t = parse(await z.text(s.f)), hide = attr(all(t, 'sld')[0], 'show') === '0'; let title = ''; const body = []; const go = k => { for (const c of k.c) { if (c.n === 'sp') { const ty = attr(all(c, 'ph')[0], 'type'), ps = all(c, 'p').map(p => [+(attr(kid(p, 'pPr'), 'lvl') ?? 0), textOf(p, 'a')]).filter(x => x[1].trim()); if ((ty === 'title' || ty === 'ctrTitle') && !title) title = ps.map(x => x[1]).join(' '); else if (!['sldNum', 'dt', 'ftr'].includes(ty)) for (const [l, x] of ps) body.push('  '.repeat(l) + (ps.length > 1 ? '- ' : '') + x); } else if (c.n === 'tbl') body.push(...grid(all(c, 'tr').map(r => r.c.filter(x => x.n === 'tc').map(x => all(x, 'p').map(p => textOf(p, 'a')).join(' '))))); else if (c.n === 'pic') body.push(`[Bild: ${attr(all(c, 'cNvPr')[0], 'descr') || attr(all(c, 'cNvPr')[0], 'name')}]`); else if (c.n !== 'Fallback') go(c); } }; go(t); out.push(`# Folie ${i + 1}: ${title || '(ohne Titel)'}${hide ? ' (ausgeblendet)' : ''}`, ...body); const n = (await rels(z, s.f)).find(r => r.type === 'notesSlide'); if (n && z.has(n.to)) { const x = all(parse(await z.text(n.to)), 'sp').filter(c => attr(all(c, 'ph')[0], 'type') === 'body').flatMap(c => all(c, 'p').map(p => textOf(p, 'a'))).filter(Boolean); if (x.length) out.push('Notizen: ' + x.join(' ')); } out.push(''); } return out.join('\n').trim(); };
  const ar = (s, sz, extra = '') => spans(s).map(r => `<a:r><a:rPr lang="de-DE"${sz ? ` sz="${sz}"` : ''}${r.b ? ' b="1"' : ''}${r.i ? ' i="1"' : ''}>${extra}${r.m ? '<a:latin typeface="Consolas"/>' : ''}</a:rPr><a:t>${esc(r.t)}</a:t></a:r>`).join('');
  const addSlides = async (z, md, after, load) => {
    const groups = []; for (const b of blocks(md)) { if (b.k === 'hr') { groups.push({ b: [] }); continue; } if (b.k === 'h' && b.l <= 2) { const g = groups[groups.length - 1]; if (g && !g.t && !g.b.length) g.t = b.t; else groups.push({ t: b.t, b: [] }); continue; } if (!groups.length) groups.push({ b: [] }); groups[groups.length - 1].b.push(b); }
    const { m, list } = await slides(z), px = await z.text(m), pt = parse(px), sz = all(pt, 'sldSz')[0], W0 = +attr(sz, 'cx') || 12192000, H0 = +attr(sz, 'cy') || 6858000, lay = [];
    for (const r of (await rels(z, m)).filter(r => r.type === 'slideMaster')) for (const l of (await rels(z, r.to)).filter(l => l.type === 'slideLayout')) if (!lay.some(x => x.f === l.to)) { const t = parse(await z.text(l.to)); lay.push({ f: l.to, type: attr(all(t, 'sldLayout')[0], 'type'), ph: all(t, 'ph').map(p => ({ type: attr(p, 'type'), idx: attr(p, 'idx') })) }); } if (!lay.length) throw new Error('Die Präsentation hat keine Folienlayouts.');
    const obj = lay.find(l => l.type === 'obj') ?? lay.find(l => l.ph.some(p => p.type === 'title') && l.ph.some(p => !p.type || p.type === 'body')) ?? lay[0], only = lay.find(l => l.type === 'titleOnly') ?? obj, first = lay.find(l => l.type === 'title') ?? obj, ids = [];
    for (const [gi, g] of groups.entries()) {
      const f = i => `ppt/slides/slide${i}.xml`, n = f(free(z, f)), big = g.b.find(b => b.k === 'table' || b.k === 'img'), text = g.b.filter(b => b.k !== 'table' && b.k !== 'img'), start = !gi && !list.length && groups.length > 1 && !big && text.length <= 2 && text.every(b => b.k === 'p' || b.k === 'h'), L = start ? first : big && !text.length ? only : obj, tp = L.ph.find(p => p.type === 'title' || p.type === 'ctrTitle'), bp = L.ph.find(p => p.type === 'subTitle' || (!['title', 'ctrTitle', 'dt', 'ftr', 'sldNum', 'pic'].includes(p.type))); z.set(n, 'x'); let id = 2;
      const ph = p => `<p:nvPr><p:ph${p.type ? ` type="${p.type}"` : ''}${p.idx ? ` idx="${p.idx}"` : ''}/></p:nvPr>`, lines = text.reduce((s, b) => s + (b.k === 'code' ? b.lines.length : Math.ceil(b.t.length / (big ? 42 : 85)) || 1), 0), cap = big ? 9 : 10, fs = start ? 0 : lines > cap ? Math.max(1000, Math.round(20 * cap / lines) * 100) : 0;
      const xf = (x, y, w, h) => `<a:xfrm><a:off x="${Math.round(x)}" y="${Math.round(y)}"/><a:ext cx="${Math.round(w)}" cy="${Math.round(h)}"/></a:xfrm>`, half = big && text.length, bx = W0 * .06, by = H0 * .25, bw = W0 * .88, bh = H0 * .65;
      const paras = text.flatMap(b => b.k === 'code' ? b.lines.map(l => `<a:p><a:pPr marL="0" indent="0"><a:buNone/></a:pPr><a:r><a:rPr lang="de-DE" sz="${fs || 1400}"><a:latin typeface="Consolas"/></a:rPr><a:t>${esc(l)}</a:t></a:r></a:p>`) : b.k === 'li' ? [`<a:p>${b.l || b.num ? `<a:pPr${b.l ? ` lvl="${b.l}"` : ''}>${b.num ? '<a:buFont typeface="+mj-lt"/><a:buAutoNum type="arabicPeriod"/>' : ''}</a:pPr>` : ''}${ar(b.t, fs)}</a:p>`] : [`<a:p>${start ? '' : '<a:pPr marL="0" indent="0"><a:buNone/></a:pPr>'}${ar(b.k === 'h' ? `**${b.t}**` : b.t, fs)}</a:p>`]).join('');
      let sh = ''; if (tp) sh += `<p:sp><p:nvSpPr><p:cNvPr id="${id++}" name="Titel"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr>${ph(tp)}</p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p>${ar(g.t ?? '')}</a:p></p:txBody></p:sp>`; if (bp && paras) sh += `<p:sp><p:nvSpPr><p:cNvPr id="${id++}" name="Inhalt"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr>${ph(bp)}</p:nvSpPr><p:spPr>${half ? xf(bx, by, bw * .46, bh) : ''}</p:spPr><p:txBody><a:bodyPr><a:normAutofit/></a:bodyPr><a:lstStyle/>${paras}</p:txBody></p:sp>`;
      const ox = half ? bx + bw * .5 : bx, ow = half ? bw * .5 : bw; let rel = []; await addRel(z, n, 'slideLayout', '../' + L.f.replace('ppt/', ''));
      if (big?.k === 'table') { const c = Math.max(...big.rows.map(r => r.length)), rh = Math.min(420000, bh / big.rows.length), fz = Math.max(900, Math.min(1600, Math.round(rh / 12700 * .48) * 100)); sh += `<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="${id++}" name="Tabelle"/><p:cNvGraphicFramePr><a:graphicFrameLocks noGrp="1"/></p:cNvGraphicFramePr><p:nvPr/></p:nvGraphicFramePr>${xf(ox, by, ow, rh * big.rows.length).replace(/a:xfrm/g, 'p:xfrm')}<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid>${Array(c).fill(`<a:gridCol w="${Math.floor(ow / c)}"/>`).join('')}</a:tblGrid>${big.rows.map((r, i) => `<a:tr h="${Math.round(rh)}">${Array.from({ length: c }, (_, j) => `<a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p>${ar(r[j] ?? '', fz, `<a:solidFill><a:srgbClr val="${i ? '12283A' : 'FFFFFF'}"/></a:solidFill>`)}</a:p></a:txBody><a:tcPr marT="30000" marB="30000" anchor="ctr"><a:solidFill><a:srgbClr val="${!i ? '003A66' : i % 2 ? 'FFFFFF' : 'EAF2F9'}"/></a:solidFill></a:tcPr></a:tc>`).join('')}</a:tr>`).join('')}</a:tbl></a:graphicData></a:graphic></p:graphicFrame>`; }
      else if (big) { const p = await picture(z, n, big.src, load), q = Math.min(ow / p.w, bh / p.h), w = Math.round(p.w * q), h = Math.round(p.h * q); sh += `<p:pic><p:nvPicPr><p:cNvPr id="${id++}" name="Bild" descr="${esc(big.alt)}"/><p:cNvPicPr><a:picLocks noChangeAspect="1"/></p:cNvPicPr><p:nvPr/></p:nvPicPr>${pic(p.id, { x: Math.round(ox + (ow - w) / 2), y: Math.round(by) }, w, h, 'p')}</p:pic>`; }
      z.set(n, `${HEAD}<p:sld xmlns:a="${A}" xmlns:r="${REL}" xmlns:p="${P}"><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>${sh}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>`); await addType(z, n, PT + 'slide+xml'); ids.push(await addRel(z, m, 'slide', n.replace('ppt/', '')));
    }
    let no = Math.max(255, ...all(pt, 'sldId').map(k => +attr(k, 'id'))), tags = ids.map(i => `<p:sldId id="${++no}" r:id="${i}"/>`).join(''), L = all(pt, 'sldIdLst')[0]; const x = await z.text(m);
    if (!L) { const ml = all(pt, 'sldMasterIdLst')[0]; z.set(m, x.slice(0, ml.e) + `<p:sldIdLst>${tags}</p:sldIdLst>` + x.slice(ml.e)); } else { const at = after === undefined ? L.o : after <= 0 ? L.i : list[Math.min(after, list.length) - 1]?.k.e ?? L.o; z.set(m, L.self ? splice(x, [[L.s, L.e, `<p:sldIdLst>${tags}</p:sldIdLst>`]]) : x.slice(0, at) + tags + x.slice(at)); } return groups.length;
  };
  const editPptx = async (z, e, load) => {
    const { m, list } = await slides(z), use = e.slide ? [list[e.slide - 1] ?? (() => { throw new Error(`Es gibt nur ${list.length} Folien.`); })()] : list;
    if (e.find) { const c = { n: 0 }; for (const s of use) { const fs = [s.f, ...(await rels(z, s.f)).filter(r => r.type === 'notesSlide' && z.has(r.to)).map(r => r.to)]; for (const f of fs) { const x = await z.text(f), y = replaceText(x, 'p', 'a', e, c); if (x !== y) z.set(f, y); } } return found(e, c.n); }
    if (e.deleteSlide) { const s = list[e.deleteSlide - 1]; if (!s) throw new Error(`Es gibt nur ${list.length} Folien.`); if (list.length === 1) throw new Error('Die letzte Folie bleibt stehen.'); const x = await z.text(m), id = attr(s.k, 'id'), sec = all(parse(x), 'sldId').filter(k => attr(k, 'id') === id); z.set(m, splice(x, sec.map(k => [k.s, k.e, '']))); const n = (await rels(z, s.f)).find(r => r.type === 'notesSlide')?.to; if (n) await drop(z, n); await drop(z, s.f, m); return `Folie ${e.deleteSlide} gelöscht`; }
    if (e.insert && e.after === undefined && e.before === undefined) return `${await addSlides(z, e.insert, e.afterSlide, load)} Folien eingefügt`;
    const key = e.delete ?? e.after ?? e.before; if (!key) throw new Error(HELP);
    for (const s of use) { const x = await z.text(s.f); let p; try { p = findPara(parse(x), 'a', key); } catch { continue; } const tr = inside(p, 'tr');
      if (e.delete) { const sib = p.up.c.filter(c => c.n === 'p'); z.set(s.f, splice(x, [tr ? [tr.s, tr.e, ''] : sib.length > 1 ? [p.s, p.e, ''] : [p.s, p.e, '<a:p/>']])); return tr ? 'Tabellenzeile gelöscht' : 'Absatz gelöscht'; }
      if (e.row) { if (!tr) throw new Error('„after“ muss Text aus einer Tabellenzeile sein.'); const at = e.after ? tr.e : tr.s; z.set(s.f, x.slice(0, at) + row(tr, e.row, 'a', x) + x.slice(at)); return 'Tabellenzeile eingefügt'; }
      if (e.insert) { const at = e.after ? p.e : p.s, neu = blocks(e.insert).map(b => { const seg = pieces(p, 'a'); return splice(x.slice(p.s, p.e), seg.map((q, i) => [q.k.s - p.s, q.k.e - p.s, i ? '' : `<a:t>${esc(spans(b.t ?? '').map(y => y.t).join(''))}</a:t>`])); }).join(''); z.set(s.f, x.slice(0, at) + neu + x.slice(at)); return 'Absatz eingefügt'; } }
    throw new Error(`Der Text „${key}“ kommt nicht vor.`);
  };
  const newPptx = async (md, load) => {
    const z = new Zip(), m = 'ppt/presentation.xml', ns = `xmlns:a="${A}" xmlns:r="${REL}" xmlns:p="${P}"`, tree = s => `<p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>${s}</p:spTree>`;
    z.set('[Content_Types].xml', `${HEAD}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>`); await addType(z, m, PT + 'presentation.main+xml'); await addRel(z, '', 'officeDocument', m);
    const sp = (id, name, ph, x, y, w, h, body = '', txt = '') => `<p:sp><p:nvSpPr><p:cNvPr id="${id}" name="${name}"/><p:cNvSpPr>${ph ? '<a:spLocks noGrp="1"/>' : ''}</p:cNvSpPr><p:nvPr>${ph}</p:nvPr></p:nvSpPr><p:spPr>${w ? `<a:xfrm><a:off x="${x}" y="${y}"/><a:ext cx="${w}" cy="${h}"/></a:xfrm>${ph ? '' : `<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:schemeClr val="accent1"/></a:solidFill><a:ln><a:noFill/></a:ln>`}` : ''}</p:spPr><p:txBody><a:bodyPr${body}><a:normAutofit/></a:bodyPr><a:lstStyle>${txt}</a:lstStyle><a:p><a:endParaRPr lang="de-DE"/></a:p></p:txBody></p:sp>`;
    const M = 'ppt/slideMasters/slideMaster1.xml', lv = (n, mar, sz, ch) => `<a:lvl${n}pPr marL="${mar}" indent="-285750" algn="l"><a:lnSpc><a:spcPct val="100000"/></a:lnSpc><a:spcBef><a:spcPts val="800"/></a:spcBef><a:buClr><a:schemeClr val="accent1"/></a:buClr><a:buFont typeface="Arial"/><a:buChar char="${ch}"/><a:defRPr sz="${sz}"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill><a:latin typeface="+mn-lt"/></a:defRPr></a:lvl${n}pPr>`;
    const bar = sp(9, 'Balken', '', 731520, 1463040, 914400, 45720), num = sp(5, 'Nummer', '<p:ph type="sldNum" sz="quarter" idx="12"/>', 10728960, 6356350, 731520, 365125, ' anchor="ctr"', '<a:lvl1pPr algn="r"><a:defRPr sz="1100"><a:solidFill><a:schemeClr val="accent1"/></a:solidFill></a:defRPr></a:lvl1pPr>').replace('<a:endParaRPr lang="de-DE"/>', '<a:fld id="{B6F15528-21DE-4FAA-801E-634DDDAF4B2B}" type="slidenum"><a:rPr lang="de-DE"/><a:t>‹Nr.›</a:t></a:fld>');
    const L = [['title', 'Titelfolie', sp(2, 'Titel', '<p:ph type="ctrTitle"/>', 914400, 1920240, 10363200, 1554480, ' anchor="b"', '<a:lvl1pPr algn="l"><a:defRPr sz="4400" b="1"><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill></a:defRPr></a:lvl1pPr>') + sp(3, 'Untertitel', '<p:ph type="subTitle" idx="1"/>', 914400, 3657600, 10363200, 1188720, '', '<a:lvl1pPr marL="0" indent="0"><a:buNone/><a:defRPr sz="2200"><a:solidFill><a:srgbClr val="9AD3FA"/></a:solidFill></a:defRPr></a:lvl1pPr>'), '<p:bg><p:bgPr><a:solidFill><a:srgbClr val="002744"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>'], ['obj', 'Titel und Inhalt', sp(2, 'Titel', '<p:ph type="title"/>') + sp(3, 'Inhalt', '<p:ph idx="1"/>') + bar + num, ''], ['titleOnly', 'Nur Titel', sp(2, 'Titel', '<p:ph type="title"/>') + bar + num, '']]; let lids = '';
    for (const [i, [type, name, body, bg]] of L.entries()) { const f = `ppt/slideLayouts/slideLayout${i + 1}.xml`; z.set(f, `${HEAD}<p:sldLayout ${ns} type="${type}" preserve="1"><p:cSld name="${name}">${bg}${tree(body)}</p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>`); await addType(z, f, PT + 'slideLayout+xml'); await addRel(z, f, 'slideMaster', '../slideMasters/slideMaster1.xml'); lids += `<p:sldLayoutId id="${2147483649 + i}" r:id="${await addRel(z, M, 'slideLayout', `../slideLayouts/slideLayout${i + 1}.xml`)}"/>`; } await addRel(z, M, 'theme', '../theme/theme1.xml'); await addType(z, M, PT + 'slideMaster+xml');
    z.set(M, `${HEAD}<p:sldMaster ${ns}><p:cSld><p:bg><p:bgPr><a:solidFill><a:schemeClr val="bg1"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>${tree(sp(2, 'Titel', '<p:ph type="title"/>', 731520, 457200, 10728960, 960120, ' anchor="b"') + sp(3, 'Inhalt', '<p:ph type="body" idx="1"/>', 731520, 1714500, 10728960, 4457700) + num)}</p:cSld><p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/><p:sldLayoutIdLst>${lids}</p:sldLayoutIdLst><p:txStyles><p:titleStyle><a:lvl1pPr algn="l"><a:buNone/><a:defRPr sz="3200" b="1"><a:solidFill><a:schemeClr val="tx2"/></a:solidFill><a:latin typeface="+mj-lt"/></a:defRPr></a:lvl1pPr></p:titleStyle><p:bodyStyle>${lv(1, 285750, 2000, '•')}${lv(2, 685800, 1800, '–')}${lv(3, 1085850, 1600, '•')}${lv(4, 1485900, 1600, '–')}</p:bodyStyle><p:otherStyle/></p:txStyles></p:sldMaster>`);
    const c = (n, v) => `<a:${n}><a:srgbClr val="${v}"/></a:${n}>`, sf = '<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>', font = '<a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/>'; z.set('ppt/theme/theme1.xml', `${HEAD}<a:theme xmlns:a="${A}" name="Kolk"><a:themeElements><a:clrScheme name="Kolk">${c('dk1', '12283A')}${c('lt1', 'FFFFFF')}${c('dk2', '003A66')}${c('lt2', 'EAF2F9')}${c('accent1', '1B75BB')}${c('accent2', '003A66')}${c('accent3', '5AA9E0')}${c('accent4', '7A8FA3')}${c('accent5', 'F2A33A')}${c('accent6', '8E6BBF')}${c('hlink', '1B75BB')}${c('folHlink', '5B6F82')}</a:clrScheme><a:fontScheme name="Kolk"><a:majorFont>${font}</a:majorFont><a:minorFont>${font}</a:minorFont></a:fontScheme><a:fmtScheme name="Kolk"><a:fillStyleLst>${sf.repeat(3)}</a:fillStyleLst><a:lnStyleLst>${`<a:ln w="9525">${sf}</a:ln>`.repeat(3)}</a:lnStyleLst><a:effectStyleLst>${'<a:effectStyle><a:effectLst/></a:effectStyle>'.repeat(3)}</a:effectStyleLst><a:bgFillStyleLst>${sf.repeat(3)}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>`); await addType(z, 'ppt/theme/theme1.xml', 'application/vnd.openxmlformats-officedocument.theme+xml');
    const mid = await addRel(z, m, 'slideMaster', 'slideMasters/slideMaster1.xml'); await addRel(z, m, 'theme', 'theme/theme1.xml'); z.set(m, `${HEAD}<p:presentation ${ns}><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="${mid}"/></p:sldMasterIdLst><p:sldIdLst></p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>`); await addSlides(z, md, undefined, load); return z;
  };

  // ---- OpenDocument (LibreOffice): nur lesen
  const readOdf = async z => { const t = parse(await z.text('content.xml')), txt = k => k.c.map(c => c.n === '#' ? c.t : c.n === 's' ? ' '.repeat(+(attr(c, 'c') ?? 1)) : c.n === 'tab' ? '\t' : c.n === 'line-break' ? '\n' : c.n === 'annotation' ? '' : txt(c)).join(''), out = []; const go = (k, l) => { for (const c of k.c) if (c.n === 'h') out.push('#'.repeat(+(attr(c, 'outline-level') ?? 1)) + ' ' + txt(c)); else if (c.n === 'p') { const s = txt(c); if (s.trim()) out.push((l ? '  '.repeat(l - 1) + '- ' : '') + s); } else if (c.n === 'list') go(c, l + 1); else if (c.n === 'page') { out.push('', `# Folie: ${attr(c, 'name')}`); go(c, l); } else if (c.n === 'table') { const r = []; for (const y of all(c, 'table-row')) { const v = []; for (const x of y.c.filter(x => /table-cell/.test(x.n))) { const n = +(attr(x, 'number-columns-repeated') ?? 1), s = all(x, 'p').map(txt).join(' '); if (n > 100 && !s) break; for (let i = 0; i < Math.min(n, 100); i++) v.push(s); } while (v.length && !v[v.length - 1]) v.pop(); if (v.length) r.push(v); } out.push('', `[Tabelle ${attr(c, 'name') ?? ''}]`, ...(r.length ? grid(r) : [])); } else if (c.n !== '#') go(c, l); }; go(t, 0); return out.join('\n').trim(); };

  const kind = n => /\.(docx|docm|dotx)$/i.test(n) ? 'docx' : /\.(xlsx|xlsm|xltx)$/i.test(n) ? 'xlsx' : /\.(pptx|pptm|potx)$/i.test(n) ? 'pptx' : /\.od[tsp]$/i.test(n) ? 'odf' : /\.(doc|xls|ppt|xlsb|rtf)$/i.test(n) ? 'alt' : null;
  globalThis.KolkOffice = {
    codec, kind,
    async read(name, u) { const k = kind(name); if (k === 'alt') throw new Error('Das alte Format .doc, .xls, .ppt, .xlsb und .rtf kann Kolk nicht lesen. Bitte in Office als .docx, .xlsx oder .pptx speichern.'); const z = await Zip.open(u); return { docx: readDocx, xlsx: readXlsx, pptx: readPptx, odf: readOdf }[k](z); },
    /// edits wird der Reihe nach angewendet. Geht eine Änderung nicht, bleibt die Datei ganz, wie sie war.
    async edit(name, u, edits, load) {
      const k = kind(name), z = await Zip.open(u), done = []; if (!['docx', 'xlsx', 'pptx'].includes(k)) throw new Error('Ändern geht nur bei .docx, .xlsx und .pptx.'); if (!edits?.length) throw new Error('Es fehlt die Liste edits.');
      for (const [i, e] of edits.entries()) try { if (e.find !== undefined) { if (!e.find) throw new Error('find ist leer.'); e.replace = String(e.replace ?? ''); } done.push(await { docx: editDocx, xlsx: editXlsx, pptx: editPptx }[k](z, e, load)); } catch (x) { throw new Error(`Änderung ${i + 1}: ${x.message} Es wurde nichts gespeichert.`); }
      return { bytes: await z.save(), done };
    },
    async create(name, md, load) { const k = kind(name), f = { docx: newDocx, xlsx: newXlsx, pptx: newPptx }[k]; if (!f || /[mx]$/i.test(name) && /\.(docm|xlsm|pptm|dotx|xltx|potx)$/i.test(name)) throw new Error('Erstellen geht für .docx, .xlsx und .pptx.'); return (await f(md, load)).save(); },
  };
})();
