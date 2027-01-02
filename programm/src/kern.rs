//! Gemeinsame Grundlagen: JSON, Fortschritt, Hilfsprogramme, Hardware, Modellwahl, Speicherplanung.
use serde_json::{Value, json};
use std::{collections::HashMap, fs, io::Read, os::windows::process::CommandExt, path::{Path, PathBuf}, process::{Child, Command, Stdio}, sync::{Mutex, atomic::{AtomicBool, AtomicU8, Ordering::SeqCst}}, time::{Duration, Instant, SystemTime}};
use windows::{Win32::{Foundation::*, System::{Performance::*, Registry::*, SystemInformation::*, Threading::*}, UI::WindowsAndMessaging::*}, core::*};

pub type J = Value;

#[derive(Debug)]
pub enum Err { Canceled, NotFound(String), Msg(String) }
pub type Res<T> = std::result::Result<T, Err>;
impl std::fmt::Display for Err { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { match self { Err::Canceled => f.write_str("Abgebrochen."), Err::NotFound(u) => write!(f, "Nicht gefunden oder gesperrt: {u}"), Err::Msg(s) => f.write_str(s) } } }
impl From<std::io::Error> for Err { fn from(e: std::io::Error) -> Self { Err::Msg(e.to_string()) } }
impl From<zip::result::ZipError> for Err { fn from(e: zip::result::ZipError) -> Self { Err::Msg(e.to_string()) } }
impl From<serde_json::Error> for Err { fn from(e: serde_json::Error) -> Self { Err::Msg(e.to_string()) } }
impl From<windows::core::Error> for Err { fn from(e: windows::core::Error) -> Self { Err::Msg(e.message()) } }
pub fn fail<T>(s: impl Into<String>) -> Res<T> { Err(Err::Msg(s.into())) }

/// Werte lesen, ohne jedes Mal den Typ zu prüfen. Fehlende Werte sind leer statt ein Fehler.
pub trait Lesen { fn s(&self, k: &str) -> &str; fn n(&self, k: &str) -> f64; fn i(&self, k: &str) -> i64; fn b(&self, k: &str) -> bool; fn list(&self, k: &str) -> &[J]; fn has(&self, k: &str) -> bool; }
impl Lesen for J {
    fn s(&self, k: &str) -> &str { self[k].as_str().unwrap_or("") }
    fn n(&self, k: &str) -> f64 { self[k].as_f64().unwrap_or(0.0) }
    fn i(&self, k: &str) -> i64 { self[k].as_i64().unwrap_or_else(|| self.n(k) as i64) }
    fn b(&self, k: &str) -> bool { self[k].as_bool().unwrap_or(false) }
    fn list(&self, k: &str) -> &[J] { self[k].as_array().map(|a| a.as_slice()).unwrap_or(&[]) }
    fn has(&self, k: &str) -> bool { !self[k].is_null() }
}
pub fn load(p: &Path) -> Option<J> { serde_json::from_str(fs::read_to_string(p).ok()?.trim_start_matches('\u{feff}')).ok() }
pub fn save(p: &Path, j: &J) -> Res<()> { write(p, &j.to_string()) }
pub fn manifest() -> &'static J { static M: std::sync::OnceLock<J> = std::sync::OnceLock::new(); M.get_or_init(|| serde_json::from_slice(crate::FILES[0].1).unwrap()) }

/// Fortschritt der laufenden Arbeit. Das Fenster liest ihn regelmäßig aus, ohne Fenster landet er im Protokoll.
#[derive(Clone)] pub struct Load { pub name: String, pub done: u64, pub size: u64, pub speed: f64 }
pub struct Work { pub text: String, pub pct: f64, pub load: Option<Load>, pub log: Option<PathBuf> }
pub static WORK: Mutex<Work> = Mutex::new(Work { text: String::new(), pct: -1.0, load: None, log: None });
pub static CANCEL: AtomicBool = AtomicBool::new(false); pub static PHASE: AtomicU8 = AtomicU8::new(0);
pub fn reset() { let mut w = WORK.lock().unwrap(); w.text = "Wird vorbereitet".into(); w.pct = -1.0; w.load = None; CANCEL.store(false, SeqCst); PHASE.store(0, SeqCst); }
pub fn log(s: &str) { if let Some(p) = &WORK.lock().unwrap().log { append(p, &format!("{s}\r\n")); } }
pub fn append(p: &Path, s: &str) { use std::io::Write; if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(p) { let _ = f.write_all(s.as_bytes()); } }
pub fn progress(text: &str, pct: f64, load: Option<Load>) -> Res<()> {
    if CANCEL.load(SeqCst) { return Err(Err::Canceled); } let new = { let mut w = WORK.lock().unwrap(); let n = pct < 0.0 && w.text != text; w.text = text.into(); w.pct = pct; w.load = load; n }; if new { log(&format!("> {text}")); } Ok(())
}
pub fn report(text: &str) -> Res<()> { progress(text, -1.0, None) }

