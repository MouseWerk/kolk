//! Installation, Update, Deinstallation und Offline-Paket. Alles landet in einem Ordner im Benutzerprofil.
use crate::{dienst::*, kern::*, laden::*};
use serde_json::json;
use std::{collections::HashSet, fs, path::{Path, PathBuf}, sync::atomic::Ordering::SeqCst, time::{Duration, SystemTime}};
use windows::{Win32::{Foundation::CloseHandle, Storage::FileSystem::GetVolumeInformationW, System::{Com::*, Diagnostics::ToolHelp::*, Registry::*, SystemInformation::*, Threading::*}, UI::Shell::*}, core::*};

const APPKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Kolk";
const MSVC: [&str; 3] = ["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll"];

fn unpack(target: &Path, exe: &str, files: &[J], r: &Root, online: bool, label: &str) -> Res<()> {
    let (man, mark, cache) = (manifest(), target.join(".fertig"), r.p("cache")); let want = files.iter().map(|f| f.s("sha256")).collect::<Vec<_>>().join(","); if read_trim(&mark) == want && target.join(exe).exists() { return Ok(()); }
    del_dir(target)?; let zips = files.iter().map(|f| fetch(f, &cache, &[], man, online)).collect::<Res<Vec<_>>>()?;
    // Die Microsoft-Laufzeit liegt bei PyPI. Ist das gesperrt, reicht meist die Fassung, die Windows schon hat.
    let msvc = match fetch(&man["msvc"], &cache, &[], man, online) { Ok(p) => Some(p), Err(Err::Canceled) => return Err(Err::Canceled), Err(e) => { if !MSVC.iter().all(|x| system32(x).exists()) { return Err(e); } None } };
    let text = format!("{label} wird entpackt"); report(&text)?; for z in &zips { unzip(z, target, &[], &text)?; } if let Some(m) = msvc { unzip(&m, target, &MSVC, &text)?; } write(&mark, &want)?; for z in &zips { del(z); del(&PathBuf::from(format!("{}.ok", z.display()))); } Ok(())
}
fn test(exe: &Path, arg: &str, env: Option<&Env>) -> (String, bool) { match run(exe, &[arg], 120, env) { Ok((o, c)) => (o, c == 0), Err(e) => (e.to_string(), false) } }
fn arm() -> bool { let (mut a, mut b) = (IMAGE_FILE_MACHINE::default(), IMAGE_FILE_MACHINE::default()); unsafe { IsWow64Process2(GetCurrentProcess(), &mut a, Some(&mut b)).is_ok() && b == IMAGE_FILE_MACHINE_ARM64 } }

