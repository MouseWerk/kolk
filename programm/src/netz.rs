//! Internet für Chat und Kolk Code: suchen und Seiten lesen. Läuft über curl.exe und damit über denselben Proxy wie die Downloads.
use crate::{kern::*, laden::{hint, proxy, temp}};
use serde_json::json;
use std::{fs, io::{BufRead, Write}, path::PathBuf};

const SUCHE: &str = "https://mcp.exa.ai/mcp";
struct Weg(PathBuf); impl Drop for Weg { fn drop(&mut self) { del(&self.0) } }
struct Antwort { code: u16, typ: String, weiter: String, daten: Vec<u8> }

fn ruf(url: &str, body: Option<&J>) -> Res<Antwort> {
    let curl = system32("curl.exe"); if !curl.exists() { return fail("curl.exe fehlt (Windows 10 Version 1803 oder neuer nötig)."); } let (out, err, ein) = (Weg(temp("web")), Weg(temp("txt")), Weg(temp("json"))); let p = |w: &Weg| w.0.to_string_lossy().to_string();
    let mut a: Vec<String> = ["-sS", "--proto", "=http,https", "--ssl-revoke-best-effort", "--compressed", "--connect-timeout", "10", "--max-time", "45", "--max-filesize", "8000000", "-A", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Kolk", "-H", "Accept-Language: de,en;q=0.7", "-w", "%{stderr}\n@@%{http_code}\t%{content_type}\t%{redirect_url}", "-o", &p(&out), "--stderr", &p(&err)].map(String::from).to_vec();
    if let Some(b) = body { fs::write(&ein.0, b.to_string())?; a.extend(["-H", "Content-Type: application/json", "-H", "Accept: application/json, text/event-stream", "--data-binary", &format!("@{}", p(&ein))].map(String::from)); }
    a.extend(proxy::args(url)); a.push("--".into()); a.push(url.into()); let code = start(&curl, &a, None, true, None)?.wait()?.code().unwrap_or(-1); let t = String::from_utf8_lossy(&fs::read(&err.0).unwrap_or_default()).into_owned(); let (why, info) = t.rsplit_once("@@").unwrap_or((&t, ""));
    let mut i = info.trim_end_matches(['\r', '\n']).split('\t'); let http = i.next().and_then(|x| x.parse().ok()).unwrap_or(0); if http == 407 || code != 0 && why.contains("407") { return fail(hint(0, "407")); } if code == 63 { return fail("Die Datei ist zu groß zum Lesen."); } if code != 0 { return fail(hint(code, why)); }
    Ok(Antwort { code: http, typ: i.next().unwrap_or("").to_lowercase(), weiter: i.next().unwrap_or("").into(), daten: fs::read(&out.0).unwrap_or_default() })
}
/// Nur normale Webadressen ohne Zugangsdaten. Der Chat darf außerdem nicht auf Dienste dieses PCs zugreifen.
pub fn erlaubt(url: &str, lokal: bool) -> Res<()> {
    let bad = || fail("Die Adresse muss mit https:// oder http:// anfangen und darf keine Zugangsdaten enthalten."); let Some((s, rest)) = url.split_once("://") else { return bad() }; let host = rest.split(['/', '?', '#', '\\']).next().unwrap_or("").to_lowercase();
    if !["http", "https"].contains(&s.to_lowercase().as_str()) || host.is_empty() || host.contains('@') || url.chars().any(|c| c.is_whitespace() || c.is_control()) { return bad(); }
    let name = if host.starts_with('[') { host.split(']').next().unwrap_or("").trim_start_matches('[') } else { host.split(':').next().unwrap_or("") }.trim_end_matches('.');
    // Auch Schreibweisen wie 2130706433, 0x7f.1 oder ::ffff:127.0.0.1 meinen diesen PC.
    let zahl = !name.is_empty() && name.split('.').all(|x| x.parse::<u64>().is_ok() || x.starts_with("0x")); let hier = name == "localhost" || name.ends_with(".localhost") || name.contains(':') && (name == "::" || name == "::1" || name.contains("ffff:")) || zahl && (name.parse::<std::net::Ipv4Addr>().map_or(true, |i| i.is_loopback() || i.is_unspecified()));
    if hier && !lokal { return fail("Adressen auf diesem PC sind hier gesperrt."); } Ok(())
}
pub fn lesen(url: &str, lokal: bool) -> Res<String> {
    let mut u = url.trim().to_string(); if !u.contains("://") { u = format!("https://{u}"); }
    for _ in 0..8 {
        erlaubt(&u, lokal)?; let a = ruf(&u, None)?; if (300..400).contains(&a.code) && !a.weiter.is_empty() { u = a.weiter; continue; }
        if a.code >= 400 { return fail(match a.code { 401 | 403 => format!("Die Seite verweigert den Zugriff (Fehler {}). Vielleicht braucht sie eine Anmeldung, oder die Firma sperrt sie.", a.code), 404 | 410 => "Die Seite gibt es nicht (Fehler 404).".into(), c => format!("Die Seite antwortet mit Fehler {c}.") }); }
        if a.typ.contains("pdf") || a.daten.starts_with(b"%PDF") { return fail("Das ist eine PDF-Datei. Sie muss heruntergeladen und dann als Datei gelesen werden."); } if a.daten.iter().take(2000).any(|b| *b == 0) { return fail("Das ist keine Textseite."); }
        let t = match String::from_utf8(a.daten) { Ok(t) => t, Err(e) => e.into_bytes().iter().map(|b| *b as char).collect() }; let html = a.typ.contains("html") || t.trim_start().to_lowercase().starts_with("<!doctype html"); return Ok(format!("Quelle: {u}\n\n{}", if html { text(&t, &u) } else { t }));
    }
    fail("Die Seite leitet zu oft weiter.")
}
pub fn suchen(frage: &str) -> Res<String> {
    if frage.trim().is_empty() { return fail("Der Suchbegriff fehlt."); } let a = ruf(SUCHE, Some(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "web_search_exa", "arguments": { "query": frage, "numResults": 6 } } })))?;
    if a.code == 429 { return fail("Die Websuche ist gerade überlastet. Bitte später noch einmal versuchen oder eine bekannte Adresse direkt lesen."); } if a.code != 200 { return fail(format!("Die Websuche ist nicht erreichbar (Fehler {}). Bekannte Adressen lassen sich trotzdem direkt lesen.", a.code)); }
    let t = String::from_utf8_lossy(&a.daten).into_owned(); let j = t.lines().map(|l| l.strip_prefix("data:").unwrap_or(l)).chain([t.as_str()]).find_map(|l| serde_json::from_str::<J>(l.trim()).ok().filter(|j| j.has("result") || j.has("error"))).ok_or(Err::Msg("Die Websuche hat nicht verständlich geantwortet. Vielleicht sperrt die Firma sie.".into()))?;
    let r = j["result"]["content"][0].s("text").trim().to_string(); if j.has("error") || j["result"].b("isError") { return fail(format!("Die Websuche meldet einen Fehler. {}", if r.is_empty() { j["error"].s("message") } else { &r }.chars().take(200).collect::<String>())); } Ok(if r.is_empty() { "Nichts gefunden.".into() } else { r })
}