pub fn write(p: &Path, text: &str) -> Res<()> { let t = PathBuf::from(format!("{}.tmp", p.display())); fs::write(&t, text)?; fs::rename(&t, p)?; Ok(()) }
pub fn read_trim(p: &Path) -> String { fs::read_to_string(p).unwrap_or_default().trim_start_matches('\u{feff}').trim().to_string() }
pub fn del(p: &Path) { let _ = fs::remove_file(p); }
/// Git und OpenCode legen schreibgeschützte Dateien an, die Windows sonst nicht löscht. Verknüpfte Ordner werden nicht betreten.
pub fn del_dir(p: &Path) -> Res<()> {
    #[allow(clippy::permissions_set_readonly_false)]
    fn unlock(d: &Path) -> std::io::Result<()> { use std::os::windows::fs::MetadataExt; for e in fs::read_dir(d)? { let e = e?; let m = fs::symlink_metadata(e.path())?; if m.file_attributes() & 0x400 != 0 { continue; } if m.permissions().readonly() { let mut q = m.permissions(); q.set_readonly(false); fs::set_permissions(e.path(), q)?; } if m.is_dir() { unlock(&e.path())?; } } Ok(()) }
    if p.is_dir() { unlock(p)?; fs::remove_dir_all(p)?; } Ok(())
}
pub fn system32(exe: &str) -> PathBuf { let mut b = [0u16; 260]; let n = unsafe { GetSystemDirectoryW(Some(&mut b)) } as usize; PathBuf::from(String::from_utf16_lossy(&b[..n])).join(exe) }
pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
pub fn env(n: &str) -> String { std::env::var(n).unwrap_or_default() }
pub type Env = HashMap<String, String>;
pub fn start(exe: &Path, args: &[String], dir: Option<&Path>, hidden: bool, env: Option<&Env>) -> Res<Child> {
    let mut c = Command::new(exe); c.args(args).current_dir(dir.or(exe.parent()).unwrap()).creation_flags(if hidden { CREATE_NO_WINDOW.0 } else { CREATE_NEW_CONSOLE.0 }); if hidden { c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()); } if let Some(e) = env { c.envs(e); } Ok(c.spawn()?)
}
/// Führt ein Hilfsprogramm aus und liefert Ausgabe und Fehlertext zusammen. Der Code ist -1, wenn es zu lange dauert.
pub fn run(exe: &Path, args: &[&str], secs: u64, env: Option<&Env>) -> Res<(String, i32)> {
    let mut c = Command::new(exe); c.args(args).creation_flags(CREATE_NO_WINDOW.0).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()); if let Some(e) = env { c.envs(e); } let mut p = c.spawn()?;
    fn reader(mut r: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> { std::thread::spawn(move || { let mut b = vec![]; let _ = r.read_to_end(&mut b); b }) }
    let (a, b) = (reader(p.stdout.take().unwrap()), reader(p.stderr.take().unwrap())); let end = Instant::now() + Duration::from_secs(secs);
    let code = loop { if let Some(s) = p.try_wait()? { break s.code().unwrap_or(-1); } if Instant::now() > end { let _ = p.kill(); let _ = p.wait(); break -1; } std::thread::sleep(Duration::from_millis(40)); };
    Ok((String::from_utf8_lossy(&a.join().unwrap_or_default()).into_owned() + &String::from_utf8_lossy(&b.join().unwrap_or_default()), code))
}
pub fn now() -> String { let t = unsafe { GetLocalTime() }; format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond) }
/// Tage seit dem 1.1.0001, wie in den Dateien früherer Versionen.
pub fn day() -> i64 { SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs() as i64 / 86400 + 719162 }
pub fn box_(text: &str, title: &str, style: MESSAGEBOX_STYLE) -> bool { let (t, h) = (wide(text), wide(title)); let r = unsafe { MessageBoxW(None, PCWSTR(t.as_ptr()), PCWSTR(h.as_ptr()), style | MB_SETFOREGROUND) }; r == IDYES || r == IDOK }

