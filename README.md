<p align="center"><img src="docs/kolk.svg" width="96" alt=""></p>
<h1 align="center">Kolk</h1>
<p align="center"><b>KI-Chat und Coding-Agent mit einem Modell, das auf deinem Windows-PC läuft.</b><br>Ohne Konto, ohne Admin-Rechte, auf Wunsch ganz ohne Internet.</p>
<p align="center">
<a href="https://github.com/MouseWerk/kolk/releases/latest"><img src="https://img.shields.io/github/v/release/MouseWerk/kolk?label=Version&color=00406e" alt="Aktuelle Version"></a>
<a href="https://github.com/MouseWerk/kolk/actions/workflows/pruefen.yml"><img src="https://img.shields.io/github/actions/workflow/status/MouseWerk/kolk/pruefen.yml?branch=main&label=Tests&color=00406e" alt="Teststatus"></a>
<img src="https://img.shields.io/badge/Windows-10%20und%2011-00406e" alt="Windows 10 und 11">
</p>

![Kolk erkennt den PC und schlägt ein Modell vor](docs/assistent.png)

## Was du bekommst

- **Chat:** Fragen stellen und Texte schreiben, in einem eigenen Fenster, mit dem Modell auf deinem PC.
- **Code:** ein Coding-Agent ähnlich wie Claude Code. Er arbeitet direkt in deinem Projektordner, ändert Dateien, führt Befehle aus und kann mit Git umgehen. Vor jeder Änderung fragt er, solange du nichts anderes einstellst. Er läuft in [OpenCode Desktop](https://github.com/anomalyco/opencode), das Kolk mitinstalliert und mit deinem Modell verbindet.
- **Browser und Vorschau:** Der Agent öffnet Webseiten und deine eigene App, klickt und liest mit. Neben dem Chat siehst du Webseiten, Bilder, PDF, Code und Office-Dateien.
- **Automatische Einstellung:** Kolk erkennt Grafikkarte und Speicher, wählt das passende Modell und stellt die Kontextgröße so ein, dass der Speicher reicht.

![Kolk mit Seitenleiste, rechts der Chat](docs/chat.png)

![OpenCode Desktop mit dem lokalen Modell, rechts der Browser](docs/code.png)

Kolk ist ein normales Windows-Programm in einer einzigen Datei, geschrieben in Rust. Das Fenster nutzt WebView2, das bei Windows 11 dabei ist. Fehlt es, öffnet sich dieselbe Oberfläche im Browser.

## Word, Excel, PowerPoint und PDF

Office muss dafür nicht installiert sein, und keine Datei verlässt den PC.

| | Chat | Kolk Code |
|---|---|---|
| Lesen | Datei ins Fenster ziehen oder mit Strg+V einfügen: .docx, .xlsx, .pptx, .odt, .ods, .odp, .pdf | dieselben Formate direkt im Projektordner |
| Erstellen | **Speichern als …** unter jeder Antwort: Word, Excel oder PowerPoint | „Erstelle eine Präsentation über …“ |
| Ändern | | „Ersetze in angebot.docx 2026 durch 2027“, „Trage im Blatt Kosten die Miete ein“ |

Beim Ändern bleiben Gestaltung, Bilder, Kopfzeilen und Formeln erhalten. Kolk Code fragt vorher und legt die alte Fassung unter `agent-daten\office-sicherung` im Kolk-Ordner ab. Übliche Excel-Formeln rechnet Kolk selbst aus, alle anderen rechnet Excel beim Öffnen.

Grenzen: PDF nur lesen, eingescannte Seiten ohne Text gar nicht. Die alten Formate .doc, .xls und .ppt zuerst in Office neu speichern. Diagramme in Excel bleiben erhalten, neue legt Kolk nicht an.

## Installieren

1. **[Kolk-Setup.exe herunterladen](https://github.com/MouseWerk/kolk/releases/latest/download/Kolk-Setup.exe)** und doppelklicken.
2. Auf **Jetzt installieren** klicken und warten. Kolk hat das passende Modell schon ausgewählt, je nach PC werden 5 bis 37 GB geladen. Modell, Ordner und Proxy kannst du vorher ändern und OpenCode Desktop (325 MB) abwählen.

Beim ersten Start kann Windows „Der Computer wurde durch Windows geschützt“ melden, weil die Datei nicht digital signiert ist. Dann auf **Weitere Informationen** und **Trotzdem ausführen** klicken. Ob die Datei echt ist, zeigt der Vergleich mit `Pruefsummen.txt` beim Release.

Danach liegt **Kolk** auf dem Desktop. Chat, Projekte und Einstellungen stecken in einem Fenster, eine Aufgabe in Code öffnet OpenCode Desktop dazu. Oben links wechselst du zwischen **Chat** und **Code**. Darunter stehen deine Chats nach Datum und deine Aufgaben nach Projekt, mit Suche. Kolk Code startet ohne Rückfrage im letzten Projekt, beim ersten Mal in `Dokumente\Kolk`. Einen anderen Ordner wählst du unter dem Eingabefeld oder ziehst ihn ins Fenster. Alles landet in `%LOCALAPPDATA%\Kolk`, einen anderen Ordner kannst du beim Einrichten wählen.

Du brauchst Windows 10 (ab 1803) oder 11 auf einem x64-PC mit mindestens 8 GB RAM. ARM-Laptops gehen noch nicht.

Die Modelle kommen von Hugging Face. Ist das gesperrt, nimmt der Installer von selbst Ollama. Das Programm Ollama brauchst du dafür nicht.

### Ohne Internet

Lege diese Dateien zusammen in einen Ordner oder auf einen USB-Stick und starte am Ziel-PC `Kolk-Setup-Offline.exe`:

1. [Kolk-Setup-Offline.exe](https://github.com/MouseWerk/kolk/releases/latest/download/Kolk-Setup-Offline.exe) (1,3 GB, alle Programme sind drin)
2. alle Teile **eines** Modells aus den [Modelldateien](https://github.com/MouseWerk/kolk/releases/tag/modelle):

| Ziel-PC | Dateien | Größe |
|---|---|---|
| Grafikkarte ab 14 GB | `Kolk-Modell-Glimmer-1-von-7` bis `7-von-7` und `Kolk-Modell-Glimmer-Turbo-1-von-1` | 15 GB |
| ab 32 GB RAM | `Kolk-Modell-Qwen4-A-1-von-9` bis `9-von-9` und `Kolk-Modell-Qwen4-B-1-von-12` bis `12-von-12` | 37 GB |
| ab 16 GB RAM | `Kolk-Modell-MiniCPM-1-von-5` bis `5-von-5` | 9 GB |
| ab 8 GB RAM | `Kolk-Modell-Bolt-1-von-3` bis `3-von-3` | 5 GB |

Die Teile musst du nicht zusammenfügen, das Setup findet und prüft sie selbst.

Einfacher geht es mit einem zweiten PC, der Internet hat: dort `Kolk-Setup.exe` starten, **Modell, Ordner oder Proxy anpassen** öffnen und auf **Offline-Paket** klicken.

## Welches Modell für welchen PC

Der Installer wählt selbst. Stand: 1. Januar 2027.

| PC | Modell | Download |
|---|---|---|
| Grafikkarte ab 22 GB | Muse Glimmer 1.5 30B, maximale Qualität | 18 GB |
| Grafikkarte ab 14 GB | Muse Glimmer 1.5 30B | 15 GB |
| Grafikkarte mit 12 GB | Muse Glimmer 1.5 30B, kompakt | 12 GB |
| kleine oder keine Grafikkarte, 32 GB RAM | Qwen4 35B-A3B | 37 GB |
| 16 GB RAM | MiniCPM5 15B-A2.5B (Deutsch schwächer) | 9 GB |
| 8 GB RAM | Nemotron 3.5 Bolt E4B | 5 GB |

Über Ollama gibt es nicht überall dieselbe Datei. Maximale Qualität und MiniCPM sind dort identisch. Die anderen Modelle sind dieselben, aber von anderen Leuten verkleinert, deshalb weichen Größe und Qualität leicht ab.

NVIDIA läuft über CUDA, AMD und Intel über Vulkan. Klappt das nicht, rechnet der Prozessor. Das ist deutlich langsamer, vor allem bei der ersten Antwort in einem Projekt.

## Wie schnell ist das?

Gemessen auf einem PC mit RTX 5080 (16 GB), Ryzen 7 5800X und 32 GB RAM. Andere Hardware ist bisher nicht getestet.

| Modell | Token pro Sekunde |
|---|---|
| Muse Glimmer 1.5 30B | 69 bis 85 |
| Qwen4 35B-A3B (passt nicht ganz in die Grafikkarte) | 11 bis 36 |
| Nemotron 3.5 Bolt E4B | 116 bis 161 |

Belegen andere Programme wie Spiele oder 3D-Editoren viel Grafikspeicher, wird es deutlich langsamer. Kolk hält dann mehr Reserve frei, nimmt einen kleineren Kontext und zeigt einen Hinweis. An die großen Cloud-Modelle kommt ein lokales Modell bei schweren Aufgaben nicht heran.

## Schutz vor Kontext- und Speicherfehlern

- Die Kontextgröße richtet sich nach dem Speicher, der beim Start wirklich frei ist. Grafikspeicher, den andere Programme belegen, zählt nicht mit.
- Der Coding-Agent kennt die echte Kontextgröße und fasst alte Teile von selbst zusammen, bevor sie voll ist. Große Dateien liest er in Abschnitten, die zu deinem PC passen.
- Auch lange Chats laufen weiter: Passt der Verlauf nicht mehr, lässt Kolk die ältesten Nachrichten weg und sagt das.
- Mindestens 32.768 Token Kontext zum Start, auch ohne Grafikkarte. Nur wenn der Speicher wirklich nicht reicht, geht es bis 16.384 herunter.
- Stürzt der KI-Server ab, startet er von selbst neu, bei Wiederholung mit kleineren Werten. Nach einer Woche wird wieder der Bestwert versucht, **Neu anpassen** macht das sofort.
- Ein Turbo-Modell läuft nur mit, wenn genug Grafikspeicher frei ist und es im Test auf diesem PC mindestens 10 % schneller war.
- Nach 20 Minuten Pause gibt der Server den Grafikspeicher frei. Die Zeit kannst du ändern.

Passt auch die kleinste Einstellung nicht, sagt dir eine Meldung, was zu tun ist.

## Einstellungen

Kolk stellt alles selbst ein. Wer möchte, ändert es unter **Einstellungen**, und „Automatik“ bringt die Vorgabe zurück.

| Bereich | Was du einstellen kannst |
|---|---|
| Allgemein | Links in Kolk oder im normalen Browser öffnen, Browserdaten löschen, Lichtschein, Bewegung, Schriftgröße, Startbereich, KI gleich mitladen, Speicher beim Schließen freigeben, eigene Anweisung an die KI |
| Modelle, für jedes Modell getrennt | Gedächtnis (Kontext), Antwortstil, wie lange es im Speicher bleibt, Platz für andere Programme, nur Prozessor, Prozessorlast, Turbo-Modell, eigene Anweisung |
| Kolk Code | OpenCode Desktop oder Kolk-Fenster, Internet mit Rückfrage, ohne oder nie, ob er Dateien mit Rückfrage, ohne Rückfrage oder nie ändert, und ob er Befehle ausführen darf |
| Programm | Firmen-Proxy, Updates, Änderungen dieser Version, Intro, vorherige Version, Protokolle |

Vor Befehlen fragt Kolk Code, außer bei `git status`, `git diff` und `git log`. Reicht der Speicher für ein selbst gewähltes Gedächtnis nicht, geht Kolk schrittweise herunter.

## OpenCode ist fertig eingerichtet

App, Kolk-Fenster und Terminal nutzen dieselben Einstellungen. Sie gelten nur für Kolk, ein anderes OpenCode auf dem PC bleibt unberührt.

- OpenCode Desktop ist das unveränderte Original. Kolk startet es mit eigenem Datenordner, eigenen Farben und dem lokalen Modell und schließt es zusammen mit sich. Lässt die Firma es nicht starten, läuft Code im Kolk-Fenster.

- Nur das lokale Modell, mit der echten Kontextgröße dieses PCs. Lange Antwortzeiten brechen nicht ab, auch ohne Grafikkarte.
- Nichts läuft nebenbei, was das Modell bremst: keine automatischen Titel, keine Zusammenfassung im Hintergrund. Helfer-Agenten gibt es erst ab 65.536 Token Kontext.
- Dunkelblaues Aussehen. In der App und im Fenster änderst du es in den Einstellungen, im Terminal mit `/themes`.
- Deutsche Befehle: `/pruefen` (Änderungen auf Fehler prüfen), `/testen`, `/erklaeren` und `/commit`.

## Updates

**Einstellungen > Nach Updates suchen** holt neue Versionen aus diesem Repo. Erst wenn die neue Version auf deinem PC gestartet ist, wird umgeschaltet. **Vorherige Version** bringt dich zurück. Nach dem Update zeigt Kolk, was neu ist. Ohne Internet: die neue `Kolk-Setup-Offline.exe` starten. Das Modell bleibt erhalten und muss nicht noch einmal mit. Ist bei dir noch eine Version mit 2027 vorne installiert, starte einmal das neue Setup. Chats, Projekte und Modell bleiben dabei erhalten.

Jeden Montag sucht eine GitHub Action nach neuen Versionen von llama.cpp und OpenCode und nach neuen Modellen. Sie legt einen Branch und ein Issue an. Freigegeben wird von Hand: testen, mergen, Tag `v<Version>` setzen.

## Datenschutz

- Der Server ist nur auf diesem PC erreichbar (`127.0.0.1`). Kolk Code ist zusätzlich mit einem Zufallspasswort geschützt, das bei jedem Start neu ist.
- Das Modell rechnet nur auf diesem PC. Cloud-Anbieter und automatische Updates sind in OpenCode abgeschaltet.
- Kolk Code kann im Internet suchen und Seiten öffnen. Vorher fragt es, je Aufgabe und Webseite einmal. Die Suche läuft über [Exa](https://exa.ai), dorthin gehen die Suchbegriffe, nicht deine Dateien. Unter **Einstellungen > Kolk Code** schaltest du beides ab.
- Befehle, denen du zustimmst, können selbst ins Internet gehen, zum Beispiel `npm install`.
- Der Agent kann Befehle mit deinen Rechten ausführen, wenn du zustimmst. Lies sie vorher.

## In der Firma

Keine Admin-Rechte zu brauchen heißt nicht, dass alles erlaubt ist. Manche Firmen sperren Programme aus dem Benutzerordner (AppLocker) oder USB-Sticks. Der Installer umgeht solche Sperren nicht, sondern meldet sie. Dann muss die IT den Ordner freigeben. Frag auch sonst vorher, ob lokale KI-Programme erlaubt sind.

### Proxy

Meist musst du nichts einstellen: Der Installer nimmt den Proxy aus Windows, auch bei automatischer Konfiguration (PAC), und meldet sich mit deinem Windows-Konto an.

- **Eigener Proxy:** beim Installieren unter **Modell, Ordner oder Proxy anpassen** eintragen oder später unter **Einstellungen > Programm**, zum Beispiel `proxy.firma.de:8080`. Die Umgebungsvariable `HTTPS_PROXY` wird ebenfalls beachtet.
- **Arten:** `http://`, `https://` und `socks5://`. Ohne Angabe gilt `http://`. Das ist meist auch für `https`-Seiten richtig, denn `https://` meint hier die Verbindung zum Proxy selbst.
- **Mit Name und Passwort:** `http://name:passwort@proxy.firma.de:8080`. Gespeichert wird nur die Adresse, nie das Passwort. Nach einem Neustart von Kolk trägst du es wieder ein. Sonderzeichen im Passwort musst du als `%40` und so weiter schreiben.
- **Geprüftes HTTPS:** Firmen-Zertifikate kommen aus dem Windows-Speicher.
- Chat und Coding-Agent sprechen direkt mit dem Modell auf deinem PC. Suche und Webabruf nehmen den Proxy, Befehle wie `npm`, `pip` und `git` bekommen ihn mitgeteilt. Nicht jedes dieser Werkzeuge kann SOCKS.
- Die Browser in Kolk und OpenCode Desktop nehmen ihn ebenfalls, sonst den aus Windows. Bei einem Proxy mit Name und Passwort meldet Kolk sie dort selbst an (Verfahren Basic).
- Dieser PC, Namen ohne Punkt und die Ausnahmen aus Windows laufen ohne Proxy.

## Befehle und Deinstallation

Entfernen kannst du Kolk wie jedes Programm unter **Windows-Einstellungen > Apps**.

`Kolk.exe` in `%LOCALAPPDATA%\Kolk` versteht auch die Befehle `chat`, `code`, `terminal`, `stop` und `deinstallieren`. **Kolk Code im Terminal** steht im Startmenü. Protokolle liegen in `logs`.

Ohne Fenster installieren, zum Beispiel für mehrere PCs: `Kolk-Setup.exe /S`, auf Wunsch mit `-Modell bolt` und `-Root "D:\Kolk"`. `-OhneDesktop` lässt OpenCode Desktop weg. Das Protokoll liegt in `%TEMP%\Kolk-Setup.log`.

## Mitarbeiten

Kolk ist in Rust geschrieben, der Code liegt in `programm`, die Oberfläche in `programm/ui/kolk.html`. `python tools/bauen.py` baut die Setup-Datei, mit `--offline` auch die große. Du brauchst dafür Python, [Rust](https://rustup.rs) und die kostenlosen Visual Studio Build Tools. Beim Tag `v<Version>` baut GitHub beide selbst, installiert sie zur Probe und hängt sie ans Release. Die Action **Modelle bereitstellen** legt Modelle in Teilen ab. Von dort lädt auch das normale Setup, wenn Hugging Face und Ollama gesperrt sind.

Tests: `python tools/bauen.py --tests` baut `fertig/Kolk-Test.exe`. Das prüft die Modellwahl für elf PC-Typen und beide Modellquellen sowie das Zusammensetzen und Prüfen der Dateien. `tests/proxy.py` testet HTTP-, HTTPS- und SOCKS-Proxys mit und ohne Anmeldung, `tests/setup.py` eine echte Installation samt Deinstallation. `tests/installer.mjs` und `tests/fenster.mjs` klicken sich durch das echte Fenster, `tests/desktop.mjs` prüft das Zusammenspiel mit OpenCode Desktop.

Fehler gefunden? [Issue öffnen](https://github.com/MouseWerk/kolk/issues), am besten mit Grafikkarte, RAM und dem Inhalt von `logs\server.log`.

## Lizenzen

Kolk selbst steht unter der [MIT-Lizenz](LICENSE). Die Programme und Modelle, die es lädt, haben eigene Lizenzen, sie stehen in [LIZENZEN.md](LIZENZEN.md).