pub struct Ergebnis { pub model: String, pub runtime: String, pub ctx: i64, pub speed: f64 }
pub fn install(r: &Root, id: &str, online: bool, links: bool) -> Res<Ergebnis> {
    let man = manifest(); if arm() { return fail("Dieser PC hat einen ARM-Prozessor. Unterstützt wird bisher nur x64 (Intel/AMD)."); } report("Hardware wird geprüft")?; let hw = Hardware::detect();
    let prof = if id.is_empty() { katalog::select(man, &hw) } else { katalog::by_id(man, id) }.ok_or_else(|| Err::Msg(if id.is_empty() { "Dieser PC hat zu wenig Arbeitsspeicher. Nötig sind mindestens 8 GB RAM.".into() } else { format!("Unbekanntes Modell: {id}") }))?;
    for d in ["app", "runtime", "agent", "models", "state", "logs", "cache"] { fs::create_dir_all(r.p(d))?; } proxy::restore(&r.dir); proxy::save(&r.dir); agent::stop(r)?; server::stop(r)?; let (mut why, mut last, mut rt, mut ran): (Vec<String>, String, Option<(&str, String)>, bool) = (vec![], String::new(), None, false); PHASE.store(1, SeqCst);
    for n in katalog::runtimes(&hw) {
        let x = &man["runtimes"][*n]; let dir = r.p("runtime").join(x.s("dir")); match unpack(&dir, "llama-server.exe", x.list("files"), r, online, x.s("title")) { Ok(()) => {} Err(Err::Canceled) => return Err(Err::Canceled), Err(e) => { last = e.to_string(); why.push(format!("{n}: {last}")); continue; } }
        ran = true; let (o, ok) = test(&dir.join("llama-server.exe"), "--list-devices", None); if ok && (*n == "cpu" || o.contains("MiB free")) { rt = Some((n, x.s("dir").into())); break; } why.push(format!("{n}: startet nicht oder findet keine Grafikkarte. {}", o.trim()));
    }
    let Some((rt, rt_dir)) = rt else { return fail(if !ran { format!("Das KI-Programm ließ sich nicht laden.\n{last}") } else { format!("Kein KI-Programm ließ sich starten. Häufigster Grund: Die Firma erlaubt keine Programme aus dem Benutzerordner (AppLocker). Dann muss die IT den Ordner {} freigeben.\n{}", r.dir.display(), why.join("\n")) }) };
    let mut agent_dir = String::new(); ran = false;
    for v in ["standard", "baseline"] {
        let a = &man["agent"][v]; let dir = r.p("agent").join(a.s("dir")); match unpack(&dir, "opencode.exe", std::slice::from_ref(a), r, online, man["agent"].s("title")) { Ok(()) => {} Err(Err::Canceled) => return Err(Err::Canceled), Err(e) => { last = e.to_string(); continue; } }
        ran = true; let (o, ok) = test(&dir.join("opencode.exe"), "--version", Some(&agent::env(r))); if ok { agent_dir = a.s("dir").into(); break; } why.push(format!("OpenCode {v}: {}", o.trim()));
    }
    if agent_dir.is_empty() { return fail(if !ran { format!("Der Coding-Agent ließ sich nicht laden.\n{last}") } else { format!("Der Coding-Agent ließ sich nicht starten.\n{}", why.join("\n")) }); }
    PHASE.store(2, SeqCst); let models = r.p("models"); let prof = resolve(prof, std::slice::from_ref(&models), man, online)?; for f in katalog::files(&prof) { fetch(f, &models, &[], man, online)?; }

    PHASE.store(3, SeqCst); report("Programmdateien werden eingerichtet")?; let ver = man.s("version").to_string(); let (cur, prev, app) = (r.p(r"app\aktuell.txt"), r.version(), r.p("app").join(&ver)); let file = app.join("install.json"); let backup = fs::read_to_string(&file).ok();
    let old = (!prev.is_empty() && prev != ver && r.p("app").join(&prev).join("Kolk.exe").exists()).then(|| prev.clone()); fs::create_dir_all(&app)?;
    for (n, data) in crate::FILES { let t = app.join(n.replace('/', "\\")); fs::create_dir_all(t.parent().unwrap())?; if let Err(e) = fs::write(&t, data) && !t.exists() { return Err(e.into()); } }
    let before = fs::read(r.exe()).ok(); let bare = app.join("Kolk.exe"); if !same(&attached::exe().to_string_lossy(), &bare.to_string_lossy()) { attached::copy_bare(&bare)?; } activate(r, &bare)?;
    let mut info = json!({ "version": ver, "installed": now(), "runtime": rt, "runtimeDir": rt_dir, "agentDir": agent_dir, "profile": prof, "hardware": hw.json(), "notes": why }); save(&file, &info)?; write(&cur, &ver)?; server::forget(r);
    let first = || -> Res<(J, f64)> {
        report("Modell wird zum ersten Mal gestartet")?; let mut s = server::ensure(r)?; report("Geschwindigkeit wird gemessen")?; let mut speed = server::measure(s.i("port"))?;
        if s.b("draft") { // Das Turbo-Modell hilft nicht auf jedem PC. Nur behalten, wenn es wirklich schneller ist.
            server::stop(r)?; server::tune(r, prof.s("id"), false)?; report("Vergleich ohne Turbo-Modell")?; let s2 = server::ensure(r)?; let v2 = server::measure(s2.i("port"))?; if speed > v2 * 1.1 { server::stop(r)?; server::tune(r, prof.s("id"), true)?; s = server::ensure(r)?; } else { speed = v2; s = s2; }
        } Ok((s, speed))
    };
    let (s, speed) = match first() { Ok(x) => x, Err(e) => { // Zurück auf den Stand vorher, damit eine laufende Installation nie kaputtgeht.
        let _ = server::stop(r); match &backup { Some(b) => write(&file, b)?, None => del(&file) } if prev.is_empty() { del(&cur); } else { write(&cur, &prev)?; if let Some(b) = before { let t = r.p(r"cache\Kolk-vorher.exe"); fs::write(&t, b)?; activate(r, &t)?; del(&t); } } return Err(e);
    } };
    info["speed"] = speed.into(); info["ctx"] = s.i("ctx").into(); save(&file, &info)?; if let Some(o) = old { write(&r.p(r"app\vorher.txt"), &o)?; } else if prev != ver { del(&r.p(r"app\vorher.txt")); }
    clean_up(r); let _ = del_dir(&r.p(r"agent-daten\fenster")); for e in fs::read_dir(&r.dir)?.flatten() { let n = e.file_name().to_string_lossy().to_lowercase(); if n.starts_with("kolk") && n.ends_with(".cmd") || n == "kolk.ico" { del(&e.path()); } } // Reste aus Versionen vor 2027.2
    if links { shortcuts(r)?; register(r, &ver)?; } progress("Fertig", 100.0, None)?; Ok(Ergebnis { model: prof.s("title").into(), runtime: rt.into(), ctx: s.i("ctx"), speed })
}
/// Kolk.exe kann gerade laufen. Überschreiben geht dann nicht, umbenennen schon.
fn activate(r: &Root, from: &Path) -> Res<()> {
    for e in fs::read_dir(&r.dir)?.flatten() { if e.file_name().to_string_lossy().starts_with("Kolk.exe.alt") { del(&e.path()); } }
    let exe = r.exe(); if exe.exists() { if fs::read(&exe)? == fs::read(from)? { return Ok(()); } fs::rename(&exe, r.p(&format!("Kolk.exe.alt{}", SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis())))?; } fs::copy(from, exe)?; Ok(())
}
fn clean_up(r: &Root) {
    let mut keep = HashSet::new(); let mut add = |p: PathBuf| { keep.insert(p.to_string_lossy().to_lowercase()); };
    for v in [r.version(), r.before()] { if v.is_empty() { continue; } let Some(i) = load(&r.p("app").join(&v).join("install.json")) else { continue }; add(r.p("app").join(&v)); add(r.p("runtime").join(i.s("runtimeDir"))); add(r.p("agent").join(i.s("agentDir"))); for f in katalog::files(&i["profile"]) { add(r.p("models").join(f.s("name"))); add(r.p("models").join(format!("{}.ok", f.s("name")))); } }
    for d in ["runtime", "agent", "models", "app"] { for e in fs::read_dir(r.p(d)).into_iter().flatten().flatten() { let p = e.path(); let s = p.to_string_lossy().to_lowercase(); if keep.contains(&s) || s.ends_with(".part") || s.ends_with(".txt") { continue; } if p.is_dir() { let _ = del_dir(&p); } else { del(&p); } } }
}
fn menu() -> PathBuf { known(&FOLDERID_Programs).join("Kolk") } fn desk() -> PathBuf { known(&FOLDERID_Desktop) }
fn shortcuts(r: &Root) -> Res<()> {
    let (menu, desk) = (menu(), desk()); fs::create_dir_all(&menu)?; for n in ["Kolk Chat", "Kolk Code"] { for d in [&menu, &desk] { del(&d.join(format!("{n}.lnk"))); } } // Ältere Versionen hatten eigene Symbole für Chat und Code.
    unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); for (n, arg, d) in [("Kolk", "", &menu), ("Kolk", "", &desk), ("Kolk Code im Terminal", "terminal", &menu)] {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?; let exe = HSTRING::from(r.exe().as_os_str()); l.SetPath(&exe)?; l.SetArguments(&HSTRING::from(arg))?; l.SetWorkingDirectory(&HSTRING::from(r.dir.as_os_str()))?; l.SetIconLocation(&exe, 0)?; l.cast::<IPersistFile>()?.Save(&HSTRING::from(d.join(format!("{n}.lnk")).as_os_str()), true)?;
    } } Ok(())
}
fn size(d: &Path) -> u64 { fs::read_dir(d).into_iter().flatten().flatten().map(|e| match e.metadata() { Ok(m) if m.is_dir() => size(&e.path()), Ok(m) => m.len(), _ => 0 }).sum() }
/// Eintrag unter Windows-Einstellungen > Apps, nur für diesen Benutzer.
fn register(r: &Root, ver: &str) -> Res<()> {
    let k = Key::create(HKEY_CURRENT_USER, APPKEY)?; let exe = r.exe().to_string_lossy().to_string();
    for (n, v) in [("DisplayName", "Kolk"), ("DisplayVersion", ver), ("Publisher", "MouseWerk"), ("DisplayIcon", &exe), ("InstallLocation", &r.dir.to_string_lossy()), ("URLInfoAbout", &format!("https://github.com/{}", manifest().s("repo"))), ("UninstallString", &format!("\"{exe}\" deinstallieren")), ("QuietUninstallString", &format!("\"{exe}\" deinstallieren /S"))] { k.set(n, v); }
    k.set_num("NoModify", 1); k.set_num("NoRepair", 1); k.set_num("EstimatedSize", (size(&r.dir) >> 10).min(i32::MAX as u64) as u32); Ok(())
}
fn processes(name: &str) -> Vec<u32> { let mut out = vec![]; unsafe { let Ok(h) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out }; let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() }; let mut more = Process32FirstW(h, &mut e).is_ok(); while more { let n = String::from_utf16_lossy(&e.szExeFile); if n.trim_end_matches('\0').split('\0').next().unwrap_or("").eq_ignore_ascii_case(name) { out.push(e.th32ProcessID); } more = Process32NextW(h, &mut e).is_ok(); } let _ = CloseHandle(h); } out }
/// Läuft aus einer Kopie im Temp-Ordner, denn ein laufendes Programm kann sich nicht selbst löschen.
pub fn uninstall(r: &Root) -> Res<()> {
    if r.version().is_empty() { return fail(format!("In diesem Ordner ist Kolk nicht installiert: {}", r.dir.display())); } agent::stop(r)?; server::stop(r)?; for id in processes("Kolk.exe") { if id != std::process::id() { lokal::stop(lokal::ours(r, id as i64, "Kolk"))?; } }
    if Key::open(HKEY_CURRENT_USER, APPKEY, false).is_some_and(|k| same(&k.text("InstallLocation"), &r.dir.to_string_lossy())) { unsafe { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(APPKEY)); } let _ = del_dir(&menu()); for n in ["Kolk", "Kolk Chat", "Kolk Code"] { del(&desk().join(format!("{n}.lnk"))); } }
    for i in 1.. { match del_dir(&r.dir) { Ok(()) => break, Err(e) if i >= 15 => return Err(e), _ => std::thread::sleep(Duration::from_millis(700)) } } Ok(())
}
/// Vor 1.0 trugen die Versionen das Jahr vorne (2027.5.0). Sie gelten alle als älter.
pub fn newer(a: &str, b: &str) -> bool { let v = |s: &str| { let v = s.split('.').map(|x| x.parse().unwrap_or(0)).collect::<Vec<u64>>(); (v[0] < 2000, v) }; v(a) > v(b) }
/// Lädt das neue Setup und prüft es. Gibt den Pfad zurück oder nichts, wenn alles aktuell ist.
pub fn update(r: &Root) -> Res<Option<PathBuf>> {
    let m = load(&r.app().join("manifest.json")).ok_or(Err::Msg("Die Installation ist beschädigt. Bitte das Setup noch einmal ausführen.".into()))?; let (dir, url) = (r.p(r"cache\update"), format!("https://github.com/{}/releases/latest/download/", m.s("repo"))); del_dir(&dir)?; fs::create_dir_all(&dir)?; proxy::restore(&r.dir); report("Suche nach Updates")?;
    let (mf, sums, exe) = (dir.join("manifest.json"), dir.join("Pruefsummen.txt"), dir.join("Kolk-Setup.exe")); get(&format!("{url}manifest.json"), &mf, 0, "Versionsliste")?; if !newer(load(&mf).ok_or(Err::Msg("Die Versionsliste ist nicht lesbar. Vielleicht sperrt die Firma GitHub.".into()))?.s("version"), m.s("version")) { return Ok(None); }
    get(&format!("{url}Pruefsummen.txt"), &sums, 0, "Prüfsummen")?; get(&format!("{url}Kolk-Setup.exe"), &exe, 0, "Neue Version")?; let have = sha(&exe)?;
    if !fs::read_to_string(&sums)?.lines().any(|l| { let mut w = l.split_whitespace(); w.next() == Some(&have) && w.next().map(|n| n.trim_start_matches('*')) == Some("Kolk-Setup.exe") }) { return fail("Das Update ist beschädigt angekommen. Bitte später noch einmal versuchen."); } Ok(Some(exe))
}
pub fn can_go_back(r: &Root) -> bool { let v = r.before(); !v.is_empty() && r.p("app").join(v).join("Kolk.exe").exists() }
pub fn go_back(r: &Root) -> Res<()> { agent::stop(r)?; server::stop(r)?; let (v, c) = (r.before(), r.version()); activate(r, &r.p("app").join(&v).join("Kolk.exe"))?; write(&r.p(r"app\aktuell.txt"), &v)?; write(&r.p(r"app\vorher.txt"), &c)?; if let Some(k) = Key::open(HKEY_CURRENT_USER, APPKEY, true) && same(&k.text("InstallLocation"), &r.dir.to_string_lossy()) { k.set("DisplayVersion", &v); } Ok(()) }
pub fn retune(r: &Root) -> Res<()> { agent::stop(r)?; server::stop(r)?; server::forget(r); let s = server::ensure(r)?; report("Geschwindigkeit wird gemessen")?; let mut i = r.install()?; i["speed"] = server::measure(s.i("port"))?.into(); i["ctx"] = s.i("ctx").into(); save(&r.app().join("install.json"), &i) }
fn fat32(dir: &Path) -> bool { let v = volume(dir); let mut b = [0u16; 32]; !v.starts_with(r"\\") && unsafe { GetVolumeInformationW(&HSTRING::from(v), None, None, None, None, Some(&mut b)) }.is_ok() && String::from_utf16_lossy(&b).trim_end_matches('\0') == "FAT32" }
/// Offline-Paket für einen anderen PC: diese Setup-Datei, alle Programme und das gewählte Modell.
pub fn package(target: &Path, prof: &J, r: &Root) -> Res<()> {
    let (man, rt, md, have) = (manifest(), target.join(r"payload\runtime"), target.join(r"payload\models"), [r.p("models")]); fs::create_dir_all(&rt)?; fs::create_dir_all(&md)?; PHASE.store(1, SeqCst); attached::copy_bare(&target.join("Kolk-Setup.exe"))?; for f in katalog::programs(man) { fetch(f, &rt, &[], man, true)?; }
    PHASE.store(2, SeqCst); let prof = resolve(prof, &[md.clone(), have[0].clone()], man, true)?; let fat = fat32(target); // FAT32 kann keine Dateien ab 4 GB.
    for f in katalog::files(&prof) { if fat && f.n("size") >= 4294967296.0 { let tmp = std::env::temp_dir().join("Kolk-Paket"); split(&fetch(f, &tmp, &have, man, true)?, f, &md, man.i("partSize") as u64)?; del_dir(&tmp)?; } else { fetch(f, &md, &have, man, true)?; } } Ok(())
}