/// Ein fremder oder eigener Prozess. Der Griff bleibt gültig, auch wenn Windows die Nummer neu vergibt.
pub struct Proc(HANDLE); unsafe impl Send for Proc {}
impl Drop for Proc { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } } }
impl Proc {
    pub fn open(id: u32) -> Option<Proc> { if id == 0 { return None; } unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, id) }.ok().map(Proc).filter(|p| p.alive()) }
    pub fn alive(&self) -> bool { unsafe { WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT } }
    pub fn path(&self) -> Option<PathBuf> { let mut b = vec![0u16; 32768]; let mut n = b.len() as u32; unsafe { QueryFullProcessImageNameW(self.0, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n) }.ok()?; Some(PathBuf::from(String::from_utf16_lossy(&b[..n as usize]))) }
    pub fn stop(self) -> Res<()> { unsafe { let _ = TerminateProcess(self.0, 1); if WaitForSingleObject(self.0, 15000) == WAIT_TIMEOUT { return fail("Der KI-Server lässt sich nicht beenden. Bitte den PC neu starten."); } } Ok(()) }
}

/// Registry, nur das Nötigste.
pub struct Key(HKEY); impl Drop for Key { fn drop(&mut self) { unsafe { let _ = RegCloseKey(self.0); } } }
impl Key {
    pub fn open(root: HKEY, path: &str, write: bool) -> Option<Key> { let mut k = HKEY::default(); unsafe { RegOpenKeyExW(root, &HSTRING::from(path), None, if write { KEY_READ | KEY_WRITE } else { KEY_READ }, &mut k) }.is_ok().then_some(Key(k)) }
    pub fn create(root: HKEY, path: &str) -> Res<Key> { let mut k = HKEY::default(); unsafe { RegCreateKeyW(root, &HSTRING::from(path), &mut k) }.ok()?; Ok(Key(k)) }
    pub fn raw(&self, name: &str) -> Option<Vec<u8>> { let h = HSTRING::from(name); let mut n = 0u32; unsafe { RegQueryValueExW(self.0, &h, None, None, None, Some(&mut n)).is_ok().then_some(())?; let mut b = vec![0u8; n as usize]; RegQueryValueExW(self.0, &h, None, None, Some(b.as_mut_ptr()), Some(&mut n)).is_ok().then_some(())?; b.truncate(n as usize); Some(b) } }
    pub fn text(&self, name: &str) -> String { let b = self.raw(name).unwrap_or_default(); let w: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(); String::from_utf16_lossy(&w).trim_end_matches('\0').trim().to_string() }
    pub fn set(&self, name: &str, v: &str) { let w = wide(v); let b: Vec<u8> = w.iter().flat_map(|c| c.to_le_bytes()).collect(); unsafe { let _ = RegSetValueExW(self.0, &HSTRING::from(name), None, REG_SZ, Some(&b)); } }
    pub fn set_num(&self, name: &str, v: u32) { unsafe { let _ = RegSetValueExW(self.0, &HSTRING::from(name), None, REG_DWORD, Some(&v.to_le_bytes())); } }
    pub fn subs(&self) -> Vec<String> { let mut out = vec![]; loop { let mut b = [0u16; 256]; let mut n = 256u32; if unsafe { RegEnumKeyExW(self.0, out.len() as u32, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None) }.is_err() { return out; } out.push(String::from_utf16_lossy(&b[..n as usize])); } }
}

