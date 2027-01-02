//! Vorschau für Dateien im Seitenbereich: welche Datei wie gezeigt wird, zuletzt geänderte Dateien und was die Adresszeile bedeutet.
use crate::{dienst::lokal::base64, kern::*};
use serde_json::json;
use std::{fs, io::Read, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

const SEITE: &str = include_str!("../ui/ansicht.html");
pub enum Ziel { Datei(PathBuf), Netz(String) }

fn endung(p: &Path) -> String { let n = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default(); n.rsplit_once('.').map(|(_, e)| e.to_string()).unwrap_or(n) }
/// Diese Dateien zeigt der Browser selbst.
pub fn direkt(p: &Path) -> bool { matches!(endung(p).as_str(), "html" | "htm" | "xhtml" | "pdf") }
pub fn adresse(p: &Path) -> String { format!("file:///{}", p.to_string_lossy().replace('\\', "/").bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~/:".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>()) }
/// Der Pfad zu file:///C:/… oder nichts, wenn die Adresse auf einen anderen PC zeigt.
pub fn pfad(u: &str) -> Option<PathBuf> {
    let t = u.strip_prefix("file:///")?.split(['#', '?']).next()?; let (b, mut o, mut i) = (t.as_bytes(), vec![], 0); while i < b.len() { if b[i] == b'%' && let Some(h) = t.get(i + 1..i + 3) && let Ok(n) = u8::from_str_radix(h, 16) { o.push(n); i += 3; } else { o.push(b[i]); i += 1; } }
    let s = String::from_utf8(o).ok()?.replace('/', "\\"); (s.as_bytes().get(1) == Some(&b':') && s.as_bytes()[0].is_ascii_alphabetic()).then(|| PathBuf::from(s))
}
/// Was jemand in die Adresszeile schreibt: eine Datei, eine Adresse oder eine Suche.
pub fn deute(t: &str) -> Option<Ziel> {
    let t = t.trim().trim_matches('"'); if t.is_empty() { return None; } if let Some(p) = pfad(t) { return Some(Ziel::Datei(p)); } if t.as_bytes().get(1) == Some(&b':') || t.starts_with(r"\\") { return Some(Ziel::Datei(t.into())); }
    let l = t.to_lowercase(); if l.starts_with("http://") || l.starts_with("https://") { return Some(Ziel::Netz(t.into())); } let wirt = l.split(['/', '?', '#']).next().unwrap_or(""); let name = wirt.split(':').next().unwrap_or("");
    let lokal = name == "localhost" || name.ends_with(".localhost") || name.starts_with("127.") || name.starts_with("192.168.") || name.starts_with("10."); let port = wirt.split_once(':').is_some_and(|(n, p)| !n.is_empty() && !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    if !t.contains(' ') && (lokal || port) { return Some(Ziel::Netz(format!("http://{t}"))); } if !t.contains(' ') && name.contains('.') && !name.starts_with('.') && !name.ends_with('.') { return Some(Ziel::Netz(format!("https://{t}"))); }
    Some(Ziel::Netz(format!("https://duckduckgo.com/?q={}", t.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>())))
}
fn script(s: &str) -> String { s.replace("</", "<\\/").replace("<!--", "<\\!--") }
/// Baut die Vorschauseite. Die Seite darf nichts aus dem Internet laden.
pub fn seite(p: &Path, office: &str) -> String {
    let (e, name) = (endung(p), p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()); let gr = fs::metadata(p).map(|m| m.len()).unwrap_or(0); let nichts = |t: &str| json!({ "art": "nichts", "text": t }); let mut mit = "";
    let mut d = match e.as_str() {
        _ if !p.is_file() => nichts("Diese Datei gibt es nicht mehr."),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "svg" | "avif" => json!({ "art": "bild", "adr": format!("{}?{}", adresse(p), zeit(p)) }),
        "mp4" | "webm" | "mov" | "m4v" => json!({ "art": "film", "adr": adresse(p) }), "mp3" | "wav" | "ogg" | "flac" | "m4a" => json!({ "art": "film", "ton": true, "adr": adresse(p) }),
        "docx" | "docm" | "dotx" | "xlsx" | "xlsm" | "xltx" | "pptx" | "pptm" | "potx" | "odt" | "ods" | "odp" | "doc" | "xls" | "ppt" | "xlsb" | "rtf" => if gr > 60 << 20 { nichts("Die Datei ist zu groß für die Vorschau.") } else { match fs::read(p) { Ok(b) => { mit = office; json!({ "art": "office", "b64": base64(&b) }) } Err(_) => nichts("Die Datei lässt sich gerade nicht lesen. Vielleicht ist sie in einem anderen Programm geöffnet.") } },
        _ => { let mut b = vec![]; let max = 2u64 << 20; match fs::File::open(p).and_then(|f| f.take(max).read_to_end(&mut b)) { Err(_) => nichts("Die Datei lässt sich gerade nicht lesen."), Ok(_) => {
            let text = if b.starts_with(&[0xFF, 0xFE]) { String::from_utf16_lossy(&b[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()) } else if b.contains(&0) { String::new() } else { match std::str::from_utf8(&b) { Ok(t) => t.trim_start_matches('\u{feff}').to_string(), Err(x) if x.valid_up_to() + 4 > b.len() => String::from_utf8_lossy(&b[..x.valid_up_to()]).into_owned(), _ => b.iter().map(|c| *c as char).collect() } };
            if text.is_empty() && !b.is_empty() { nichts("Für diese Art von Datei gibt es keine Vorschau.") } else { json!({ "art": match e.as_str() { "md" | "markdown" => "md", "csv" | "tsv" => "csv", _ => "text" }, "text": text, "rest": gr > max }) } } } }
    }; d["name"] = name.as_str().into(); d["ext"] = e.into();
    let html = name.replace('&', "&amp;").replace('<', "&lt;"); let mut out = String::new(); let mut rest = SEITE; for (k, v) in [("%BASIS%", adresse(p.parent().unwrap_or(p)) + "/"), ("%TITEL%", html), ("%OFFICE%", if mit.is_empty() { String::new() } else { mit.into() }), ("%DATEN%", script(&d.to_string()))] { let (a, b) = rest.split_once(k).unwrap(); out += a; out += &v; rest = b; } out + rest
}
/// Letzte Änderung. Bei einer Webseite zählen auch die Dateien daneben, also Stil und Skripte.
pub fn zeit(p: &Path) -> u64 {
    let z = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH); let mut t = z(p); if matches!(endung(p).as_str(), "html" | "htm") && let Some(d) = p.parent() { for d in [d.to_path_buf(), d.join("css"), d.join("js"), d.join("assets")] { if let Ok(l) = fs::read_dir(d) { for e in l.flatten().take(300) { if matches!(endung(&e.path()).as_str(), "css" | "js" | "mjs" | "json" | "svg" | "png" | "jpg") { t = t.max(e.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH)); } } } } } t.duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}
/// Die zuletzt geänderten Dateien eines Projekts, ohne Abhängigkeiten und Bauordner.
pub fn neueste(dir: &Path, max: usize) -> Vec<J> {
    let (mut l, mut todo, mut n) = (Vec::<(SystemTime, PathBuf)>::new(), vec![(dir.to_path_buf(), 0)], 0); while let Some((d, tief)) = todo.pop() { let Ok(r) = fs::read_dir(&d) else { continue }; for e in r.flatten() {
        n += 1; if n > 6000 { todo.clear(); break; } let (name, Ok(m)) = (e.file_name().to_string_lossy().to_lowercase(), e.metadata()) else { continue }; if name.starts_with('.') || m.is_symlink() { continue; }
        if m.is_dir() { if tief < 5 && !["node_modules", "target", "dist", "build", "venv", "__pycache__", "vendor", "obj", "bin"].contains(&name.as_str()) { todo.push((e.path(), tief + 1)); } } else if !matches!(endung(&e.path()).as_str(), "exe" | "dll" | "pyc" | "zip" | "7z" | "gguf" | "bin" | "lock" | "tmp" | "db" | "iso" | "msi" | "lnk" | "ini") && !name.starts_with("~$") { l.push((m.modified().unwrap_or(UNIX_EPOCH), e.path())); } } }
    l.sort_by(|a, b| b.0.cmp(&a.0)); l.into_iter().take(max).map(|(_, p)| json!({ "pfad": p.to_string_lossy(), "name": p.file_name().unwrap().to_string_lossy(), "ort": p.parent().and_then(|o| o.strip_prefix(dir).ok()).map(|o| o.to_string_lossy().replace('\\', " › ")).unwrap_or_default(), "art": match endung(&p).as_str() { "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" => "bild", "html" | "htm" => "welt", _ => "datei" } })).collect()
}
