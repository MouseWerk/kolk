//! Das Kolk-Fenster. Aussehen und Bedienung stecken in ui/kolk.html, hier laufen Zustand und Abläufe.
//! Die Oberfläche bekommt immer den ganzen Zustand als JSON und schickt Befehle zurück.
use crate::{dienst::*, einrichten, kern::*, laden::*};
use serde_json::json;
use std::{collections::HashMap, fs, io::{BufRead, BufReader, Read, Write}, net::TcpListener, path::{Path, PathBuf}, sync::{Arc, Condvar, Mutex, OnceLock, atomic::Ordering::SeqCst, mpsc}, time::{Duration, Instant}};
use tao::{dpi::{LogicalPosition, LogicalSize}, event::{Event, StartCause, WindowEvent}, event_loop::{ControlFlow, EventLoopBuilder}, platform::{run_return::EventLoopExtRunReturn, windows::{IconExtWindows, WindowExtWindows}}, window::{Icon, ProgressBarState, ProgressState, ResizeDirection, Window, WindowBuilder}};
use windows::{Win32::{Foundation::*, Graphics::Dwm::*, System::Com::*, UI::{HiDpi::GetSystemMetricsForDpi, Shell::*, WindowsAndMessaging::*}}, core::*};
use wry::{DragDropEvent, NewWindowResponse, Rect, Theme, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};

const UI: &str = include_str!("../ui/kolk.html"); const CHATJS: &str = include_str!("../chat.js"); const CODEJS: &str = include_str!("../code.js"); const SCHEIN: &str = include_str!("../schein.js");
/// Breite der Seitenleiste (offen, schmal) und Höhe der Kopfzeile. Dieselben Werte stehen in ui/kolk.html.
const BREIT: f64 = 276.0; const SCHMAL: f64 = 60.0; const KOPF: f64 = 44.0;
const ARGS: &str = "--no-proxy-server --disable-background-networking --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";
const ERSTES: &str = "Beim ersten Mal lädt das Modell in den Speicher. Das dauert meist unter einer Minute.";
const SEITEN: [&str; 3] = ["", "chat", "code"];

#[derive(PartialEq, Clone, Copy)] pub enum Modus { Setup, Verwalten, Update }
type Tun = Box<dyn FnOnce(&mut App) + Send>;
type Post = Arc<dyn Fn(Tun) + Send + Sync>;