#[derive(Clone, Debug)] pub struct Gpu { pub name: String, pub vendor: String, pub vram: i64 }
#[derive(Clone, Debug, Default)] pub struct Hardware { pub gpus: Vec<Gpu>, pub ram: f64, pub cpu: String }
fn memory() -> MEMORYSTATUSEX { let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() }; unsafe { let _ = GlobalMemoryStatusEx(&mut m); } m }
pub fn free_ram() -> i64 { (memory().ullAvailPhys >> 20) as i64 }
impl Hardware {
    /// Ab 3,5 GB eigenem Speicher zählt eine Karte. Kleinere Chips (Office-Grafik) bremsen eher.
    pub fn main(&self) -> Option<&Gpu> { self.gpus.iter().find(|g| g.vram >= 3500) }
    pub fn json(&self) -> J { json!({ "Gpus": self.gpus.iter().map(|g| json!({ "Name": g.name, "Vendor": g.vendor, "VramMiB": g.vram })).collect::<Vec<_>>(), "RamGiB": self.ram, "Cpu": self.cpu }) }
    pub fn detect() -> Hardware {
        let mut h = Hardware { ram: (memory().ullTotalPhys as f64 / 1073741824.0 * 10.0).round() / 10.0, ..Default::default() };
        if let Some(k) = Key::open(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", false) { h.cpu = k.text("ProcessorNameString"); }
        let class = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
        for n in Key::open(HKEY_LOCAL_MACHINE, class, false).map(|k| k.subs()).unwrap_or_default() {
            let Some(k) = Key::open(HKEY_LOCAL_MACHINE, &format!("{class}\\{n}"), false) else { continue }; let (id, name) = (k.text("MatchingDeviceId").to_lowercase(), k.text("DriverDesc")); let Some(ven) = id.strip_prefix(r"pci\ven_") else { continue }; if name.is_empty() { continue; }
            let mem = k.raw("HardwareInformation.qwMemorySize").filter(|b| b.len() >= 8).map(|b| i64::from_le_bytes(b[..8].try_into().unwrap())).unwrap_or(0);
            h.gpus.push(Gpu { name, vendor: match ven.get(..4) { Some("10de") => "NVIDIA", Some("1002") => "AMD", Some("8086") => "Intel", _ => "Andere" }.into(), vram: mem >> 20 });
        }
        let smi = system32("nvidia-smi.exe");
        if smi.exists() && let Ok((o, 0)) = run(&smi, &["--query-gpu=name,memory.total", "--format=csv,noheader,nounits"], 20, None) {
            let rows: Vec<Gpu> = o.lines().filter_map(|l| { let (n, m) = l.rsplit_once(',')?; Some(Gpu { name: n.trim().into(), vendor: "NVIDIA".into(), vram: m.trim().parse().ok()? }) }).collect(); if !rows.is_empty() { h.gpus.retain(|g| g.vendor != "NVIDIA"); h.gpus.extend(rows); }
        }
        h.gpus.sort_by_key(|g| -g.vram); h
    }
}

/// Belegter eigener Grafikspeicher in MiB über alle Programme, größter Wert aller Karten.
fn gpu_used() -> Option<i64> {
    unsafe {
        let (mut q, mut c) = (PDH_HQUERY::default(), PDH_HCOUNTER::default()); if PdhOpenQueryW(None, 0, &mut q) != 0 { return None; }
        let r = (|| { if PdhAddEnglishCounterW(q, w!(r"\GPU Adapter Memory(*)\Dedicated Usage"), 0, &mut c) != 0 || PdhCollectQueryData(q) != 0 { return None; } let (mut size, mut n) = (0u32, 0u32); PdhGetFormattedCounterArrayW(c, PDH_FMT_LARGE, &mut size, &mut n, None); if size == 0 { return None; }
            let mut b = vec![0u64; size as usize / 8 + 1]; let p = b.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W; if PdhGetFormattedCounterArrayW(c, PDH_FMT_LARGE, &mut size, &mut n, Some(p)) != 0 { return None; } std::slice::from_raw_parts(p, n as usize).iter().map(|i| i.FmtValue.Anonymous.largeValue >> 20).max() })(); PdhCloseQuery(q); r
    }
}
#[derive(Default, Clone, Copy)] pub struct Vram { pub free: i64, pub hidden: i64, pub total: i64 }
impl Vram {
    /// Nutzen andere Programme die Karte mit, schwankt ihr Bedarf. Mit zu wenig Reserve lagert Windows aus. Gemessen mit einem Spiel nebenher: 39 statt 11 Token/s.
    pub fn spare(&self) -> i64 { if self.hidden > 1000 { 800 } else { 0 } }
    /// Liest Zeilen wie "CUDA0: NVIDIA GeForce RTX 5080 (16302 MiB, 14000 MiB free)".
    pub fn parse(o: &str) -> (i64, i64, String) { let mut best = (0, 0, String::new()); for l in o.lines() { let Some(r) = l.trim_end().strip_suffix(" MiB free)") else { continue }; let Some((a, f)) = r.rsplit_once(" MiB, ") else { continue }; let Some((n, t)) = a.rsplit_once(" (") else { continue }; if let (Ok(t), Ok(f)) = (t.parse(), f.parse::<i64>()) && f > best.0 { best = (f, t, n.to_string()); } } best }
    /// Windows meldet den KI-Programmen auch Speicher als frei, den andere Programme gerade nutzen. Wird der belegt,
    /// lagert Windows aus und alles wird extrem langsam. Deshalb zählt der kleinere Wert aus Meldung und echter Belegung.
    pub fn detect(dir: &Path) -> Vram {
        let o = run(&dir.join("llama-server.exe"), &["--list-devices"], 60, None).map(|x| x.0).unwrap_or_default(); let (seen, total, name) = Vram::parse(&o); let mut real = seen; let smi = system32("nvidia-smi.exe");
        if name.contains("NVIDIA") && smi.exists() { if let Ok((o, _)) = run(&smi, &["--query-gpu=memory.free", "--format=csv,noheader,nounits"], 20, None) && let Some(m) = o.lines().filter_map(|l| l.trim().parse::<i64>().ok()).max() { real = m; } }
        else if seen > 0 && let Some(u) = gpu_used() && u < total { real = total - u; }
        Vram { free: seen.min(real).max(0), hidden: (seen - real).max(0), total }
    }
}

/// Modell aus dem Katalog (manifest.json).
pub mod katalog {
    use super::*;
    pub fn fits(p: &J, hw: &Hardware) -> bool { p.n("minVramMiB") <= hw.main().map(|g| g.vram).unwrap_or(0) as f64 && p.n("minRamGiB") <= hw.ram }
    pub fn select<'a>(man: &'a J, hw: &Hardware) -> Option<&'a J> { man.list("profiles").iter().find(|p| fits(p, hw)) }
    pub fn by_id<'a>(man: &'a J, id: &str) -> Option<&'a J> { man.list("profiles").iter().find(|p| p.s("id") == id) }
    pub fn files(p: &J) -> Vec<&J> { let mut l: Vec<&J> = p.list("files").iter().collect(); if p.has("draft") { l.push(&p["draft"]); } l }
    pub fn programs(man: &J) -> Vec<&J> { man["runtimes"].as_object().into_iter().flatten().flat_map(|(_, r)| r.list("files")).chain([&man["msvc"], &man["agent"]["standard"], &man["agent"]["baseline"], &man["desktop"]["app"]]).chain(man["desktop"].list("browser")).collect() }
    pub fn size_gb(p: &J) -> i64 { (files(p).iter().map(|f| f.n("size")).sum::<f64>() / 1e9).round() as i64 }
    pub fn ollama(p: &J) -> Option<J> { let o = p["ollama"].as_object()?; let mut v = p.clone(); let m = v.as_object_mut()?; for (k, x) in o { m.insert(k.clone(), x.clone()); } m.remove("ollama"); Some(v) }
    pub fn runtimes(hw: &Hardware) -> &'static [&'static str] { match hw.main() { None => &["cpu"], Some(g) if g.vendor == "NVIDIA" => &["cuda", "vulkan", "cpu"], _ => &["vulkan", "cpu"] } }
}

