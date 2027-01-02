"""Sucht neue Versionen von llama.cpp und OpenCode, trägt sie in manifest.json ein und meldet neue Modelle."""
import datetime, json, os, re, sys, urllib.request

def get(url):
    h = {"User-Agent": "kolk"}
    if url.startswith("https://api.github.com/") and os.environ.get("GH_TOKEN"):
        h["Authorization"] = "Bearer " + os.environ["GH_TOKEN"]
    with urllib.request.urlopen(urllib.request.Request(url, headers=h), timeout=60) as r:
        return r.read()

def assets(repo, tag):
    d = json.loads(get(f"https://api.github.com/repos/{repo}/releases/{tag}"))
    return d, {a["name"]: a for a in d["assets"]}

def entry(a):
    if not (a.get("digest") or "").startswith("sha256:"):
        sys.exit("Keine Prüfsumme für " + a["name"])
    return {"name": a["name"], "size": a["size"], "sha256": a["digest"][7:], "url": a["browser_download_url"]}

m = json.load(open("manifest.json", encoding="utf8"))
notes, todo = [], ""
rel, files = assets("ggml-org/llama.cpp", "latest")
build = get(files["nightly-tag.txt"]["browser_download_url"]).decode().strip()
if not re.fullmatch(r"b\d+", build):
    sys.exit("Unerwarteter Build-Name: " + build)
if build not in m["runtimes"]["cpu"]["dir"]:
    _, f = assets("ggml-org/llama.cpp", "tags/" + build)
    cuda = max((n for n in f if re.fullmatch(rf"llama-{build}-bin-win-cuda-[\d.]+-x64\.zip", n)), key=lambda n: float(re.search(r"cuda-([\d.]+)-", n)[1]))
    v = re.search(r"cuda-([\d.]+)-", cuda)[1]
    for k, names in {"cuda": [cuda, f"cudart-llama-bin-win-cuda-{v}-x64.zip"], "vulkan": [f"llama-{build}-bin-win-vulkan-x64.zip"], "cpu": [f"llama-{build}-bin-win-cpu-x64.zip"]}.items():
        r = m["runtimes"][k]
        r["dir"], r["files"] = f"llama-{build}-{k}", [entry(f[n]) for n in names]
        r["title"] = re.sub(r"llama\.cpp \S+", "llama.cpp " + rel["tag_name"].lstrip("v"), r["title"])
    notes.append(f"llama.cpp {rel['tag_name']} ({build})")
rel, f = assets("anomalyco/opencode", "latest")
ver = rel["tag_name"].lstrip("v")
if ver != m["agent"]["version"]:
    m["agent"].update(version=ver, title="OpenCode " + ver)
    for k, n, d in (("standard", "opencode-windows-x64.zip", ""), ("baseline", "opencode-windows-x64-baseline.zip", "-baseline")):
        m["agent"][k] = {"dir": f"opencode-{ver}{d}", **entry(f[n])}
    notes.append("OpenCode " + ver)
    if ver != m["desktop"]["version"]:
        todo = f"**Von Hand:** OpenCode Desktop steht noch auf {m['desktop']['version']}. In manifest.json Datei, Prüfsumme und `ab` (Beginn des zstd-Archivs in der Setup-Datei) auf {ver} setzen, den Browser ebenso, dann `node tests/desktop.mjs` laufen lassen.\n\n"
new = []
since = (datetime.date.today() - datetime.timedelta(days=45)).isoformat()
for org in ("Qwen", "meta-models", "mistralai", "google", "openai", "openbmb", "nvidia"):
    for x in json.loads(get(f"https://huggingface.co/api/models?author={org}&sort=createdAt&direction=-1&limit=20")):
        if x.get("createdAt", "") > since and x.get("pipeline_tag") in ("text-generation", "image-text-to-text"):
            new.append(f"- {x['createdAt'][:10]} https://huggingface.co/{x['id']}")
if notes:
    x, y, z = m["version"].split(".")
    m["version"] = f"{x}.{y}.{int(z) + 1}"
    m["neu"] = [{"titel": "Neue Programmversionen", "text": ", ".join(notes) + "."}]
    open("manifest.json", "w", encoding="utf8", newline="\n").write(json.dumps(m, ensure_ascii=False, indent=2) + "\n")
body = ("Neue Programmversionen: " + ", ".join(notes) + "\n\n" if notes else "") + todo + "Neue Modelle der letzten 45 Tage zur Prüfung:\n" + "\n".join(new)
open("bericht.md", "w", encoding="utf8").write(body)
print(body)
if os.environ.get("GITHUB_OUTPUT"):
    open(os.environ["GITHUB_OUTPUT"], "a").write(f"neu={'ja' if notes else 'nein'}\nversion={m['version']}\n")