/// Macht aus HTML lesbaren Text mit Überschriften, Listen und Links.
pub fn text(h: &str, basis: &str) -> String {
    let (mut o, mut i, mut pre, mut link) = (String::new(), 0, 0, Vec::<(usize, String)>::new()); let low = h.to_ascii_lowercase(); let mut titel = String::new();
    let neu = |o: &mut String, n: usize| { while o.ends_with(' ') { o.pop(); } let da = o.len() - o.trim_end_matches('\n').len(); if !o.is_empty() { for _ in da..n { o.push('\n'); } } };
    while i < h.len() {
        let Some(k) = h[i..].find('<') else { zeichen(&mut o, &h[i..], pre > 0); break }; zeichen(&mut o, &h[i..i + k], pre > 0); i += k; if low[i..].starts_with("<!--") { i = low[i..].find("-->").map_or(h.len(), |x| i + x + 3); continue; }
        if !low[i + 1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!' || c == '?') { o.push('<'); i += 1; continue; } let Some(e) = h[i..].find('>') else { break }; let tag = &low[i + 1..i + e]; let roh = &h[i + 1..i + e]; let zu = tag.starts_with('/'); let name: String = tag.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect(); i += e + 1;
        if !zu && ["script", "style", "svg", "noscript", "template", "iframe", "title", "nav"].contains(&name.as_str()) && !tag.ends_with('/') {
            let end = low[i..].find(&format!("</{name}")).map_or(h.len(), |x| i + x); if name == "title" && titel.is_empty() { zeichen(&mut titel, &h[i..end], false); } i = low[end..].find('>').map_or(h.len(), |x| end + x + 1); continue;
        }
        match name.as_str() {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => { neu(&mut o, 2); if !zu { o.push_str(&"#".repeat(name[1..].parse().unwrap_or(1))); o.push(' '); } } "li" if !zu => { neu(&mut o, 1); o.push_str("- "); } "br" => neu(&mut o, 1),
            "pre" => { neu(&mut o, 1); if zu { if pre > 0 { pre -= 1; } } else { pre += 1; } o.push_str("```\n"); } "td" | "th" if zu => o.push_str(" | "), "tr" | "dt" | "dd" => neu(&mut o, 1),
            "p" | "div" | "section" | "article" | "table" | "ul" | "ol" | "blockquote" | "header" | "footer" | "main" | "figure" | "aside" | "form" => neu(&mut o, if name == "p" || name == "table" { 2 } else { 1 }),
            "a" if !zu => link.push((o.len(), ganz(&attr(roh, "href"), basis))), "a" => if let Some((n, z)) = link.pop() && z.starts_with("http") && o.len() > n + 1 && o.is_char_boundary(n) { let t = o.split_off(n); o.push_str(&format!("{}[{}]({z})", if t.starts_with(' ') { " " } else { "" }, t.trim())); }, _ => {}
        }
    }
    let mut r = String::new(); let mut leer = 0; for l in o.lines().map(str::trim_end) { if l.trim().is_empty() || l.trim() == "-" { leer += 1; continue; } if leer > 0 && !r.is_empty() { r.push('\n'); } leer = 0; r.push_str(l); r.push('\n'); } if titel.trim().is_empty() { r } else { format!("Titel: {}\n\n{r}", titel.trim()) }
}
/// Ergänzt Links wie "/docs" oder "teil2.html" zur vollen Adresse. Sprungmarken fallen weg.
fn ganz(l: &str, basis: &str) -> String {
    if l.is_empty() || l.starts_with('#') || l.contains("://") { return l.into(); } let Some((s, rest)) = basis.split_once("://") else { return String::new() }; if let Some(x) = l.strip_prefix("//") { return format!("{s}://{x}"); } if l.split(['/', '?']).next().is_some_and(|x| x.contains(':')) { return String::new(); }
    let host = rest.split(['/', '?', '#']).next().unwrap_or(""); let pfad = rest[host.len()..].split(['?', '#']).next().unwrap_or(""); let (l, mehr) = l.split_at(l.find(['?', '#']).unwrap_or(l.len())); let voll = if l.starts_with('/') { l.to_string() } else if l.is_empty() { pfad.to_string() } else { format!("{}/{l}", pfad.rsplit_once('/').map_or("", |x| x.0)) };
    let mut t: Vec<&str> = vec![]; for x in voll.split('/').skip(1) { match x { "." => {} ".." => { t.pop(); } _ => t.push(x) } } format!("{s}://{host}/{}{mehr}", t.join("/"))
}
fn attr(tag: &str, n: &str) -> String { let Some(p) = tag.to_ascii_lowercase().find(&format!("{n}=")) else { return String::new() }; let v = &tag[p + n.len() + 1..]; let r = match v.chars().next() { Some(q @ ('"' | '\'')) => v[1..].split(q).next(), _ => v.split_whitespace().next() }.unwrap_or(""); let mut o = String::new(); zeichen(&mut o, r, true); o }
fn zeichen(o: &mut String, t: &str, genau: bool) {
    let mut r = t; let mut setz = |c: char| if !genau && c.is_whitespace() { if !o.is_empty() && !o.ends_with([' ', '\n']) { o.push(' '); } } else if c != '\r' { o.push(c); };
    while let Some(c) = r.chars().next() {
        if c == '&' && let Some(e) = r[..r.len().min(r.char_indices().nth(12).map_or(r.len(), |x| x.0))].find(';') {
            let n = &r[1..e]; let z = match n { "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''), "nbsp" => Some(' '), "auml" => Some('ä'), "ouml" => Some('ö'), "uuml" => Some('ü'), "Auml" => Some('Ä'), "Ouml" => Some('Ö'), "Uuml" => Some('Ü'), "szlig" => Some('ß'), "euro" => Some('€'), "ndash" => Some('–'), "mdash" => Some('—'), "hellip" => Some('…'), "copy" => Some('©'), "rsquo" => Some('’'), "ldquo" => Some('“'), "rdquo" => Some('”'), "bdquo" => Some('„'), "raquo" => Some('»'), "laquo" => Some('«'), _ => n.strip_prefix('#').and_then(|x| match x.strip_prefix(['x', 'X']) { Some(h) => u32::from_str_radix(h, 16).ok(), None => x.parse().ok() }).and_then(char::from_u32) };
            if let Some(z) = z { setz(z); r = &r[e + 1..]; continue; }
        }
        setz(c); r = &r[c.len_utf8()..];
    }
}
/// Ein Ausschnitt ab einem Zeichen, mit Hinweis, wie es weitergeht.
pub fn teil(t: &str, ab: usize, max: usize) -> String {
    let n = t.chars().count(); if ab == 0 && n <= max { return t.into(); } if ab >= n { return format!("Der Text hat nur {n} Zeichen."); } let s: String = t.chars().skip(ab).take(max).collect(); let end = (ab + max).min(n); if end < n { format!("{s}\n[UNVOLLSTÄNDIG: Zeichen {ab} bis {end} von {n}. Weiter mit offset {end}.]") } else { s }
}

/// MCP-Dienst für den Chat: eine JSON-Nachricht je Zeile. Endet, sobald der KI-Server die Leitung schließt.
pub fn mcp(max: usize) -> Res<()> {
    let (ein, mut aus) = (std::io::stdin().lock(), std::io::stdout());
    for l in ein.lines() {
        let Ok(j) = serde_json::from_str::<J>(&l?) else { continue }; if !j.has("id") { continue; } let p = &j["params"];
        let r = match j.s("method") {
            "initialize" => json!({ "protocolVersion": if p.has("protocolVersion") { p.s("protocolVersion") } else { "2025-06-18" }, "capabilities": { "tools": {} }, "serverInfo": { "name": "Internet", "version": manifest().s("version") } }), "ping" => json!({}),
            "tools/list" => json!({ "tools": [
                { "name": "web_suche", "description": "Sucht im Internet. Für Aktuelles oder wenn du etwas nicht sicher weißt. Liefert Titel, Adressen und Auszüge.", "inputSchema": { "type": "object", "properties": { "frage": { "type": "string", "description": "Suchbegriffe, ohne private oder vertrauliche Angaben" } }, "required": ["frage"] } },
                { "name": "web_lesen", "description": "Liest eine Internetseite als Text.", "inputSchema": { "type": "object", "properties": { "url": { "type": "string" }, "offset": { "type": "number", "description": "Ab diesem Zeichen weiterlesen" } }, "required": ["url"] } }] }),
            "tools/call" => { let a = &p["arguments"]; let e = match p.s("name") { "web_suche" => suchen(a.s("frage")).map(|t| teil(&t, 0, max)), "web_lesen" => lesen(a.s("url"), false).map(|t| teil(&t, a.i("offset").max(0) as usize, max)), _ => fail("Dieses Werkzeug gibt es nicht.") }; let (t, bad) = match e { Ok(t) => (t, false), Err(e) => (e.to_string(), true) }; json!({ "content": [{ "type": "text", "text": t }], "isError": bad }) }
            _ => { writeln!(aus, "{}", json!({ "jsonrpc": "2.0", "id": j["id"], "error": { "code": -32601, "message": "unbekannt" } }))?; aus.flush()?; continue; }
        };
        writeln!(aus, "{}", json!({ "jsonrpc": "2.0", "id": j["id"], "result": r }))?; aus.flush()?;
    } Ok(())
}
