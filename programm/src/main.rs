//! Kolk.exe ist Setup und Programm in einem. Liegt sie in einer Installation, öffnet sich Kolk, sonst das Setup.
#![windows_subsystem = "windows"]
use kolk::{dienst::*, einrichten, fenster, kern::*, laden::*, netz};

use windows::Win32::UI::WindowsAndMessaging::*;

fn go(args: &[String], cmd: &str, still: bool) -> Res<()> {
    let flag = |n: &str| args.iter().any(|x| x.eq_ignore_ascii_case(n)); let opt = |n: &str| args.iter().position(|x| x.eq_ignore_ascii_case(n)).and_then(|i| args.get(i + 1)).cloned().unwrap_or_default();
    let here = attached::exe().parent().unwrap(); let installed = !read_trim(&here.join(r"app\aktuell.txt")).is_empty(); let dir = opt("-Root"); let dir_empty = dir.is_empty(); let root = Root::new(&if !dir.is_empty() { dir.into() } else if installed { here.to_path_buf() } else { Root::standard() }); let dir_given = !dir_empty; proxy::set(&opt("-Proxy"))?;
    match cmd {
        "serve" => { server::supervise(&root); return Ok(()); }
        // Internet für Chat (mcp) und Kolk Code (web suchen|lesen <Text> <Länge> <ab>)
        "mcp" => { proxy::restore(&root.dir); let ctx = root.state().map(|s| s.i("ctx")).unwrap_or(32768); return netz::mcp((ctx as usize * 6 / 10).clamp(6000, 40000)); }
        "web" => {
            proxy::restore(&root.dir); let (a, n) = (args.get(2).cloned().unwrap_or_default(), |i: usize, d: usize| args.get(i).and_then(|x| x.parse().ok()).unwrap_or(d)); let t = if args.get(1).is_some_and(|x| x == "suchen") { netz::suchen(&a) } else { netz::lesen(&a, true) };
            use std::io::Write; return match t { Ok(t) => { std::io::stdout().write_all(netz::teil(&t, n(4, 0), n(3, 20000)).as_bytes())?; Ok(()) } Err(e) => { let _ = std::io::stderr().write_all(e.to_string().as_bytes()); Err(e) } };
        }
        "stop" => { agent::stop(&root)?; return server::stop(&root); }
        "deinstallieren" => {
            if !still && !box_(&format!("Gelöscht wird der ganze Ordner {} samt Modellen und Chatverläufen. Deine Projektordner bleiben.\n\nKolk wirklich entfernen?", root.dir.display()), "Kolk entfernen", MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) { return Ok(()); }
            let tmp = std::env::temp_dir(); let copy = tmp.join("Kolk-Entfernen.exe"); attached::copy_bare(&copy)?; let mut a: Vec<String> = vec!["entfernen".into(), "-Root".into(), root.dir.to_string_lossy().into()]; if still { a.push("/S".into()); } start(&copy, &a, Some(&tmp), true, None)?; return Ok(());
        }
        "entfernen" => {
            let r = einrichten::uninstall(&root); if r.is_ok() && !still { box_("Kolk ist entfernt.", "Kolk", MB_OK | MB_ICONINFORMATION); }
            // Die Kopie im Temp-Ordner räumt sich kurz nach dem Ende selbst weg.
            use std::os::windows::process::CommandExt; let _ = std::process::Command::new(system32("cmd.exe")).raw_arg(format!("/c ping -n 3 127.0.0.1 >nul & del \"{}\"", attached::exe().display())).creation_flags(0x0800_0000).spawn(); return r;
        }
        _ => {}
    }
    if still {
        let log_file = std::env::temp_dir().join("Kolk-Setup.log"); del(&log_file); WORK.lock().unwrap().log = Some(log_file); if flag("-OhneDesktop") { wunsch::set(&root, "", "desktop", &J::Bool(false))?; } let r = einrichten::install(&root, &opt("-Modell"), !flag("-Offline"), !flag("-OhneVerknuepfungen"))?;
        log(&format!("Fertig: {}\r\n  Kontext {} Token, {} Token/s, Laufzeit {}\r\n  Ordner: {}", r.model, r.ctx, r.speed, r.runtime, root.dir.display())); return Ok(());
    }
    let mode = if cmd == "aktualisieren" { fenster::Modus::Update } else if installed || root.installed() && dir_given { fenster::Modus::Verwalten } else { fenster::Modus::Setup };
    if mode == fenster::Modus::Verwalten && cmd != "terminal" && !flag("-Browser") && fenster::activate(&root, cmd) { return Ok(()); }
    fenster::open(mode, root, cmd, flag("-Offline"), !flag("-OhneVerknuepfungen"), flag("-Browser"))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); let cmd = args.first().filter(|a| !a.starts_with(['-', '/'])).map(|a| a.to_lowercase()).unwrap_or_default(); let still = args.iter().any(|x| x.eq_ignore_ascii_case("/S")); let quiet = still || ["serve", "stop", "mcp", "web"].contains(&cmd.as_str());
    let show = !quiet; std::panic::set_hook(Box::new(move |p| { append(&std::env::temp_dir().join("Kolk-Fehler.log"), &format!("{} {p}\r\n", now())); if show { box_(&format!("Kolk ist auf einen Fehler gestoßen und wird beendet.\n\n{p}"), "Kolk", MB_OK | MB_ICONERROR); } }));
    if let Err(e) = go(&args, &cmd, still) { if still { log(&format!("Fehler: {e}")); } else if !quiet { box_(&e.to_string(), "Kolk", MB_OK | MB_ICONERROR); } std::process::exit(1); }
}