pub fn link(url: &str) { if url.starts_with("http://") || url.starts_with("https://") || Path::new(url).is_dir() { unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL); } } }
fn switch() -> u32 { static M: OnceLock<u32> = OnceLock::new(); *M.get_or_init(|| unsafe { RegisterWindowMessageW(w!("Kolk.Seite")) }) }
/// Kolk läuft nur einmal je Installation. Ein zweiter Start holt das offene Fenster nach vorn und schaltet dort auf die gewünschte Seite.
pub fn activate(r: &Root, view: &str) -> bool {
    let mut h = HWND::default(); unsafe { while let Ok(n) = FindWindowExW(None, Some(h), None, w!("Kolk")) { h = n; let mut id = 0; GetWindowThreadProcessId(h, Some(&mut id)); if id == std::process::id() || lokal::ours(r, id as i64, "Kolk").is_none() { continue; } if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); } let _ = SetForegroundWindow(h); let _ = PostMessageW(Some(h), switch(), WPARAM(SEITEN.iter().position(|s| *s == view).unwrap_or(0)), LPARAM(0)); return true; } } false
}
/// Der normale Windows-Dialog mit Adresszeile, Schnellzugriff und "Neuer Ordner".
fn pick(owner: Option<HWND>, title: &str, button: &str, start: Option<PathBuf>) -> Option<String> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?; d.SetOptions(FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST).ok()?; d.SetTitle(&HSTRING::from(title)).ok()?; d.SetOkButtonLabel(&HSTRING::from(button)).ok()?;
        if let Some(s) = start.filter(|s| s.is_dir()) && let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(s.as_os_str()), None) { let _ = d.SetFolder(&i); } d.Show(owner).ok()?; let p = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?; let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as _)); s
    }
}
fn encode(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn branch(dir: &str) -> String { read_trim(&Path::new(dir).join(r".git\HEAD")).strip_prefix("ref: refs/heads/").unwrap_or("").to_string() }
fn name(dir: &str) -> String { Path::new(dir).file_name().map(|n| n.to_string_lossy().into()).unwrap_or(dir.into()) }
fn short(dir: &str) -> String { let h = env("USERPROFILE") + "\\"; if dir.to_lowercase().starts_with(&h.to_lowercase()) { dir[h.len()..].replace('\\', " › ") } else { dir.into() } }

/// Nimmt die Titelleiste weg, behält aber Rahmen, Schatten, Andocken und Animationen von Windows.
unsafe extern "system" fn frame(h: HWND, m: u32, w: WPARAM, l: LPARAM, _: usize, data: usize) -> LRESULT { unsafe {
    if m == WM_NCCALCSIZE && w.0 != 0 { let p = &mut *(l.0 as *mut NCCALCSIZE_PARAMS); let top = p.rgrc[0].top; let r = DefSubclassProc(h, m, w, l); let dpi = windows::Win32::UI::HiDpi::GetDpiForWindow(h); p.rgrc[0].top = top + if IsZoomed(h).as_bool() { GetSystemMetricsForDpi(SM_CYFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi) } else { 0 }; return r; }
    if m == switch() { let post = &*(data as *const Post); let v = SEITEN[w.0.min(2)]; post(Box::new(move |a| if a.modus == Modus::Verwalten && a.job.is_none() && !v.is_empty() { a.art(v) })); }
    DefSubclassProc(h, m, w, l)
} }

/// Chat oder Code als Seite im Fenster. Es zeigt nur Seiten von diesem PC, alles andere geht in den normalen Browser.
struct Web { view: Option<WebView>, service: i64, port: i64, token: String }
impl Web {
    fn url(&self, path: &str) -> String { let u = format!("http://127.0.0.1:{}/{path}", self.port); if self.service == 0 { u } else { format!("{u}#token={}", self.token) } }
    fn go(&self, path: &str) { match &self.view { Some(v) => { let _ = v.load_url(&self.url(path)); let _ = v.focus(); } None => link(&self.url(path)) } }
    /// Der offene Chat oder die offene Sitzung, oder leer.
    fn id(&self) -> String { let u = self.view.as_ref().and_then(|v| v.url().ok()).unwrap_or_default(); let key = if self.service == 0 { "#/chat/" } else { "session=" }; u.split(key).nth(1).map(|r| r.chars().take_while(|c| c.is_ascii_alphanumeric() || "-_".contains(*c)).collect()).unwrap_or_default() }
    fn script(&self, js: &str) { if let Some(v) = &self.view { let _ = v.evaluate_script(js); } }
}
struct Fenster { win: Window, ui: WebView, ctx: WebContext }
struct Browser { stand: Arc<(Mutex<(u64, String)>, Condvar)> }
enum Huelle { Fenster(Box<Fenster>), Browser(Browser) }
type Dann = Box<dyn FnOnce(&mut App, J) + Send>;

pub struct App { modus: Modus, root: Root, post: Post, huelle: Option<Huelle>, offline: bool, links: bool, start: String, hw: Hardware, seite: String, job: Option<Dann>, arbeit: J, chat: Option<Web>, code: Option<Web>, chats: Vec<J>, sitzungen: Vec<J>, leiste: J, orte: HashMap<String, J>, notiz: String, frage: J, modelle: J, pfad: String, proxy: String, fragt: bool, decke: bool, zieht: bool, chatset: bool, ende: bool, letzter: String, stand: J, ticks: u64, sichtbar: bool, auftritt: String }

impl App {
    fn new(modus: Modus, root: Root, start: &str, offline: bool, links: bool, post: Post) -> App {
        proxy::restore(&root.dir); let (leiste, chats) = (load(&root.p(r"state\leiste.json")).unwrap_or(json!({ "zu": [], "schmal": false })), load(&root.p(r"state\chats.json")).map(|j| j.list("chats").to_vec()).unwrap_or_default());
        App { modus, pfad: root.dir.to_string_lossy().into(), root, post, huelle: None, offline, links, start: start.into(), hw: Hardware::default(), seite: "arbeit".into(), job: None, arbeit: J::Null, chat: None, code: None, chats, sitzungen: vec![], leiste, orte: HashMap::new(), notiz: String::new(), frage: J::Null, modelle: json!([]), proxy: proxy::hide(&proxy::own()), fragt: false, decke: false, zieht: false, chatset: false, ende: false, letzter: String::new(), stand: J::Null, ticks: 0, sichtbar: false, auftritt: String::new() }
    }
    /// Erledigt etwas im Hintergrund und macht danach im Fenster weiter, damit es nie wartet.
    fn spaeter<T: Send + 'static>(&self, work: impl FnOnce() -> T + Send + 'static, then: impl FnOnce(&mut App, T) + Send + 'static) { let post = self.post.clone(); std::thread::spawn(move || { let r = work(); post(Box::new(move |a| then(a, r))); }); }
    fn los(&mut self) {
        match self.modus {
            Modus::Setup => self.waehlen(), Modus::Update => { let id = self.root.install().map(|i| i["profile"].s("id").to_string()).unwrap_or_default(); self.installieren(&J::Null, &id, &format!("Update auf {}", manifest().s("version"))); }
            Modus::Verwalten => {
                // Beim allerersten Start kommt das Intro, nach einem Update die Übersicht der Änderungen.
                let (seit, v) = (read_trim(&self.root.p(r"state\gesehen.txt")), manifest().s("version")); let alt = !seit.is_empty() || !self.root.before().is_empty() || !self.chats.is_empty(); if !alt { self.auftritt = "intro".into(); } else if einrichten::newer(v, if seit.is_empty() { "0" } else { &seit }) { self.auftritt = "update".into(); }
                if wunsch::app(&self.root).b("vorladen") { let r = self.root.clone(); self.spaeter(move || server::ensure(&r), |a, _| a.lade()); }
                self.lade(); self.pruefe(); match self.start.clone().as_str() {
                "chat" | "code" => { let s = self.start.clone(); self.art(&s); self.seite = "start".into(); }
                "terminal" => { let r = self.root.clone(); self.run("start", "Kolk Code wird gestartet", ERSTES, move || { let d = r.work_folder()?; r.used(&d)?; agent::terminal(&r, &d)?; Ok(J::Null) }, |a, _| a.ende = true); }
                s => { if let a @ ("chat" | "code") = wunsch::app(&self.root).s("start") { self.leiste["art"] = a.into(); } if s == "willkommen" { self.notiz = "Kolk ist bereit. Schreib einfach los, oder öffne links unter Code einen Projektordner.".into(); } self.seite = "start".into(); } } }
        }
    }
    fn beschaeftigt(&self) -> bool { self.job.is_some() }
    /// Lange Arbeit läuft im Hintergrund. art "start" zeigt nur eine kleine Anzeige, "gross" den vollen Fortschritt.
    fn run(&mut self, art: &str, titel: &str, info: &str, work: impl FnOnce() -> Res<J> + Send + 'static, then: impl FnOnce(&mut App, J) + Send + 'static) {
        if self.beschaeftigt() { return; } reset(); self.arbeit = json!({ "art": art, "titel": titel, "info": info, "laeuft": true }); self.seite = "arbeit".into(); self.job = Some(Box::new(then));
        self.spaeter(work, |a, r| { let then = a.job.take(); match r { Ok(j) => if let Some(t) = then { t(a, j) }, Err(e) => { let ab = matches!(e, Err::Canceled); a.arbeit = json!({ "art": "gross", "titel": if ab { "Abgebrochen" } else { "Das hat nicht geklappt" }, "info": if ab { "Schon geladene Teile bleiben erhalten. Beim nächsten Mal geht es dort weiter." } else { "" }, "fehler": if ab { String::new() } else { e.to_string() }, "laeuft": false }); a.seite = "arbeit".into(); } } });
    }
    /// Arbeitet der Agent gerade, fragt Kolk nach, bevor etwas ihn beendet. Die Antwort kommt als derselbe Befehl mit "ja".
    fn frei(&mut self, cmd: &J, frage: &str) -> bool {
        if self.code.is_none() || cmd.b("ja") || !agent::busy(&self.root) { return true; } let mut c = cmd.clone(); c["ja"] = true.into(); self.frage = json!({ "titel": "Kolk Code arbeitet noch", "text": format!("Die laufende Aufgabe wird dabei abgebrochen, der Verlauf bleibt erhalten. {frage}"), "knopf": "Trotzdem fortfahren", "befehl": c }); false
    }
    /// Arbeit, für die Chat und Code vorher schließen müssen.
    fn halt(&mut self, cmd: &J, titel: &str, info: &str, work: impl FnOnce() -> Res<J> + Send + 'static, then: impl FnOnce(&mut App, J) + Send + 'static) { if self.beschaeftigt() || !self.frei(cmd, "Trotzdem fortfahren?") { return; } self.chat = None; self.code = None; let r = self.root.clone(); self.run("gross", titel, info, move || { agent::stop(&r)?; work() }, then); }
    fn zur(&mut self, seite: &str, notiz: &str) { self.seite = seite.into(); self.notiz = notiz.into(); self.pruefe(); self.auffrischen(); }

    // ---- Setup und Modellwahl
    fn waehlen(&mut self) { self.seite = "modell".into(); if !self.hw.cpu.is_empty() { self.katalog(); return; } self.spaeter(Hardware::detect, |a, h| { a.hw = h; a.katalog(); }); }
    fn katalog(&mut self) {
        let (man, hw) = (manifest(), &self.hw); let best = katalog::select(man, hw); let mut nimm = best.map(|b| b.s("id").to_string()).unwrap_or_default(); let dirs = [Path::new(&self.pfad).join("models")]; let da = |p: &J, d: &[PathBuf]| ready(p, d, man) || katalog::ollama(p).is_some_and(|a| ready(&a, d, man));
        // Was schon installiert ist, bleibt gewählt. Liegt ein passendes Modell neben der Setup-Datei, ist es gemeint. Sonst die Empfehlung.
        let alt = self.root.install().ok().map(|i| i["profile"].s("id").to_string()).filter(|i| katalog::by_id(man, i).is_some()); if let Some(i) = alt { nimm = i; } else if best.is_some_and(|b| !da(b, &[])) && let Some(p) = man.list("profiles").iter().find(|p| katalog::fits(p, hw) && da(p, &[])) { nimm = p.s("id").into(); }
        self.modelle = man.list("profiles").iter().filter(|p| p.n("minRamGiB") <= hw.ram).map(|p| json!({ "id": p.s("id"), "titel": p.s("title"), "hinweis": p.s("hint"), "gb": katalog::size_gb(p), "top": best.is_some_and(|b| b.s("id") == p.s("id")), "da": da(p, &dirs), "gewaehlt": p.s("id") == nimm })).collect();
    }
    fn setup(&mut self, j: &J) -> Res<()> {
        let t = j.s("pfad").trim().to_string(); let p = Path::new(&t); if self.modus == Modus::Setup { if !p.is_absolute() || t.len() < 4 { return fail("Bitte einen vollständigen Ordnerpfad angeben."); } if p.is_dir() && fs::read_dir(p)?.next().is_some() && !p.join("app").is_dir() { return fail("Dieser Ordner enthält schon andere Dateien. Bitte einen leeren Ordner wählen."); } }
        let px = j.s("proxy").trim(); if px != self.proxy { proxy::clear(); del(&p.join(r"state\proxy.txt")); proxy::set(px)?; self.proxy = px.into(); } self.root = Root::new(p); self.pfad = t; Ok(())
    }
    fn installieren(&mut self, cmd: &J, id: &str, titel: &str) {
        let (r, id, online, links) = (self.root.clone(), id.to_string(), !self.offline, self.links); self.halt(cmd, titel, "Du kannst nebenbei weiterarbeiten. Ein abgebrochener Download geht später an derselben Stelle weiter.", move || einrichten::install(&r, &id, online, links).map(|_| J::Null), |a, _| match a.modus { Modus::Setup => a.neustart("willkommen"), Modus::Update => a.neustart(""), _ => { a.modelle = json!([]); a.zur("start", "Das Modell ist gewechselt."); } });
    }
    fn neustart(&mut self, was: &str) { if let Some(Huelle::Fenster(f)) = &self.huelle { f.win.set_title("Kolk wird beendet"); } let a: Vec<String> = if was.is_empty() { vec![] } else { vec![was.into()] }; if let Err(e) = start(&self.root.exe(), &a, Some(&self.root.dir), true, None) { self.fehler(&e.to_string()); return; } self.ende = true; }
    fn fehler(&mut self, text: &str) { self.frage = json!({ "titel": "Das hat nicht geklappt", "text": text }); }
    fn hwnd(&self) -> Option<HWND> { match &self.huelle { Some(Huelle::Fenster(f)) => Some(HWND(f.win.hwnd() as _)), _ => None } }

    // ---- Chat und Code
    fn zeigt(&self) -> Option<&Web> { match self.seite.as_str() { "chat" => self.chat.as_ref(), "code" => self.code.as_ref(), _ => None } }
    /// Wechsel zwischen Chat und Code: was offen war, erscheint wieder, sonst die Startseite.
    fn art(&mut self, art: &str) { self.leiste["art"] = art.into(); self.merke(); let da = if art == "chat" { self.chat.as_ref() } else { self.code.as_ref() }.is_some_and(|w| w.view.is_some()); self.zur(if da { art } else { "start" }, ""); }
    fn merke(&self) { if self.modus == Modus::Verwalten { let _ = save(&self.root.p(r"state\leiste.json"), &self.leiste); } }
    fn oeffne(&mut self, art: &str, mut w: Web, path: &str) {
        let Some(Huelle::Fenster(f)) = &mut self.huelle else { let text = if art == "chat" { "Der Chat ist in einem neuen Tab offen." } else { "Kolk Code ist in einem neuen Tab offen." }; w.go(path); if art == "chat" { self.chat = Some(w) } else { self.code = Some(w) } self.zur("start", text); return };
        let (host, post, post2, chat) = (format!("http://127.0.0.1:{}/", w.port), self.post.clone(), self.post.clone(), art == "chat"); let (h2, h3, url) = (host.clone(), host.clone(), w.url(path));
        // code.js und chat.js bringen Kolk-Farben, deutsche Texte und den Kolk-Schriftzug mit.
        let mut b = basis(&mut f.ctx).with_url(&url).with_bounds(flaeche(&f.win, self.leiste.b("schmal"), zoom(&self.root))).with_hotkeys_zoom(true).with_navigation_handler(move |u| { if u.starts_with(&host) || u.starts_with("blob:") || u == "about:blank" { return true; } link(&u); false })
            .with_new_window_req_handler(move |u, _| { if u.starts_with(&h2) { post2(Box::new(move |a| if let Some(Web { view: Some(v), .. }) = if chat { &a.chat } else { &a.code } { let _ = v.load_url(&u); })); } else { link(&u); } NewWindowResponse::Deny })
            .with_ipc_handler(move |m| { if !chat || !m.uri().to_string().starts_with(&h3) { return; } let Ok(j) = serde_json::from_str::<J>(m.body()) else { return }; if j.has("chats") { post(Box::new(move |a| { a.chats = j.list("chats").to_vec(); let _ = save(&a.root.p(r"state\chats.json"), &json!({ "chats": a.chats })); if std::mem::take(&mut a.chatset) && let Some(w) = &a.chat { w.script("kolk.settings()"); } })); } });
        b = b.with_initialization_script(format!("window.kolkX={};window.kolkS={};window.kolkAnweisung={};{SCHEIN}", if self.leiste.b("schmal") { SCHMAL } else { BREIT }, schein(&self.root), json!(wunsch::text(&self.root, self.stand.s("modellid")))));
        if chat { b = b.with_initialization_script(std::str::from_utf8(crate::FILES.iter().find(|f| f.0 == "opencode/office/office.js").unwrap().1).unwrap()).with_initialization_script(CHATJS); } else { b = b.with_initialization_script(CODEJS); }
        match b.build_as_child(&f.win) { Ok(v) => { let _ = v.zoom(zoom(&self.root)); let _ = v.focus(); w.view = Some(v); if chat { self.chat = Some(w) } else { self.code = Some(w) } self.notiz.clear(); self.seite = art.into(); } Err(e) => self.zur("start", &format!("Die Seite lässt sich nicht öffnen. {e}")) }
    }
    /// Ohne Pfad bleibt die Seite, wie sie ist.
    fn chat(&mut self, path: Option<String>) {
        if self.beschaeftigt() { return; } self.leiste["art"] = "chat".into(); self.merke(); let fertig = |a: &mut App, s: &J, path: Option<String>| { if a.chat.as_ref().is_some_and(|c| c.port == s.i("port") && c.view.is_some()) { if let (Some(p), Some(c)) = (path, &a.chat) { c.go(&p); } a.notiz.clear(); a.seite = "chat".into(); return; } a.chat = None; a.oeffne("chat", Web { view: None, service: 0, port: s.i("port"), token: String::new() }, &path.unwrap_or_default()); };
        if let Some(s) = self.root.state() && s.s("status") == "bereit" && self.chat.as_ref().is_some_and(|c| c.port == s.i("port")) { fertig(self, &s, path); return; } let r = self.root.clone(); self.run("start", "Chat wird gestartet", ERSTES, move || server::ensure(&r), move |a, s| fertig(a, &s, path));
    }
    /// Ein Dienst bedient alle Projekte, deshalb läuft eine begonnene Aufgabe beim Wechseln weiter. Mit Text startet gleich die erste Aufgabe.
    fn code(&mut self, dir: &str, id: &str, neu: bool, text: &str) {
        if self.beschaeftigt() { return; } let dir = match dir { "" => match self.root.work_folder() { Ok(d) => d, Err(e) => { self.fehler(&e.to_string()); return; } }, d => d.into() }; let bad = Root::unfit(&dir); if !bad.is_empty() { self.zur("projekte", &bad); return; } let _ = self.root.used(&dir); self.leiste["art"] = "code".into(); self.merke();
        let (w, s) = (agent::running(&self.root), self.root.state()); let up = match (&self.code, &w, &s) { (Some(c), Some(w), Some(s)) => w.i("pid") == c.service && s.s("status") == "bereit" && s.i("port") == w.i("llm") && s.i("ctx") == w.i("ctx"), _ => false }; let (r, id, text) = (self.root.clone(), id.to_string(), text.to_string());
        let hole = move || -> Res<J> { let mut a = agent::serve(&r, &dir)?; let id = if id.is_empty() { agent::pick(&r, &dir, neu)? } else { id }; if !text.is_empty() { agent::prompt(&r, &id, &text)?; } a["id"] = id.into(); Ok(a) };
        let fertig = |a: &mut App, w: J| { let path = format!("?session={}", w.s("id")); if a.code.as_ref().is_some_and(|c| c.service == w.i("pid") && c.view.is_some()) { a.code.as_ref().unwrap().go(&path); a.notiz.clear(); a.seite = "code".into(); } else { a.code = None; a.oeffne("code", Web { view: None, service: w.i("pid"), port: w.i("port"), token: w.s("password").into() }, &path); } a.pruefe(); a.auffrischen(); };
        if up { self.spaeter(hole, move |a, r| match r { Ok(w) => fertig(a, w), Err(e) => a.fehler(&e.to_string()) }); } else { self.run("start", "Kolk Code wird gestartet", ERSTES, hole, fertig); }
    }
    /// Sitzungen im Hintergrund holen.
    fn auffrischen(&mut self) { if self.fragt || self.modus != Modus::Verwalten { return; } self.fragt = true; let r = self.root.clone(); self.spaeter(move || agent::sessions(&r), |a, l| { a.fragt = false; if let Ok(l) = l { a.sitzungen = l; } }); }
    /// Netzlaufwerke können hängen. Deshalb im Hintergrund nachsehen, ob es die Ordner noch gibt.
    fn pruefe(&mut self) { if self.modus != Modus::Verwalten { return; } for p in self.root.projects() { let d = p.s("path").to_string(); self.spaeter(move || { let da = Path::new(&d).is_dir(); (json!({ "da": da, "branch": if da { branch(&d) } else { String::new() } }), d) }, |a, (j, d)| { a.orte.insert(d, j); }); } }

    fn befehl(&mut self, j: J) {
        self.frage = J::Null; let t = j.s("t"); if t == "abbrechen" { CANCEL.store(true, SeqCst); return; }
        if let Some(Huelle::Fenster(f)) = &self.huelle { match t { "min" => { f.win.set_minimized(true); return; } "max" => { f.win.set_maximized(!f.win.is_maximized()); return; } "ziehen" => { let _ = f.win.drag_window(); return; } "kante" => { let _ = f.win.drag_resize_window(ResizeDirection::North); return; } _ => {} } }
        match t { "bereit" => { self.letzter.clear(); self.sichtbar = true; return; } "nein" => return, "decke" => { self.decke = j.b("an"); return; } "gesehen" => { self.auftritt.clear(); if self.modus == Modus::Verwalten { let _ = write(&self.root.p(r"state\gesehen.txt"), manifest().s("version")); } return; } "auftritt" => { self.auftritt = if j.s("s") == "intro" { "intro" } else { "update" }.into(); return; } "schliessen" => { self.schliessen(&j); return; } "logs" => { link(&self.root.p("logs").to_string_lossy()); return; } _ => {} }
        if self.beschaeftigt() { return; } let r = self.root.clone();
        match t {
            "durchsuchen" => { if let Some(d) = pick(self.hwnd(), "Wohin soll Kolk installiert werden?", "Hier installieren", None) { self.pfad = Path::new(&d).join("Kolk").to_string_lossy().into(); self.katalog(); } }
            "installieren" => match self.setup(&j) { Ok(()) => self.installieren(&j, j.s("id"), if self.modus == Modus::Setup { "Kolk wird installiert" } else { "Modell wird gewechselt" }), Err(e) => self.fehler(&e.to_string()) },
            "paket" => { let Some(p) = katalog::by_id(manifest(), j.s("id")) else { return }; let Some(d) = pick(self.hwnd(), "USB-Stick oder Ordner für das Offline-Paket wählen", "Hier speichern", None) else { return }; let to = Path::new(&d).join("Kolk Offline"); self.run("gross", "Offline-Paket wird erstellt", "Das Paket enthält Kolk, alle Programme und das gewählte Modell.", move || einrichten::package(&to, p, &r).map(|_| J::Null), |a, _| { a.arbeit = json!({ "art": "gross", "titel": "Das Offline-Paket ist fertig", "info": "Nimm den Ordner „Kolk Offline“ mit zum anderen PC und starte dort Kolk-Setup.exe. Internet und Admin-Rechte sind nicht nötig.", "laeuft": false, "gut": true }); a.seite = "arbeit".into(); }); }
            "zurueck" => match self.modus { Modus::Setup => self.waehlen(), Modus::Update => self.neustart(""), _ => self.zur("start", "") },
            _ if self.modus != Modus::Verwalten => {}
            "seite" => match j.s("s") { "modell" => self.waehlen(), s @ ("projekte" | "einstellungen") => self.zur(s, ""), _ => self.zur("start", "") }, "art" => self.art(if j.s("art") == "code" { "code" } else { "chat" }),
            "neu" => { self.leiste["art"] = (if j.s("art") == "code" { "code" } else { "chat" }).into(); if j.has("dir") { let _ = r.used(j.s("dir")); } self.merke(); self.zur("start", ""); }
            "senden" => if j.s("art") == "code" { self.code(j.s("dir"), "", true, j.s("text")) } else { self.chat(Some(format!("?q={}#/", encode(j.s("text"))))) },
            "chat" => self.chat(Some(if j.has("id") { format!("#/chat/{}", j.s("id")) } else { "#/".into() })), "code" => self.code(j.s("dir"), j.s("id"), j.b("neu"), ""),
            "ordner" => { let last = r.last_folder().and_then(|d| Path::new(&d).parent().map(|p| p.to_path_buf())); if let Some(d) = pick(self.hwnd(), "Projektordner öffnen", "Ordner öffnen", last) { if j.b("nur") { let bad = Root::unfit(&d); if bad.is_empty() { let _ = r.used(&d); self.pruefe(); } else { self.fehler(&bad); } } else { self.code(&d, "", false, ""); } } }
            "vergessen" => { let _ = r.forget(j.s("dir")); }
            "umbenennen" | "loeschen" => {
                let (id, n, weg) = (j.s("id").to_string(), j.s("name").trim().to_string(), t == "loeschen"); if !weg && n.is_empty() { return; }
                if j.s("art") == "chat" { if let Some(c) = &self.chat { c.script(&if weg { format!("kolk.remove({})", json!(id)) } else { format!("kolk.rename({},{})", json!(id), json!(n)) }); if weg { self.chats.retain(|c| c.s("id") != id); } } return; }
                let hier = weg && self.code.as_ref().is_some_and(|c| c.id() == id); self.spaeter(move || if weg { agent::delete(&r, &id) } else { agent::rename(&r, &id, &n) }, move |a, e| { if let Err(e) = e { a.fehler(&e.to_string()); } else if hier { a.zur("start", ""); } a.fragt = false; a.auffrischen(); });
            }
            "freigeben" => self.halt(&j, "Speicher wird freigegeben", "", move || server::stop(&r).map(|_| J::Null), |a, _| a.zur("start", "")),
            "anpassen" => self.halt(&j, "Kolk wird neu angepasst", "Schließe vorher Spiele und andere große Programme, dann wird das Ergebnis am besten.", move || einrichten::retune(&r).map(|_| J::Null), |a, _| a.zur("einstellungen", "Kolk ist neu an diesen PC angepasst.")),
            "alt" => self.halt(&j, "Vorherige Version wird aktiviert", "", move || einrichten::go_back(&r).map(|_| J::Null), |a, _| a.neustart("")),
            "update" => self.run("start", "Suche nach Updates", "", move || Ok(einrichten::update(&r)?.map(|p| json!(p.to_string_lossy())).unwrap_or(J::Null)), |a, p| match p.as_str() { None => a.zur("einstellungen", "Alles ist aktuell."), Some(p) => { let d = a.root.dir.to_string_lossy().to_string(); match start(Path::new(p), &["aktualisieren".into(), "-Root".into(), d], None, true, None) { Ok(_) => a.ende = true, Err(e) => a.fehler(&e.to_string()) } } }),
            "setz" => { let m = j.s("m"); if let Err(e) = wunsch::set(&r, m, j.s("k"), &j["v"]) { self.fehler(&e.to_string()); return; } self.wirkt(); }
            "anwenden" => self.halt(&j, "Einstellungen werden übernommen", "Das Modell lädt mit deinen Werten neu.", move || { server::stop(&r)?; server::ensure(&r).map(|_| J::Null) }, |a, _| a.zur("einstellungen", "Deine Einstellungen gelten jetzt.")),
            "chatset" => { if let Some(c) = self.chat.as_ref().filter(|c| c.view.is_some()) { c.script("kolk.settings()"); } else { self.chatset = true; } self.chat(None); }
            "falten" => { self.leiste["schmal"] = (!self.leiste.b("schmal")).into(); self.merke(); }
            "zu" => { let k = j.s("key"); let mut l: Vec<String> = self.leiste.list("zu").iter().filter_map(|x| x.as_str().map(String::from)).collect(); let n = l.len(); l.retain(|x| !same(x, k)); if l.len() == n { l.push(k.into()); } self.leiste["zu"] = json!(l); self.merke(); }
            _ => {}
        }
    }
    /// Übernimmt geänderte Einstellungen sofort, soweit das ohne neues Laden geht.
    fn wirkt(&mut self) {
        self.groesse(); self.licht(); let id = self.stand.s("modellid").to_string(); if let Some(c) = &self.chat { c.script(&format!("window.kolkAnweisung={}", json!(wunsch::text(&self.root, &id)))); }
        if self.code.is_some() && let (Some(s), Ok(i)) = (self.root.state().filter(|s| s.s("status") == "bereit"), self.root.install()) { let _ = agent::configure(&self.root, &s, &i["profile"]); } self.lade();
    }
    fn licht(&self) { let js = format!("window.kolkSchein?.({},{})", if self.leiste.b("schmal") { SCHMAL } else { BREIT }, schein(&self.root)); for w in [&self.chat, &self.code].into_iter().flatten() { w.script(&js); } }
    fn schliessen(&mut self, cmd: &J) { if self.beschaeftigt() { CANCEL.store(true, SeqCst); self.arbeit["info"] = "Wird abgebrochen. Danach kannst du das Fenster schließen.".into(); return; } if self.frei(cmd, "Kolk beenden?") { self.ende = true; } }
    fn abgelegt(&mut self, pfade: Vec<PathBuf>) { self.zieht = false; if self.beschaeftigt() || self.modus != Modus::Verwalten || pfade.len() != 1 { return; } let p = &pfade[0]; let d = if p.is_dir() { p.clone() } else { if self.leiste.s("art") != "code" { self.notiz = "Dateien kannst du direkt in einen offenen Chat ziehen.".into(); return; } p.parent().unwrap_or(p).into() }; self.code(&d.to_string_lossy(), "", false, ""); }

    fn lade(&mut self) {
        let Ok(i) = self.root.install() else { return }; let s = self.root.state().unwrap_or(J::Null); let an = s.s("status") == "bereit";
        self.stand = json!({ "modell": i["profile"].s("title"), "modellid": i["profile"].s("id"), "an": an, "laedt": s.s("status") == "laedt", "speed": i.n("speed").round(), "ctx": if an { s.i("ctx") } else { i.i("ctx") }, "knapp": an && s.b("knapp"), "neuladen": an && s["set"] != wunsch::start(&self.root, i["profile"].s("id")), "version": self.root.version(), "zurueck": if einrichten::can_go_back(&self.root) { self.root.before() } else { String::new() } });
    }
    fn tick(&mut self) {
        self.ticks += 1; if self.modus != Modus::Verwalten || self.beschaeftigt() || !self.ticks.is_multiple_of(4) { return; } self.lade(); self.auffrischen();
        // Merken, wenn der Agent von außen beendet wurde.
        if let Some(c) = &self.code && lokal::ours(&self.root, c.service, "opencode").is_none() { self.code = None; if self.seite == "code" { self.zur("start", "Kolk Code wurde beendet. Öffne links deine Sitzung, um weiterzumachen. Der Verlauf ist gespeichert."); } }
    }
    fn bild(&self) -> J {
        let g = self.hw.gpus.first().map(|g| format!("{} ({} GB)", g.name, (g.vram as f64 / 1024.0).round())).unwrap_or("keine erkannt".into()); let mut a = self.arbeit.clone();
        if self.beschaeftigt() { let w = WORK.lock().unwrap(); a["pct"] = json!(w.pct.min(100.0).floor()); a["phase"] = PHASE.load(SeqCst).into(); a["text"] = w.text.as_str().into(); a["stopp"] = CANCEL.load(SeqCst).into(); if let Some(l) = &w.load { let rest = (l.size.saturating_sub(l.done)) as f64 / 1048576.0 / l.speed.max(0.001); let dauer = if l.speed < 0.05 { String::new() } else if rest < 60.0 { ", noch unter 1 Minute".into() } else if rest < 5400.0 { format!(", noch etwa {} Min.", (rest / 60.0).ceil()) } else { format!(", noch etwa {} Std.", komma(rest / 3600.0)) }; a["text"] = l.name.as_str().into(); a["last"] = format!("{} von {} GB, {:.0} MB/s{dauer}", komma(l.done as f64 / 1e9), komma(l.size as f64 / 1e9), l.speed).into(); } }
        let projekte: Vec<J> = if self.modus == Modus::Verwalten { self.root.projects().iter().map(|p| { let d = p.s("path"); let o = self.orte.get(d); json!({ "path": d, "name": name(d), "kurz": short(d), "used": p.s("used"), "branch": o.map(|o| o.s("branch")).unwrap_or(""), "weg": o.is_some_and(|o| !o.b("da")) }) }).collect() } else { vec![] };
        json!({ "modus": match self.modus { Modus::Setup => "setup", Modus::Update => "update", _ => "verwalten" }, "seite": self.seite, "art": if self.leiste.s("art") == "code" { "code" } else { "chat" }, "version": manifest().s("version"), "browser": matches!(self.huelle, Some(Huelle::Browser(_))), "max": matches!(&self.huelle, Some(Huelle::Fenster(f)) if f.win.is_maximized()), "schmal": self.leiste.b("schmal"), "zu": self.leiste["zu"],
            "hw": { "gpu": g, "ram": format!("{} GB", self.hw.ram.round()), "cpu": self.hw.cpu }, "modelle": self.modelle, "pfad": self.pfad, "proxy": self.proxy, "arbeit": a, "ki": self.stand, "chats": self.chats, "sitzungen": self.sitzungen, "projekte": projekte, "offen": self.zeigt().map(|w| w.id()).unwrap_or_default(), "chatda": self.chat.as_ref().is_some_and(|c| c.view.is_some()), "codeda": self.code.is_some(), "set": wunsch::all(&self.root), "profile": manifest().list("profiles").iter().map(|p| json!({ "id": p.s("id"), "titel": p.s("title"), "hinweis": p.s("hint"), "max": if p.has("maxCtx") { p.i("maxCtx") } else { 131072 }, "turbo": p.has("draft") })).collect::<Vec<_>>(), "auftritt": self.auftritt, "neues": manifest()["neu"], "notiz": self.notiz, "frage": self.frage, "zieht": self.zieht })
    }
    /// Schickt den Zustand an die Oberfläche, wenn sich etwas geändert hat, und rückt Chat und Code an ihren Platz.
    fn zeige(&mut self) {
        let j = self.bild(); let s = j.to_string(); let neu = s != self.letzter; let deckt = self.decke || !self.auftritt.is_empty() || !self.frage.is_null() || self.zieht; let seite = self.seite.clone();
        match &mut self.huelle {
            Some(Huelle::Fenster(f)) => {
                if neu && self.sichtbar { let _ = f.ui.evaluate_script(&format!("kolk.zeig({s})")); self.letzter = s; if !f.win.is_visible() { f.win.set_visible(true); f.win.set_focus(); } }
                let p = self.arbeit.b("laeuft").then(|| j["arbeit"].n("pct")).filter(|p| *p > 0.0); if neu { f.win.set_progress_bar(ProgressBarState { progress: p.map(|p| p as u64), state: Some(if p.is_some() && self.job.is_some() { ProgressState::Normal } else { ProgressState::None }), desktop_filename: None }); }
                for (n, w) in [("chat", &self.chat), ("code", &self.code)] { if let Some(Web { view: Some(v), .. }) = w { let _ = v.set_visible(n == seite && !deckt); } }
            }
            Some(Huelle::Browser(b)) => if neu { let (m, c) = &*b.stand; let mut g = m.lock().unwrap(); g.0 += 1; g.1 = s.clone(); self.letzter = s; c.notify_all(); }
            None => {}
        }
    }
    fn groesse(&self) { if let Some(Huelle::Fenster(f)) = &self.huelle { let z = zoom(&self.root); let _ = f.ui.zoom(z); let s = f.win.inner_size().to_logical::<f64>(f.win.scale_factor()); let _ = f.ui.set_bounds(Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: s.into() }); for w in [&self.chat, &self.code] { if let Some(Web { view: Some(v), .. }) = w { let _ = v.zoom(z); let _ = v.set_bounds(flaeche(&f.win, self.leiste.b("schmal"), z)); } } } }
    fn aufraeumen(&mut self) {
        if let Some(Huelle::Fenster(f)) = &self.huelle { f.win.set_visible(false); if self.modus == Modus::Verwalten { let s = f.win.inner_size().to_logical::<f64>(f.win.scale_factor()); let max = f.win.is_maximized(); let datei = self.root.p(r"state\fenster-kolk.txt"); let alt = read_trim(&datei); let mut z = alt.split(' '); let (w, h) = if max { (z.next().and_then(|x| x.parse().ok()).unwrap_or(1240.0), z.next().and_then(|x| x.parse().ok()).unwrap_or(820.0)) } else { (s.width, s.height) }; if !f.win.is_minimized() { let _ = write(&datei, &format!("{w:.0} {h:.0} {}", if max { "max" } else { "normal" })); } } }
        let code = self.code.is_some(); self.chat = None; self.code = None; self.huelle = None; if code { let _ = agent::stop(&self.root); }
        if self.modus == Modus::Verwalten && wunsch::app(&self.root).b("schluss") { let _ = server::stop(&self.root); }
    }
}
fn flaeche(w: &Window, schmal: bool, zoom: f64) -> Rect { let s = w.inner_size().to_logical::<f64>(w.scale_factor()); let (x, y) = (if schmal { SCHMAL } else { BREIT } * zoom, KOPF * zoom); Rect { position: LogicalPosition::new(x, y).into(), size: LogicalSize::new((s.width - x).max(1.0), (s.height - y).max(1.0)).into() } }
/// Schriftgröße und Stärke des Lichtscheins aus den Einstellungen.
fn zoom(r: &Root) -> f64 { match wunsch::app(r).n("zoom") { z if z > 0.0 => z.clamp(0.8, 1.5), _ => 1.0 } }
fn schein(r: &Root) -> f64 { let a = wunsch::app(r); if a.has("schein") { a.n("schein").clamp(0.0, 1.0) } else { 1.0 } }
fn basis(ctx: &mut WebContext) -> WebViewBuilder<'_> { WebViewBuilder::new_with_web_context(ctx).with_background_color((1, 22, 39, 255)).with_theme(Theme::Dark).with_additional_browser_args(ARGS).with_general_autofill_enabled(false).with_devtools(cfg!(debug_assertions)) }

