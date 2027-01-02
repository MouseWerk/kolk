//! Kleiner Vermittler auf diesem PC: Die eingebauten Browser sprechen ohne Anmeldung mit ihm, er meldet sich beim Firmen-Proxy an.
//! Nötig ist er nur bei einem Proxy mit Name und Passwort. Der Browser in OpenCode Desktop bricht so eine Anmeldung sonst ab.
use crate::{kern::*, laden::proxy};
use schannel::{cert_context::CertContext, cert_store::{CertAdd, Memory}, schannel_cred::{Direction, SchannelCred}, tls_stream::{Builder, TlsStream}};
use std::{io::{self, ErrorKind, Read, Write}, net::{Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs}, os::windows::io::AsRawSocket, sync::OnceLock, time::Duration};
use windows::Win32::{NetworkManagement::IpHelper::*, Networking::WinSock::*, System::{RemoteDesktop::ProcessIdToSessionId, Threading::GetCurrentProcessId}};

static PORT: OnceLock<u16> = OnceLock::new();
/// Startet den Vermittler beim ersten Aufruf und nennt seinen Port. Der Proxy wird bei jeder Verbindung neu gelesen. `ca` ist nur für Tests.
pub fn port(ca: Option<CertContext>) -> Option<u16> {
    if let Some(p) = PORT.get() { return Some(*p); } let l = TcpListener::bind("127.0.0.1:0").ok()?; let p = l.local_addr().ok()?.port(); if PORT.set(p).is_err() { return PORT.get().copied(); }
    std::thread::spawn(move || for c in l.incoming().flatten() { let ca = ca.clone(); let _ = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || { if eigen(&c, p) { let _ = bediene(c, ca); } }); }); Some(p)
}
/// Nur Programme aus derselben Windows-Sitzung. Andere Benutzer dieses PCs sollen nicht mit fremder Anmeldung ins Internet.
fn eigen(c: &TcpStream, hier: u16) -> bool {
    let Ok(SocketAddr::V4(a)) = c.peer_addr() else { return false }; let sitzung = |pid: u32| { let mut s = 0; unsafe { ProcessIdToSessionId(pid, &mut s) }.is_ok().then_some(s) }; let mut n = 0u32;
    for _ in 0..5 {
        let mut b = vec![0u32; n as usize / 4 + 1024]; n = b.len() as u32 * 4; if unsafe { GetExtendedTcpTable(Some(b.as_mut_ptr() as _), &mut n, false, AF_INET.0 as u32, TCP_TABLE_OWNER_PID_CONNECTIONS, 0) } != 0 { continue; }
        // Aufbau: Anzahl, dann je Zeile Zustand, eigene Adresse, eigener Port, fremde Adresse, fremder Port, Prozess.
        let pid = b[1..].chunks_exact(6).take(b[0] as usize).find(|z| u16::from_be(z[2] as u16) == a.port() && u16::from_be(z[4] as u16) == hier).map(|z| z[5]); return pid.and_then(sitzung).is_some_and(|s| sitzung(unsafe { GetCurrentProcessId() }) == Some(s));
    }
    false
}

enum Leitung { Offen(TcpStream), Tls(Box<TlsStream<TcpStream>>) }
impl Leitung { fn tcp(&self) -> &TcpStream { match self { Leitung::Offen(s) => s, Leitung::Tls(s) => s.get_ref() } } }
impl Read for Leitung { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { match self { Leitung::Offen(s) => s.read(b), Leitung::Tls(s) => s.read(b) } } }
impl Write for Leitung { fn write(&mut self, b: &[u8]) -> io::Result<usize> { match self { Leitung::Offen(s) => s.write(b), Leitung::Tls(s) => s.write(b) } } fn flush(&mut self) -> io::Result<()> { match self { Leitung::Offen(s) => s.flush(), Leitung::Tls(s) => s.flush() } } }

pub struct Ziel { pub art: String, pub host: String, pub port: u16, pub name: String, pub passwort: String }
/// Zerlegt http://name:passwort@host:port. In Name und Passwort stehen Sonderzeichen als %40 und so weiter.
pub fn zerlege(p: &str) -> Option<Ziel> {
    let (art, rest) = p.split_once("://")?; let art = art.to_lowercase(); let (wer, wo) = rest.trim_end_matches('/').rsplit_once('@').unwrap_or(("", rest.trim_end_matches('/'))); let (name, passwort) = wer.split_once(':').unwrap_or((wer, ""));
    let fest = match art.as_str() { "http" => 80, "https" => 443, _ => 1080 }; let (host, port) = match wo.rsplit_once(':') { Some((h, p)) if !p.contains(']') => (h, p.parse().ok()?), _ => (wo, fest) };
    Some(Ziel { art, host: host.trim_matches(['[', ']']).into(), port, name: klar(name), passwort: klar(passwort) })
}
fn klar(s: &str) -> String { let b = s.as_bytes(); let (mut o, mut i) = (vec![], 0); while i < b.len() { if b[i] == b'%' && let Some(x) = s.get(i + 1..i + 3).and_then(|x| u8::from_str_radix(x, 16).ok()) { o.push(x); i += 3; } else { o.push(b[i]); i += 1; } } String::from_utf8_lossy(&o).into_owned() }

