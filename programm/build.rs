// Packt manifest.json, Lizenzen, Oberfläche und OpenCode-Erweiterungen in die EXE und setzt Symbol und Version.
use std::{env, fs, path::{Path, PathBuf}};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut list: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    list.sort();
    for p in list { if p.is_dir() { walk(&p, out) } else { out.push(p) } }
}

fn main() {
    let here = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()); let repo = here.parent().unwrap().to_path_buf();
    let mut files: Vec<PathBuf> = ["manifest.json", "LICENSE", "LIZENZEN.md"].iter().map(|n| repo.join(n)).collect(); walk(&repo.join("opencode"), &mut files); files.push(here.join("RUST-LIZENZEN.txt"));
    let mut code = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for f in &files { code += &format!("    ({:?}, include_bytes!({:?})),\n", f.strip_prefix(&repo).unwrap().strip_prefix("programm").unwrap_or(f.strip_prefix(&repo).unwrap()).to_str().unwrap().replace('\\', "/"), f.to_str().unwrap()); }
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("dateien.rs"), code + "];\n").unwrap();
    for p in ["../manifest.json", "../LICENSE", "../LIZENZEN.md", "../opencode", "app.manifest", "kolk.ico", "RUST-LIZENZEN.txt", "build.rs"] { println!("cargo:rerun-if-changed={p}"); }
    let man = fs::read_to_string(repo.join("manifest.json")).unwrap(); let ver = man.split("\"version\"").nth(1).unwrap().split('"').nth(1).unwrap().to_string();
    let n: Vec<u64> = ver.split('.').map(|x| x.parse().unwrap()).collect(); let num = n[0] << 48 | n[1] << 32 | n[2] << 16;
    let mut r = winresource::WindowsResource::new(); r.set_icon("kolk.ico").set_manifest_file("app.manifest").set_language(0x0407);
    for (k, v) in [("ProductName", "Kolk"), ("FileDescription", "Kolk"), ("CompanyName", "MouseWerk"), ("LegalCopyright", "MouseWerk, MIT-Lizenz"), ("FileVersion", &ver), ("ProductVersion", &ver)] { r.set(k, v); }
    r.set_version_info(winresource::VersionInfo::FILEVERSION, num).set_version_info(winresource::VersionInfo::PRODUCTVERSION, num); r.compile().unwrap();
}