/// level ist die kleinste erlaubte Stufe der Leiter. 0 = nur der freie Speicher entscheidet. Nach einem Speicherfehler fällt erst das
/// Turbo-Modell weg, dann geht es von der benutzten Stufe aus eine tiefer. Stufe 7 rechnet nur mit dem Prozessor, danach ist Schluss.
#[derive(Debug, Clone)] pub struct Plan { pub ctx: i64, pub step: i64, pub draft: bool, pub on_gpu: bool, pub cpu_only: bool, pub give_up: bool }
const LADDER: [i64; 7] = [131072, 98304, 65536, 49152, 32768, 24576, 16384];
impl Plan {
    pub fn make(p: &J, vram: i64, ram: i64, level: i64, want: bool, spare: i64) -> Plan {
        let (max, gpu, kv) = (if p.has("maxCtx") { p.n("maxCtx") } else { LADDER[0] as f64 }, p.n("gpuMiB"), p.n("kvBytes")); let on_gpu = vram as f64 >= gpu + 1200.0;
        // Passt das Modell nicht ganz auf die Karte, teilen sich Grafik- und Arbeitsspeicher die Last.
        let mut avail = if on_gpu { vram as f64 - gpu - 1200.0 - spare as f64 } else { ram as f64 - p.n("ramMiB") - 1500.0 + (vram as f64 - 1200.0).max(0.0) }; let (mut draft, mut i) = (false, 0usize);
        if on_gpu && want && p.has("draft") && (avail - p.n("draftMiB")) * 1048576.0 >= 65536.0 * kv { avail -= p.n("draftMiB"); draft = true; }
        // 32768 ist der kleinste Startwert. Darunter reicht es für den Coding-Agenten kaum, und gespart wären nur etwa 200 MB. Kleiner wird es erst nach einem Speicherfehler.
        while i < 4 && (LADDER[i] as f64 > max || LADDER[i] as f64 * kv > avail * 1048576.0) { i += 1; }
        let t = (i as i64).max(level); Plan { step: t, ctx: LADDER[(t as usize).min(6)], draft, on_gpu, cpu_only: vram <= 0 || t > 6, give_up: t > 7 }
    }
}