fn bediene(mut c: TcpStream, ca: Option<CertContext>) -> io::Result<()> {
    c.set_read_timeout(Some(Duration::from_secs(30)))?; let (mut kopf, mut b) = (vec![], [0u8; 4096]);
    let ende = loop { if let Some(i) = kopf.windows(4).position(|w| w == b"\r\n\r\n") { break i + 4; } let n = c.read(&mut b)?; if n == 0 || kopf.len() > 128 * 1024 { return Ok(()); } kopf.extend_from_slice(&b[..n]); };
    let rest = kopf.split_off(ende); let kopf = String::from_utf8_lossy(&kopf).into_owned(); let Some(z) = zerlege(&proxy::own()) else { return absage(&mut c, "In Kolk ist kein Proxy eingetragen.") };
    let mut o = match verbinde(&z, ca) { Ok(o) => o, Err(e) => { log(&format!("Vermittler: {}:{} {e}", z.host, z.port)); return absage(&mut c, "Kolk erreicht den Firmen-Proxy nicht."); } };
    let mut erste = kopf.lines().next().unwrap_or("").split(' '); let (wie, was) = (erste.next().unwrap_or(""), erste.next().unwrap_or("")); let tunnel = wie == "CONNECT"; let socks = z.art.starts_with("socks");
    if socks {
        let (ort, fest) = if tunnel { (was, 443) } else { (was.split_once("://").map_or(was, |x| x.1).split(['/', '?']).next().unwrap_or(""), 80) }; let (h, p) = match ort.rsplit_once(':') { Some((h, p)) if !p.contains(']') => (h, p.parse().unwrap_or(fest)), _ => (ort, fest) };
        if let Err(e) = socks5(&mut o, &z, h.trim_matches(['[', ']']), p) { log(&format!("Vermittler: {e}")); return absage(&mut c, "Der SOCKS-Proxy lehnt die Verbindung ab."); } if tunnel { c.write_all(b"HTTP/1.1 200 OK\r\n\r\n")?; }
    }
    if !(socks && tunnel) { o.write_all(umbau(&kopf, tunnel, if socks { None } else { Some(&z) }).as_bytes())?; } o.write_all(&rest)?; o.flush()?; pumpe(c, o)
}
fn absage(c: &mut TcpStream, t: &str) -> io::Result<()> { c.write_all(format!("HTTP/1.1 502 Bad Gateway\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{t}", t.len()).as_bytes()) }
/// Setzt die Anmeldung ein. Ohne Tunnel gilt sie nur für eine Anfrage, deshalb endet die Verbindung danach. Bei SOCKS wird aus der ganzen Adresse der Pfad.
pub fn umbau(kopf: &str, tunnel: bool, z: Option<&Ziel>) -> String {
    let mut l = kopf.trim_end().split("\r\n"); let mut erste = l.next().unwrap_or("").to_string();
    if z.is_none() { let t: Vec<&str> = erste.splitn(3, ' ').collect(); if let [a, u, v] = t[..] { let r = u.split_once("://").map_or(u, |x| x.1); erste = format!("{a} {} {v}", match r.find(['/', '?']) { Some(i) if r[i..].starts_with('/') => r[i..].to_string(), Some(i) => format!("/{}", &r[i..]), None => "/".into() }); } }
    let mut o = erste; for x in l { let n = x.split(':').next().unwrap_or("").to_lowercase(); if n == "proxy-authorization" || n == "proxy-connection" || (!tunnel && n == "connection") { continue; } o += "\r\n"; o += x; }
    if let Some(z) = z { o += &format!("\r\nProxy-Authorization: Basic {}", crate::dienst::lokal::base64(format!("{}:{}", z.name, z.passwort).as_bytes())); } if !tunnel { o += "\r\nConnection: close"; } o + "\r\n\r\n"
}
fn verbinde(z: &Ziel, ca: Option<CertContext>) -> io::Result<Leitung> {
    let mut f = io::Error::new(ErrorKind::NotFound, "Adresse nicht gefunden"); let mut s = None; for a in (z.host.as_str(), z.port).to_socket_addrs()? { match TcpStream::connect_timeout(&a, Duration::from_secs(10)) { Ok(x) => { s = Some(x); break; } Err(e) => f = e } } let Some(s) = s else { return Err(f) };
    let _ = s.set_nodelay(true); s.set_read_timeout(Some(Duration::from_secs(30)))?; if z.art != "https" { return Ok(Leitung::Offen(s)); }
    // Das Zertifikat des Proxys prüft Windows, Firmen-Zertifikate gelten also mit.
    let mut b = Builder::new(); b.domain(&z.host); if let Some(c) = ca { let mut m = Memory::new()?.into_store(); m.add_cert(&c, CertAdd::Always)?; b.cert_store(m); }
    b.connect(SchannelCred::builder().acquire(Direction::Outbound)?, s).map(|t| Leitung::Tls(Box::new(t))).map_err(|e| io::Error::other(format!("{e:?}")))
}
fn socks5(o: &mut Leitung, z: &Ziel, host: &str, port: u16) -> io::Result<()> {
    let nein = |t: &str| Err(io::Error::other(t.to_string())); if [z.name.len(), z.passwort.len(), host.len()].iter().any(|n| *n > 255) || host.is_empty() { return nein("Angabe zu lang oder leer"); } let mut b = [0u8; 256];
    o.write_all(&[5, 2, 0, 2])?; o.read_exact(&mut b[..2])?;
    match b[1] { 0 => {} 2 => { let mut a = vec![1, z.name.len() as u8]; a.extend(z.name.as_bytes()); a.push(z.passwort.len() as u8); a.extend(z.passwort.as_bytes()); o.write_all(&a)?; o.read_exact(&mut b[..2])?; if b[1] != 0 { return nein("Anmeldung am SOCKS-Proxy abgelehnt"); } } _ => return nein("SOCKS-Proxy verlangt eine andere Anmeldung") }
    let mut a = vec![5, 1, 0]; match host.parse::<std::net::IpAddr>() { Ok(std::net::IpAddr::V4(i)) => { a.push(1); a.extend(i.octets()); } Ok(std::net::IpAddr::V6(i)) => { a.push(4); a.extend(i.octets()); } _ => { a.extend([3, host.len() as u8]); a.extend(host.as_bytes()); } } a.extend(port.to_be_bytes()); o.write_all(&a)?;
    o.read_exact(&mut b[..4])?; if b[1] != 0 { return nein(&format!("SOCKS-Fehler {}", b[1])); } let n = match b[3] { 1 => 4, 4 => 16, _ => { o.read_exact(&mut b[..1])?; b[0] as usize } }; o.read_exact(&mut b[..n])?; o.read_exact(&mut b[..2])
}
fn warte(s: &[(&TcpStream, bool)], ms: i32) -> bool { let mut p: Vec<WSAPOLLFD> = s.iter().map(|(s, w)| WSAPOLLFD { fd: SOCKET(s.as_raw_socket() as usize), events: if *w { POLLWRNORM } else { POLLRDNORM }, revents: WSAPOLL_EVENT_FLAGS(0) }).collect(); unsafe { WSAPoll(p.as_mut_ptr(), p.len() as u32, ms) > 0 } }
fn schreibe<W: Write>(w: &mut W, tcp: impl Fn(&W) -> &TcpStream, mut b: &[u8]) -> io::Result<()> { while !b.is_empty() { match w.write(b) { Ok(0) => return Err(ErrorKind::WriteZero.into()), Ok(n) => b = &b[n..], Err(e) if e.kind() == ErrorKind::WouldBlock => if !warte(&[(tcp(w), true)], 120_000) { return Err(ErrorKind::TimedOut.into()); }, Err(e) => return Err(e) } } loop { match w.flush() { Err(e) if e.kind() == ErrorKind::WouldBlock => if !warte(&[(tcp(w), true)], 120_000) { return Err(ErrorKind::TimedOut.into()); }, x => return x } } }
/// Reicht Daten in beide Richtungen weiter, bis der Proxy auflegt oder eine halbe Stunde nichts kommt.
fn pumpe(mut c: TcpStream, mut o: Leitung) -> io::Result<()> {
    c.set_nonblocking(true)?; o.tcp().set_nonblocking(true)?; let _ = c.set_nodelay(true); let (mut b, mut offen) = (vec![0u8; 32 * 1024], true);
    loop {
        let mut tat = false;
        match o.read(&mut b) { Ok(0) => { let _ = c.shutdown(Shutdown::Write); return Ok(()); } Ok(n) => { schreibe(&mut c, |c| c, &b[..n])?; tat = true; } Err(e) if e.kind() == ErrorKind::WouldBlock => {} Err(e) => return Err(e) }
        if offen { match c.read(&mut b) { Ok(0) => { offen = false; if let Leitung::Offen(s) = &o { let _ = s.shutdown(Shutdown::Write); } else { return Ok(()); } } Ok(n) => { schreibe(&mut o, |o| o.tcp(), &b[..n])?; tat = true; } Err(e) if e.kind() == ErrorKind::WouldBlock => {} Err(e) => return Err(e) } }
        if !tat { let mut l = vec![(o.tcp(), false)]; if offen { l.push((&c, false)); } if !warte(&l, 1_800_000) { return Ok(()); } }
    }
}
