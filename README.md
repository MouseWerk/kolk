# Lokale KI

Chat und Coding-Agent, die nur auf deinem Windows-PC laufen: ohne Cloud, ohne Admin-Rechte, auf Wunsch komplett ohne Internet.

- **KI Chat**: Chatfenster im Browser, läuft über deinen eigenen PC.
- **KI Code**: Coding-Agent ähnlich wie Claude Code ([OpenCode](https://github.com/anomalyco/opencode), Open Source) in einem eigenen Fenster. Arbeitet direkt in deinem Projektordner, ändert Dateien, führt Befehle aus und kann mit Git umgehen. Vor Änderungen und Befehlen fragt er. Wer lieber im Terminal arbeitet, nimmt **KI Code im Terminal** aus dem Startmenü.
- **Lokale KI**: Startseite für alles, dazu Updates, Modell wechseln, neu anpassen, Speicher freigeben.

![Einrichtungsassistent](docs/assistent.png)

![Startseite](docs/start.png)

![KI Code](docs/ki-code.png)

## Installieren

**Mit Internet:** Oben auf **Code > Download ZIP**, entpacken, `Installieren.cmd` doppelklicken. Der Assistent erkennt den PC, schlägt ein Modell vor und lädt den Rest. Dabei siehst du Fortschritt, Größe und Tempo.

Die Modelle kommen von Hugging Face. Ist das gesperrt, nimmt der Installer von selbst Ollama. Das Programm Ollama brauchst du dafür nicht.

**Ohne Internet:**

1. Zu Hause das Repo entpacken und `Offline-Paket bauen.cmd` starten.
2. Als Ziel einen USB-Stick oder eine externe Platte wählen. Kennst du den Firmen-PC nicht, nimm die Modelle 2, 4 und 6 (zusammen rund 57 GB).
3. Am Firmen-PC in diesem Ordner `Installieren.cmd` starten.

Alles landet in `%LOCALAPPDATA%\LokaleKI`. Du kannst im Assistenten einen anderen Ordner wählen.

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

## Was gegen Kontext- und Speicherfehler eingebaut ist

- Die Kontextgröße richtet sich nach dem Speicher, der beim Start wirklich frei ist. Grafikspeicher, den andere Programme belegen, zählt nicht mit.
- OpenCode kennt die echte Kontextgröße und fasst alte Teile zusammen, bevor sie voll ist.
- Stürzt der KI-Server ab, startet er von selbst mit kleineren Werten neu und merkt sich das. **Neu anpassen** setzt es zurück.
- Ein Turbo-Modell läuft nur mit, wenn genug Grafikspeicher frei ist und es im Test auf diesem PC mindestens 10 % schneller war.
- Nach 20 Minuten Pause gibt der Server den Grafikspeicher frei.

Passt auch die kleinste Einstellung nicht, sagt dir eine Meldung, was zu tun ist.

## OpenCode ist fertig eingerichtet

Fenster und Terminal nutzen dieselben Einstellungen. Sie gelten nur für Lokale KI, ein anderes OpenCode auf dem PC bleibt unberührt.

- Nur das lokale Modell, mit der echten Kontextgröße dieses PCs. Lange Antwortzeiten brechen nicht ab, auch ohne Grafikkarte.
- Nichts läuft nebenbei, was das Modell bremst: keine automatischen Titel, keine Zusammenfassung im Hintergrund. Helfer-Agenten gibt es erst ab 65.536 Token Kontext.
- Dunkelblaues Aussehen. Im Fenster änderst du es in den Einstellungen, im Terminal mit `/themes`.
- Deutsche Befehle: `/pruefen` (Änderungen auf Fehler prüfen), `/testen`, `/erklaeren` und `/commit`.

## Updates

**Lokale KI > Nach Updates suchen** holt neue Versionen aus diesem Repo. Erst wenn die neue Version auf deinem PC gestartet ist, wird umgeschaltet. **Vorherige Version** bringt dich zurück. Ohne Internet: neues Offline-Paket bauen und `Installieren.cmd` erneut starten.

Jeden Montag sucht eine GitHub Action nach neuen Versionen von llama.cpp und OpenCode und nach neuen Modellen. Sie legt einen Branch und ein Issue an. Freigegeben wird von Hand: testen, mergen, Tag `v<Version>` setzen.

## Datenschutz

- Der Server ist nur auf diesem PC erreichbar (`127.0.0.1`). Das Fenster von KI Code ist zusätzlich mit einem Zufallspasswort geschützt, das bei jedem Start neu ist.
- In OpenCode sind alle Cloud-Anbieter, Websuche, Webabruf und automatische Updates abgeschaltet.
- Der Agent kann Befehle mit deinen Rechten ausführen, wenn du zustimmst. Lies sie vorher.

## Wenn die Firma etwas blockiert

Keine Admin-Rechte zu brauchen heißt nicht, dass alles erlaubt ist. Manche Firmen sperren Programme aus dem Benutzerordner (AppLocker), PowerShell-Skripte oder USB-Sticks. Der Installer umgeht solche Sperren nicht, sondern meldet sie. Dann muss die IT den Ordner freigeben. Frag auch sonst vorher, ob lokale KI-Programme erlaubt sind.

## Proxy

Meist musst du nichts einstellen: Der Installer nimmt den Proxy aus Windows, auch bei automatischer Konfiguration (PAC), und meldet sich mit deinem Windows-Konto an.

- **Eigener Proxy:** im Assistenten unten eintragen, zum Beispiel `proxy.firma.de:8080`. Auch `https://` und `socks5h://` gehen. Die Umgebungsvariable `HTTPS_PROXY` wird ebenfalls beachtet.
- **Mit Name und Passwort:** `http://name:passwort@proxy.firma.de:8080`. Gespeichert wird nur die Adresse, nie das Passwort. Sonderzeichen im Passwort musst du als `%40` und so weiter schreiben.
- **Geprüftes HTTPS:** Firmen-Zertifikate kommen aus dem Windows-Speicher.
- Chat und Coding-Agent sprechen direkt mit dem Modell auf deinem PC und brauchen keinen Proxy.

## Befehle

Im Ordner `%LOCALAPPDATA%\LokaleKI` liegen `KI Stop.cmd`, `KI Update.cmd` und `KI Deinstallieren.cmd`. Protokolle stehen in `logs`.

Nur x64-Windows ab Version 10 (1803). ARM-Laptops werden noch nicht unterstützt.

Lizenzen: [LIZENZEN.md](LIZENZEN.md)

## Für Betreuer des Repos

Sperrt die Firma Hugging Face und Ollama, kann das Repo die Modelle selbst bereitstellen. `tools\modelle-spiegeln.ps1 -Modell glimmer` lädt sie in Teilen als GitHub-Release hoch. Der Installer nutzt diesen Spiegel von selbst, wenn beide Quellen nicht erreichbar sind.

Tests: `tests\auswahl.ps1` prüft die Modellwahl für elf PC-Typen und beide Modellquellen, `tests\teile.ps1` das Zusammensetzen und Prüfen der Dateien, `tests\proxy.py` Downloads über echte Testproxys.