pub fn open(modus: Modus, root: Root, cmd: &str, offline: bool, links: bool, browser: bool) -> Res<()> {
    unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } if modus == Modus::Verwalten { root.install()?; } if browser || wry::webview_version().is_err() { return im_browser(modus, root, cmd, offline, links); }
    let mut lp = EventLoopBuilder::<Tun>::with_user_event().build(); let px = Mutex::new(lp.create_proxy()); let post: Post = Arc::new(move |t| { let _ = px.lock().unwrap().send_event(t); }); let mut app = App::new(modus, root, cmd, offline, links, post.clone());
    // Vor der Installation gibt es noch keinen eigenen Ordner. Das Browserprofil liegt dann im Temp-Ordner und wird danach gelöscht.
    let tmp = (modus != Modus::Verwalten).then(|| std::env::temp_dir().join(format!("Kolk-Fenster-{}", std::process::id()))); let daten = tmp.clone().unwrap_or_else(|| app.root.p(r"agent-daten\webview"));
    let alt = read_trim(&app.root.p(r"state\fenster-kolk.txt")); let z: Vec<&str> = if modus == Modus::Verwalten { alt.split(' ').collect() } else { vec![] }; let n = |i: usize, d: f64| z.get(i).and_then(|x| x.parse::<f64>().ok()).unwrap_or(d); let mon = lp.primary_monitor().map(|m| m.size().to_logical::<f64>(m.scale_factor())).unwrap_or(LogicalSize::new(1280.0, 800.0)); let (w, h) = (n(0, if modus == Modus::Verwalten { 1240.0 } else { 980.0 }).clamp(760.0, mon.width), n(1, if modus == Modus::Verwalten { 820.0 } else { 700.0 }).clamp(520.0, (mon.height - 48.0).max(520.0)));
    // Die Titelleiste fällt später weg und ihre Höhe kommt zur Fläche dazu. Ohne den Abzug würde das Fenster bei jedem Start wachsen.
    let titel = unsafe { [SM_CYCAPTION, SM_CYSIZEFRAME, SM_CXPADDEDBORDER].iter().map(|m| GetSystemMetrics(*m)).sum::<i32>() } as f64 / lp.primary_monitor().map_or(1.0, |m| m.scale_factor());
    let win = WindowBuilder::new().with_title("Kolk").with_inner_size(LogicalSize::new(w, h - titel)).with_min_inner_size(LogicalSize::new(760.0, 520.0)).with_position(LogicalPosition::new(((mon.width - w) / 2.0).max(0.0), ((mon.height - 48.0 - h) / 2.0).max(0.0))).with_visible(false).with_maximized(z.get(2) == Some(&"max")).with_background_color((1, 22, 39, 255)).with_theme(Some(tao::window::Theme::Dark)).with_window_icon(Icon::from_resource(1, None).ok()).build(&lp).map_err(|e| Err::Msg(e.to_string()))?;
    let hwnd = HWND(win.hwnd() as _); let zeiger = Box::leak(Box::new(post.clone())) as *const Post as usize; unsafe { let (an, rand) = (1i32, 0x00402408u32); let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &an as *const _ as _, 4); let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, &rand as *const _ as _, 4); let _ = SetWindowSubclass(hwnd, Some(frame), 1, zeiger); let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); }
    let mut ctx = WebContext::new(Some(daten)); let t0 = Instant::now();
    // Direkt nach einem Neustart hält der alte Prozess das Browserprofil noch kurz fest.
    let ui = loop {
        let (p1, p2) = (post.clone(), post.clone()); let s = win.inner_size().to_logical::<f64>(win.scale_factor());
        let b = basis(&mut ctx).with_bounds(Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: s.into() }).with_hotkeys_zoom(false).with_browser_accelerator_keys(cfg!(debug_assertions)).with_default_context_menus(false).with_custom_protocol("kolk".into(), |_, _| wry::http::Response::builder().header("Content-Type", "text/html; charset=utf-8").body(UI.as_bytes().into()).unwrap()).with_url("kolk://localhost/")
            .with_navigation_handler(|u| u.starts_with("kolk://localhost") || u.starts_with("http://kolk.localhost")).with_new_window_req_handler(|u, _| { link(&u); NewWindowResponse::Deny })
            .with_ipc_handler(move |m| { if let Ok(j) = serde_json::from_str::<J>(m.body()) { p1(Box::new(move |a| a.befehl(j))); } })
            .with_drag_drop_handler(move |e| { match e { DragDropEvent::Enter { paths, .. } => { let gut = paths.len() == 1; p2(Box::new(move |a| a.zieht = gut && a.modus == Modus::Verwalten && a.job.is_none())); } DragDropEvent::Drop { paths, .. } => p2(Box::new(move |a| a.abgelegt(paths))), DragDropEvent::Leave => p2(Box::new(|a| a.zieht = false)), _ => {} } true });
        match b.build_as_child(&win) { Ok(v) => break v, Err(e) if t0.elapsed().as_secs() > 8 => return fail(format!("Das Fenster lässt sich nicht öffnen. {e}")), _ => std::thread::sleep(Duration::from_millis(400)) }
    };
    app.huelle = Some(Huelle::Fenster(Box::new(Fenster { win, ui, ctx }))); app.los(); app.groesse(); let mut schmal = app.leiste.b("schmal"); let mut next = Instant::now();
    lp.run_return(|e, _, cf| {
        let mut tu = true; match e { Event::UserEvent(t) => t(&mut app), Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => { let ja = !app.frage.is_null(); app.schliessen(&json!({ "t": "schliessen", "ja": ja })); } Event::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }, .. } => app.groesse(), Event::NewEvents(StartCause::ResumeTimeReached { .. } | StartCause::Init) => { if t0.elapsed().as_secs() > 6 { app.sichtbar = true; } app.tick(); next = Instant::now() + Duration::from_millis(if app.beschaeftigt() { 200 } else { 500 }); } _ => tu = false }
        if app.ende { *cf = ControlFlow::Exit; return; } if tu { if schmal != app.leiste.b("schmal") { schmal = !schmal; app.groesse(); app.licht(); } app.zeige(); } *cf = ControlFlow::WaitUntil(next);
    });
    app.aufraeumen(); if let Some(t) = tmp { for _ in 0..12 { if del_dir(&t).is_ok() { break; } std::thread::sleep(Duration::from_millis(250)); } } Ok(())
}

