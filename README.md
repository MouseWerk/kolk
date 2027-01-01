<p align="center"><img src="docs/kolk.svg" width="96" alt=""></p>
<h1 align="center">Kolk</h1>
<p align="center"><b>KI-Chat und Coding-Agent, die nur auf deinem Windows-PC laufen.</b><br>Ohne Cloud, ohne Admin-Rechte, auf Wunsch ganz ohne Internet.</p>
<p align="center">
<a href="https://github.com/MouseWerk/kolk/releases/latest"><img src="https://img.shields.io/github/v/release/MouseWerk/kolk?label=Version&color=00406e" alt="Aktuelle Version"></a>
<a href="https://github.com/MouseWerk/kolk/actions/workflows/pruefen.yml"><img src="https://img.shields.io/github/actions/workflow/status/MouseWerk/kolk/pruefen.yml?branch=main&label=Tests&color=00406e" alt="Teststatus"></a>
<img src="https://img.shields.io/badge/Windows-10%20und%2011-00406e" alt="Windows 10 und 11">
</p>

![Kolk erkennt den PC und schlägt ein Modell vor](docs/assistent.png)

## Was du bekommst

- **Chat:** Fragen stellen und Texte schreiben, im Browser, aber mit dem Modell auf deinem PC.
- **Code:** ein Coding-Agent ähnlich wie Claude Code. Er arbeitet direkt in deinem Projektordner, ändert Dateien, führt Befehle aus und kann mit Git umgehen. Vor jeder Änderung fragt er. Dahinter steckt [OpenCode](https://github.com/anomalyco/opencode).
- **Automatische Einstellung:** Kolk erkennt Grafikkarte und Speicher, wählt das passende Modell und stellt die Kontextgröße so ein, dass der Speicher reicht.

![Der Agent schlägt eine Änderung vor und wartet auf dein Ja](docs/ki-code.png)

## Installieren

1. [Neueste Version herunterladen](https://github.com/MouseWerk/kolk/releases/latest) (**Source code (zip)**) und entpacken.
2. `Installieren.cmd` doppelklicken.
3. Vorgeschlagenes Modell bestätigen und warten. Je nach Modell werden 5 bis 37 GB geladen.

Danach liegen **Kolk**, **Kolk Chat** und **Kolk Code** auf dem Desktop. Alles landet in `%LOCALAPPDATA%\Kolk`, einen anderen Ordner kannst du beim Einrichten wählen.

Du brauchst Windows 10 (ab 1803) oder 11 auf einem x64-PC mit mindestens 8 GB RAM. ARM-Laptops gehen noch nicht.

Die Modelle kommen von Hugging Face. Ist das gesperrt, nimmt der Installer von selbst Ollama. Das Programm Ollama brauchst du dafür nicht.

### Ohne Internet

1. An einem PC mit Internet entpacken und `Offline-Paket bauen.cmd` starten.
2. Als Ziel einen USB-Stick oder eine externe Platte wählen. Kennst du den Ziel-PC nicht, nimm die Modelle 2, 4 und 6 (zusammen rund 57 GB).
3. Am Ziel-PC in diesem Ordner `Installieren.cmd` starten.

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

Belegen andere Programme wie Spiele oder 3D-Editoren viel Grafikspeicher, wird es deutlich langsamer. Kolk zeigt dann einen Hinweis. An die großen Cloud-Modelle kommt ein lokales Modell bei schweren Aufgaben nicht heran.

## Schutz vor Kontext- und Speicherfehlern

- Die Kontextgröße richtet sich nach dem Speicher, der beim Start wirklich frei ist. Grafikspeicher, den andere Programme belegen, zählt nicht mit.
- OpenCode kennt die echte Kontextgröße und fasst alte Teile zusammen, bevor sie voll ist.
- Stürzt der KI-Server ab, startet er von selbst mit kleineren Werten neu und merkt sich das. **Neu anpassen** setzt es zurück.
- Ein Turbo-Modell läuft nur mit, wenn genug Grafikspeicher frei ist und es im Test auf diesem PC mindestens 10 % schneller war.
- Nach 20 Minuten Pause gibt der Server den Grafikspeicher frei.

Passt auch die kleinste Einstellung nicht, sagt dir eine Meldung, was zu tun ist.

## OpenCode ist fertig eingerichtet

Fenster und Terminal nutzen dieselben Einstellungen. Sie gelten nur für Kolk, ein anderes OpenCode auf dem PC bleibt unberührt.

- Nur das lokale Modell, mit der echten Kontextgröße dieses PCs. Lange Antwortzeiten brechen nicht ab, auch ohne Grafikkarte.
- Nichts läuft nebenbei, was das Modell bremst: keine automatischen Titel, keine Zusammenfassung im Hintergrund. Helfer-Agenten gibt es erst ab 65.536 Token Kontext.
- Dunkelblaues Aussehen. Im Fenster änderst du es in den Einstellungen, im Terminal mit `/themes`.
- Deutsche Befehle: `/pruefen` (Änderungen auf Fehler prüfen), `/testen`, `/erklaeren` und `/commit`.

## Updates

**Kolk > Nach Updates suchen** holt neue Versionen aus diesem Repo. Erst wenn die neue Version auf deinem PC gestartet ist, wird umgeschaltet. **Vorherige Version** bringt dich zurück. Ohne Internet: neues Offline-Paket bauen und `Installieren.cmd` erneut starten.

Jeden Montag sucht eine GitHub Action nach neuen Versionen von llama.cpp und OpenCode und nach neuen Modellen. Sie legt einen Branch und ein Issue an. Freigegeben wird von Hand: testen, mergen, Tag `v<Version>` setzen.

## Datenschutz

- Der Server ist nur auf diesem PC erreichbar (`127.0.0.1`). Das Fenster von Kolk Code ist zusätzlich mit einem Zufallspasswort geschützt, das bei jedem Start neu ist.
- In OpenCode sind alle Cloud-Anbieter, Websuche, Webabruf und automatische Updates abgeschaltet.
- Der Agent kann Befehle mit deinen Rechten ausführen, wenn du zustimmst. Lies sie vorher.

## In der Firma

Keine Admin-Rechte zu brauchen heißt nicht, dass alles erlaubt ist. Manche Firmen sperren Programme aus dem Benutzerordner (AppLocker), PowerShell-Skripte oder USB-Sticks. Der Installer umgeht solche Sperren nicht, sondern meldet sie. Dann muss die IT den Ordner freigeben. Frag auch sonst vorher, ob lokale KI-Programme erlaubt sind.

### Proxy

Meist musst du nichts einstellen: Der Installer nimmt den Proxy aus Windows, auch bei automatischer Konfiguration (PAC), und meldet sich mit deinem Windows-Konto an.

- **Eigener Proxy:** im Assistenten unten eintragen, zum Beispiel `proxy.firma.de:8080`. Auch `https://` und `socks5h://` gehen. Die Umgebungsvariable `HTTPS_PROXY` wird ebenfalls beachtet.
- **Mit Name und Passwort:** `http://name:passwort@proxy.firma.de:8080`. Gespeichert wird nur die Adresse, nie das Passwort. Sonderzeichen im Passwort musst du als `%40` und so weiter schreiben.
- **Geprüftes HTTPS:** Firmen-Zertifikate kommen aus dem Windows-Speicher.
- Chat und Coding-Agent sprechen direkt mit dem Modell auf deinem PC und brauchen keinen Proxy.

## Befehle und Deinstallation

Im Ordner `%LOCALAPPDATA%\Kolk` liegen `Kolk stoppen.cmd`, `Kolk aktualisieren.cmd` und `Kolk deinstallieren.cmd`. Protokolle stehen in `logs`.

## Mitarbeiten

Sperrt die Firma Hugging Face und Ollama, kann das Repo die Modelle selbst bereitstellen. `tools\modelle-spiegeln.ps1 -Modell glimmer` lädt sie in Teilen als GitHub-Release hoch. Der Installer nutzt diesen Spiegel von selbst, wenn beide Quellen nicht erreichbar sind.

Tests: `tests\auswahl.ps1` prüft die Modellwahl für elf PC-Typen und beide Modellquellen, `tests\teile.ps1` das Zusammensetzen und Prüfen der Dateien, `tests\proxy.py` Downloads über echte Testproxys.

Fehler gefunden? [Issue öffnen](https://github.com/MouseWerk/kolk/issues), am besten mit Grafikkarte, RAM und dem Inhalt von `logs\server.log`.

## Lizenzen

Kolk selbst steht unter der [MIT-Lizenz](LICENSE). Die Programme und Modelle, die es lädt, haben eigene Lizenzen, sie stehen in [LIZENZEN.md](LIZENZEN.md).