/// Ohne WebView2 (fehlt auf manchen Windows-10-PCs) erscheint dieselbe Oberfläche im normalen Browser. Nur dieser PC kommt mit dem zufälligen Schlüssel heran.
fn im_browser(modus: Modus, root: Root, cmd: &str, offline: bool, links: bool) -> Res<()> {
    let (tx, rx) = mpsc::channel::<Tun>(); let tx = Mutex::new(tx); let post: Post = Arc::new(move |t| { let _ = tx.lock().unwrap().send(t); }); let (l, key) = (TcpListener::bind("127.0.0.1:0")?, agent::secret()); let port = l.local_addr()?.port(); let stand = Arc::new((Mutex::new((0u64, String::new())), Condvar::new())); let zuletzt = Arc::new(Mutex::new(Instant::now()));
    let (s2, p2, z2, k2) = (stand.clone(), post.clone(), zuletzt.clone(), key.clone());
    std::thread::spawn(move || for c in l.incoming().flatten() { let (stand, post, zuletzt, key) = (s2.clone(), p2.clone(), z2.clone(), k2.clone()); std::thread::spawn(move || {
        let _ = c.set_read_timeout(Some(Duration::from_secs(10))); let Ok(mut out) = c.try_clone() else { return }; let mut r = BufReader::new(c); let (mut l, mut len, mut host, mut ok) = (String::new(), 0usize, false, false); let _ = r.read_line(&mut l); let mut w = l.split(' '); let (m, pfad) = (w.next().unwrap_or("").to_string(), w.next().unwrap_or("").to_string());
        loop { l.clear(); if r.read_line(&mut l).unwrap_or(0) <= 2 { break; } if let Some((k, v)) = l.split_once(':') { let v = v.trim(); match k.to_lowercase().as_str() { "content-length" => len = v.parse().unwrap_or(0), "host" => host = v == format!("127.0.0.1:{port}"), "x-kolk" => ok = v == key, _ => {} } } }
        let mut send = |code: &str, typ: &str, b: &str| { let _ = out.write_all(format!("HTTP/1.1 {code}\r\nContent-Type: {typ}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Frame-Options: DENY\r\nConnection: close\r\n\r\n{b}", b.len()).as_bytes()); };
        if !host || len > 1 << 20 { return send("403 Forbidden", "text/plain", ""); } if m == "GET" && pfad == "/" { return send("200 OK", "text/html", UI); } if !ok { return send("403 Forbidden", "text/plain", ""); } *zuletzt.lock().unwrap() = Instant::now();
        if m == "POST" { let mut b = vec![0; len]; if r.read_exact(&mut b).is_ok() && let Ok(j) = serde_json::from_slice::<J>(&b) { post(Box::new(move |a| a.befehl(j))); } return send("204 No Content", "text/plain", ""); }
        let n: u64 = pfad.rsplit('=').next().and_then(|x| x.parse().ok()).unwrap_or(0); let (mx, cv) = &*stand; let t = { let g = cv.wait_timeout_while(mx.lock().unwrap(), Duration::from_secs(8), |g| g.0 == n || g.1.is_empty()).unwrap().0; format!("{{\"n\":{},\"z\":{}}}", g.0, if g.1.is_empty() { "null" } else { &g.1 }) }; *zuletzt.lock().unwrap() = Instant::now(); send("200 OK", "application/json", &t);
    }); });
    let mut app = App::new(modus, root, cmd, offline, links, post); app.huelle = Some(Huelle::Browser(Browser { stand })); let url = format!("http://127.0.0.1:{port}/#{key}"); if env("KOLK_UI_DATEI").is_empty() { link(&url); } else { write(Path::new(&env("KOLK_UI_DATEI")), &url)?; } app.los(); let t0 = Instant::now(); let mut next = Instant::now();
    while !app.ende {
        if let Ok(t) = rx.recv_timeout(next.saturating_duration_since(Instant::now())) { t(&mut app); } else { app.tick(); next = Instant::now() + Duration::from_millis(if app.beschaeftigt() { 200 } else { 500 }); } app.zeige();
        if t0.elapsed().as_secs() > 120 && zuletzt.lock().unwrap().elapsed().as_secs() > 60 && !app.beschaeftigt() && (app.code.is_none() || !agent::busy(&app.root)) { break; } // Der Tab ist geschlossen.
    }
    if let Some(Huelle::Browser(b)) = &app.huelle { let mut g = b.stand.0.lock().unwrap(); g.0 += 1; g.1 = json!({ "ende": true }).to_string(); b.stand.1.notify_all(); } std::thread::sleep(Duration::from_millis(700)); app.aufraeumen(); Ok(())
}
