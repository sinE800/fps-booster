# FPS Booster

**Der Spiel-Optimizer, der zeigt, was er tut.**

[![Neueste Release](https://img.shields.io/github/v/release/sinE800/fps-booster?label=release&color=38bdf8)](https://github.com/sinE800/fps-booster/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/sinE800/fps-booster/ci.yml?branch=main&label=CI)](https://github.com/sinE800/fps-booster/actions/workflows/ci.yml)
[![Lizenz: MIT](https://img.shields.io/github/license/sinE800/fps-booster?color=34d399)](LICENSE)
![Windows 10/11 x64](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6)
![Keine Telemetrie](https://img.shields.io/badge/telemetry-none-34d399)

**Deutsch** · [English](README.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português](README.pt.md)

[![fps-booster-windows-x64.exe herunterladen](https://img.shields.io/badge/Herunterladen-Windows%20x64%20.exe-16a34a?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/sinE800/fps-booster/releases/latest/download/fps-booster-windows-x64.exe)

<img src="assets/icon_256.png" width="88" height="88" alt="FPS-Booster-Symbol">

Eine transparente Bereitschaftsbewertung, ein automatischer Boost beim Spielstart und die exakte Wiederherstellung jeder Änderung — selbst nach einem Absturz. Portabel, Open Source (MIT), Oberfläche in 5 Sprachen. Keine Telemetrie, keine Registry-Änderungen, keine geschlossenen Apps, keine erfundenen FPS.

Leistungsoptimierer für Videospiele unter **Windows 10/11**, geschrieben in **Rust** mit der Win32-API (`windows`) und einer **egui/eframe**-Oberfläche.

> **Belege statt Versprechen.**

## Warum ein weiterer Game-Booster?

Die meisten Booster versprechen „mehr FPS“ und ändern viel hinter einer grünen Schaltfläche: Sie schließen Apps, stoppen Dienste, verändern Systemeinstellungen — und zeigen selten, wie man das rückgängig macht. FPS Booster setzt auf das Gegenteil: **weniger Aktionen, vollständig erklärt, immer umkehrbar.**

| Was FPS Booster garantiert | Was das für dich bedeutet |
| --- | --- |
| **Eine Bewertung, die du prüfen kannst** | Der Bereitschaftsindex von 100 stammt aus 5 gemessenen Kriterien. Jeder Punkt wird erklärt; keine FPS-Zahl wird erfunden. |
| **Ein Plan vor dem Klick** | Die Karte Optimierungen listet, was sich ändert, und die Aktionsleiste projiziert nur den deterministischen Punktegewinn (+15 Priorität, +20 Energie). |
| **Exakte Wiederherstellung** | Vor jeder Änderung werden die ursprüngliche CPU-Prioritätsklasse und der Energieplan gespeichert. WIEDERHERSTELLEN setzt sie unverändert zurück. |
| **Absturzsicherung** | Der Wiederherstellungspunkt wird vor der Änderung geschrieben. Wird FPS Booster oder Windows beendet, stellt der nächste Start den Ausgangszustand automatisch wieder her. |
| **Ein Boost, der in seinen Grenzen bleibt** | Keine App wird geschlossen oder pausiert, kein Registry-Schlüssel geändert, kein Echtzeitmodus, keine Anti-Cheat-Umgehung, keine Telemetrie, kein Netzwerkzugriff. |
| **Einmal einrichten, jedes Mal boosten** | Zielspiel, Optionen und Auto-Boost werden zwischen Starts gespeichert. |
| **Quellcode, den du prüfen kannst** | MIT-Lizenz, öffentlich auf GitHub Actions gebaut mit gesperrten Abhängigkeiten, SHA-256-Prüfsumme, Herkunftsnachweis der Kompilierung und einer CI-Prüfung, dass keine Netzwerkbibliothek in den Windows-Build gelangt. |

**Belege statt Versprechen:** Nach jedem Boost zeigt der Bericht, was sich geändert hat, vorher → nachher. Willst du einen Nachweis für das Wiederherstellungsversprechen? Starte einen Boost, beende FPS Booster im Task-Manager und starte es erneut: Das Wiederherstellungsbanner stellt deinen Ausgangszustand wieder her.

### Neu in v0.1.0

- **Einmal einrichten.** Zielspiel, Optionen und Auto-Boost werden in `settings.txt` gespeichert und beim nächsten Start wiederhergestellt.
- **Den Plan sehen.** Ein Bereich „Was sich ändert“ listet die genauen Vorgänge vor dem Klick, und die Bewertungsprognose zählt nur deterministische Kriterien.
- **Eine klarere Identität.** App-Symbol im Explorer, in der Taskleiste und im Fenster, Logo in der Kopfzeile, Bogen-Anzeige der Bewertung, WCAG-AA-Kontrast auf den Hauptschaltflächen.
- **Immer erreichbar.** Die Leiste BOOSTEN/WIEDERHERSTELLEN bleibt beim Scrollen sichtbar. `Ctrl+B` boostet, `Ctrl+R` stellt wieder her, `F5` aktualisiert.
- **Barrierefreier.** Das Hauptfenster stellt seine Bedienelemente über AccessKit für Windows UI Automation bereit (noch nicht mit einem Bildschirmleser geprüft).

## Funktionen

| Funktion | FPS Booster v0.1.0 |
| --- | --- |
| **Transparente Bereitschaftsbewertung** | Punktzahl von 100 aus 5 gemessenen Kriterien (Spiel läuft, CPU-Priorität, Energieplan, verfügbarer Speicher, Prozessanzahl). Keine erfundenen FPS: Jeder Punkt wird erklärt. |
| **Plan vor dem Boost** | Ein kompakter Bereich listet, was sich ändert (CPU-Priorität, Energieplan, RAM-Bereinigung), und die Aktionsleiste zeigt den projizierten deterministischen Gewinn. |
| **Auto-Boost (Wächter)** | Du wählst dein Spiel einmal. FPS Booster überwacht es, wendet den Boost beim Start an und stellt beim Schließen wieder her. |
| **Gespeicherte Einstellungen** | Zielspiel, Optionsfelder und Auto-Boost-Status werden lokal gespeichert (`settings.txt`) und beim nächsten Start wiederhergestellt. |
| **Exakte Wiederherstellung** | Die ursprüngliche CPU-Prioritätsklasse (Leerlauf, Unter normal, Normal oder Über normal) und der ursprüngliche aktive Energieplan werden vor dem Boost gespeichert und unverändert zurückgesetzt. |
| **Wiederherstellung nach erzwungenem Beenden** | Das Sitzungsprotokoll wird vor jeder Änderung geschrieben. Wird die App beendet, stürzt sie ab oder fällt der Strom aus, wird der Ausgangszustand beim nächsten Start automatisch wiederhergestellt. |
| **Quantifizierter Sitzungsbericht** | Nach jedem Boost: Ziel, Bewertung vorher/nachher, Prioritätsklasse, Energieplan, reduziertes Working Set und verfügbarer Speicher. Ein Klick kopiert den Bericht in die Zwischenablage. |
| **Oberfläche in 5 Sprachen** | Englisch, Französisch, Spanisch, Deutsch und Portugiesisch. Aus Windows erkannt, in der Kopfzeile wechselbar und zwischen Starts gespeichert. |
| **Für den Alltag gebaut** | App-Symbol, Logo in der Kopfzeile, Bogen-Anzeige, immer sichtbare Aktionsleiste, Tastenkürzel Ctrl+B / Ctrl+R / F5, Bereitstellung für Windows UI Automation über AccessKit. |
| **Sicherheit von Anfang an** | Kein Prozess wird geschlossen, keine Registry-Änderung, kein Echtzeitmodus, keine Anti-Cheat-Umgehung. |

## Herunterladen und prüfen

Die Windows-x64-Anwendung wird nativ (MSVC) von GitHub Actions gebaut und in den [Releases](https://github.com/sinE800/fps-booster/releases/latest) veröffentlicht:

- [fps-booster-windows-x64.exe](https://github.com/sinE800/fps-booster/releases/latest/download/fps-booster-windows-x64.exe) — portable Anwendung;
- [SHA256SUMS.txt](https://github.com/sinE800/fps-booster/releases/latest/download/SHA256SUMS.txt) — SHA-256-Prüfsumme.

```powershell
# 1. Check the checksum (compare with SHA256SUMS.txt)
Get-FileHash .\fps-booster-windows-x64.exe -Algorithm SHA256
certutil -hashfile .\fps-booster-windows-x64.exe SHA256

# 2. Check the build provenance (GitHub CLI 2.50 or newer)
gh attestation verify .\fps-booster-windows-x64.exe --repo sinE800/fps-booster
```

1. Lade `fps-booster-windows-x64.exe` herunter.
2. Doppelklicke auf die Datei und bestätige die UAC-Abfrage (Administrator).
3. Wähle den Spielprozess, aktiviere die gewünschten Optionen und klicke auf **BOOSTEN** (BOOST).
4. Aktiviere für den Wächtermodus **Auto-Boost (Wächter)** (Auto-boost (sentinel)): Der Boost startet beim nächsten Spielstart von selbst.

Die Anwendung ist nicht digital signiert: Windows SmartScreen kann eine Warnung anzeigen („Weitere Informationen“ → „Trotzdem ausführen“). Prüfsumme und Herkunftsnachweis (Provenance Attestation) bestätigen, dass die Datei vom Release-Workflow dieses Repositorys gebaut wurde.

Die Abhängigkeiten sind in `Cargo.lock` gesperrt, aber ein Neubau ist nicht garantiert bytegleich. Maßgeblich sind die veröffentlichte SHA-256-Prüfsumme und der Herkunftsnachweis.

Um eine neue Version zu veröffentlichen, erhöhe `version` in `Cargo.toml` und pushe ein `v*`-Tag oder starte den Workflow **Windows Release** auf dem Tab Actions auf `main`. Der Workflow lehnt ein Tag ab, das nicht zu `Cargo.toml` passt, einen manuellen Lauf außerhalb von `main` und jeden Lauf ab, wenn das Release bereits existiert; die Versionshinweise stammen aus dem passenden Abschnitt von `CHANGELOG.md`. Er führt zuerst Formatprüfung, Lint und Tests aus, baut die Anwendung, berechnet die Prüfsumme, erstellt den Herkunftsnachweis und veröffentlicht das Release.

## Vertrauen und Überprüfung

GitHub Releases von `sinE800/fps-booster` ist der einzige offizielle Download-Kanal. Andere Projekte mit demselben Namen existieren und stehen nicht mit diesem Repository in Verbindung.

| Aussage | So kannst du sie prüfen |
| --- | --- |
| Open Source unter MIT | Lies `src/` und [LICENSE](LICENSE). |
| Vom Workflow dieses Repositorys gebaut | Führe `gh attestation verify` aus und vergleiche die SHA-256-Prüfsumme mit `SHA256SUMS.txt` (siehe oben). |
| Kein Netzwerkzugriff | Die Anwendung nutzt keine Netzwerkbibliothek; die CI listet den Windows-Abhängigkeitsbaum (`cargo tree`) und schlägt fehl, wenn eine HTTP-/TLS-/Socket-Bibliothek erscheint. |
| Nur lokale Daten | [PRIVACY.md](PRIVACY.md) listet die kleinen Textdateien in `%LOCALAPPDATA%\FPSBooster`. |
| Keine Registry-Änderung, kein geschlossener Prozess, keine Echtzeitpriorität, keine Anti-Cheat-Umgehung | Die Garantien sind unten beschrieben; die Win32-Aufrufe und was nie aufgerufen wird, stehen in [SECURITY.md](SECURITY.md). |
| Nicht code-signiert | Die Binärdatei ist unsigniert: SmartScreen kann warnen. Es gibt kein Zertifikat zu prüfen. |

## Wie FPS Booster im Vergleich abschneidet

Geprüft im Dezember 2026 anhand von Herstellerseiten und öffentlicher Dokumentation. „Nicht dokumentiert“ bedeutet, dass keine öffentliche Zusage gefunden wurde — es beweist nicht, dass die Funktion fehlt. Anbieter ändern Funktionen und Preise: Prüfe vor deiner Wahl.

| | FPS Booster v0.1.0 | Process Lasso | Razer Cortex | Smart Game Booster | Wise Game Booster | ISLC |
| --- | --- | --- | --- | --- | --- | --- |
| Lizenz / Preis | Kostenlos, MIT (Open Source) | Für Privatnutzung kostenlos; Pro als Einmalzahlung | Kostenlos (Closed Source) | Kostenloses Angebot; kostenpflichtige VIP/SVIP-Stufen | Kostenlos (Closed Source) | Kostenlos (Closed Source) |
| Open Source | Ja | Nein | Nein | Nein | Nein | Nein |
| Hauptaufgabe | Enger, umkehrbarer Boost + transparente Bewertung | CPU-Regeln pro Prozess, Affinitäten, ProBalance | Automatischer Spiel-Boost, Launcher, Clips | All-in-one-Optimierung, Treiber-Updates, Netzwerkwerkzeuge | Ein-Klick-Bereinigung: beendet Apps, stoppt Dienste | Leert die Standby-Speicherliste |
| Schließt oder pausiert Hintergrund-Apps | Nie | Nein | Ja (beendet unwichtige Prozesse während des Spielens) | Ja (Premium-Funktion) | Ja | Nein |
| Automatischer Boost beim Spielstart | Ja (Zielspiel; stellt beim Schließen wieder her) | Regeln pro Prozess + ProBalance (immer aktiv) | Ja (Auto-Boost beim Spielstart) | Nicht dokumentiert | Nein | Läuft kontinuierlich mit Schwellenwerten |
| Bewertung von 100 mit Erklärungen | Ja (5 gemessene Kriterien) | Nein | Nein | Nein | Nein | Nein |
| Exakte Wiederherstellung von ursprünglicher Prioritätsklasse + Energieplan | Ja, vor der Änderung gespeichert | Nicht dokumentiert | Automatische Wiederherstellung nach dem Spielen (Details nicht dokumentiert) | Nicht dokumentiert | Nicht dokumentiert | Nicht zutreffend |
| Wiederherstellung beim nächsten Start nach Absturz oder erzwungenem Beenden | Ja (Write-Ahead-Protokoll) | Nicht dokumentiert | Nicht dokumentiert | Nicht dokumentiert | Nicht dokumentiert | Nicht zutreffend |

### Welches Werkzeug für welche Aufgabe

- **CPU-Affinität pro Prozess, Prioritätsregeln und ProBalance:** Process Lasso.
- **Spiel-Launcher, automatisches Beenden von Hintergrund-Apps und Clips:** Razer Cortex.
- **All-in-one-Suite mit Treiber-Updates und Netzwerkwerkzeugen:** Smart Game Booster (kostenpflichtige Stufen).
- **Bereinigung der Standby-Speicherliste:** ISLC.
- **Ein kleines prüfbares Werkzeug, das die Bereitschaft bewertet, seinen Plan zeigt, dein Zielspiel automatisch boostet und genau das zurückgibt, was es geändert hat:** FPS Booster.

FPS Booster schließt keine Apps und ändert nicht die Registry; es stellt nur seine eigenen Änderungen wieder her. Viele Spieler können es neben den genannten Werkzeugen nutzen.

Quellen: [Razer Cortex Booster](https://www.razer.com/cortex/booster), [Process Lasso free vs Pro](https://processlasso.org/help/free-vs-pro), [Smart Game Booster manual](https://www.itopsoftware.com/user-manual/sgb), [Wise Game Booster](https://www.wisecleaner.com/wise-game-booster.html), [Wagnardsoft ISLC](https://www.wagnardsoft.com/).

---

## Sprachen der Oberfläche

Oberfläche, Protokolle, Fehlermeldungen, Bereitschaftstipps, Namen der Energiepläne, Sitzungsbericht und kopierter Bericht sind verfügbar in:

- **English** (`en`)
- **Français** (`fr`)
- **Español** (`es`)
- **Deutsch** (`de`)
- **Português** (`pt`)

So funktioniert es:

- Beim ersten Start liest FPS Booster die Anzeigesprache von Windows (`GetUserDefaultUILanguage`); nicht unterstützte Sprachen verwenden Englisch.
- Wechsle die Sprache jederzeit über die Auswahl neben der Version in der Kopfzeile. Beschriftungen, die Bereitschaftsbewertung, der Bericht zum letzten Boost, die Chips des aktiven Zustands und das Wiederherstellungsbanner werden sofort aktualisiert. Bereits geschriebene Protokolleinträge bleiben so, wie sie aufgezeichnet wurden. Ein Protokolleintrag bestätigt den Wechsel.
- Die Auswahl wird in `%LOCALAPPDATA%\FPSBooster\language.txt` gespeichert und beim nächsten Start wiederhergestellt. Kann die Einstellung nicht gespeichert werden, wird eine Warnung protokolliert, statt stillschweigend zu scheitern.
- Die GitHub-Dokumentation gibt es auf Englisch ([README.md](README.md)) und in den vier anderen Sprachen: [Français](README.fr.md), [Español](README.es.md), [Deutsch](README.de.md), [Português](README.pt.md).

---

## So funktionieren die Optimierungen

### Bereitschaftsbewertung (`src/optimizer/diagnostic.rs`)

Die Karte **Bereitschaftsbewertung** zeigt eine Bewertung von **100 Punkten** und fünf detaillierte Chips:

| Kriterium | Max. Punkte | Bewertung |
| --- | ---: | --- |
| Zielspiel läuft | 25 | 25, wenn mindestens ein Prozess des Zielspiels aktiv ist |
| CPU-Priorität des Spiels | 15 | 15, wenn das Zielspiel in `HIGH_PRIORITY_CLASS` läuft (0 ohne laufendes Ziel oder bei einem gelisteten Anti-Cheat-Spiel) |
| Energieplan | 20 | 20, wenn „Höchstleistung“ oder „Ultimative Leistung“ aktiv ist |
| Verfügbarer Speicher | 25 | 25 ab 50 % frei, 18 ab 35 %, 10 ab 20 %, sonst 3; 0, wenn der Speicher nicht gelesen werden kann |
| Prozessanzahl | 15 | 15 bei 1 bis 120 Prozessen, 10 bis 180, 5 bis 260, sonst 2; 0, wenn die Liste leer ist |

- Nach möglichem Gewinn sortierte Tipps erklären, was die Bewertung verbessert; die vier besten Tipps werden angezeigt.
- Physischer Speicher wird mit `GlobalMemoryStatusEx` gelesen, der aktive Energieplan mit `PowerGetActiveScheme`.
- Die CPU-Priorität wird aus der bereits gesammelten Prozessliste gelesen: kein zusätzlicher Snapshot bei einer Aktualisierung oder einem Auto-Boost-Takt.
- Die Bewertung ist ein Indikator für den Systemzustand. Sie ist keine FPS-Messung im Spiel und garantiert keinen FPS-Gewinn.
- Ein durch Vanguard oder Easy Anti-Cheat geschütztes Spiel wird gemeldet: Die CPU-Priorität wird nicht erzwungen und keine Umgehung versucht.

### CPU-Priorität (`src/optimizer/process.rs`)

- Prozesse werden mit `CreateToolhelp32Snapshot`, `Process32FirstW` und `Process32NextW` aufgelistet.
- `set_high_priority("game.exe")` setzt **`HIGH_PRIORITY_CLASS`**. Ein Prozess, der bereits mit hoher Priorität oder in Echtzeit läuft, bleibt unverändert (wird nie herabgestuft).
- Bekannte geschützte Spiele (Vanguard, Easy Anti-Cheat) werden abgelehnt, **bevor** ein Prozess geöffnet wird. Bekannte Anti-Cheat-Komponenten (`vgc.exe`, `EasyAntiCheat.exe` usw.) werden vor jedem Aufruf abgelehnt.
- Nach `OpenProcess` wird der Name der ausführbaren Datei erneut mit `QueryFullProcessImageNameW` geprüft: Hat Windows die PID für einen anderen Prozess wiederverwendet, wird dieser Prozess übersprungen.
- Die ursprüngliche Prioritätsklasse (Leerlauf, Unter normal, Normal oder Über normal; `IDLE`, `BELOW_NORMAL`, `NORMAL`, `ABOVE_NORMAL`) wird im Sitzungsprotokoll gespeichert und durch **WIEDERHERSTELLEN** (RESTORE), beim Beenden oder bei der Wiederherstellung zurückgesetzt. Ist die Klasse unbekannt, verwendet die Wiederherstellung `NORMAL_PRIORITY_CLASS`.
- **`REALTIME_PRIORITY_CLASS` wird nie verwendet**: Keine öffentliche Funktion erlaubt das Anfordern oder Wiederherstellen.
- Win32-Handles werden automatisch geschlossen (`OwnedHandle`, RAII).
- Bei `ERROR_ACCESS_DENIED` (Code 5) versucht die Software keine Umgehung: Die Verweigerung wird klassifiziert und gemeldet.
- Bereitschaftsbewertung und Wächter verwenden einen Prozess-Snapshot pro Takt.

### Energie (`src/optimizer/power.rs`)

- Der aktive Energieplan wird mit `PowerGetActiveScheme` **vor** jeder Änderung gelesen. Kann er nicht gelesen werden, wird die Änderung abgelehnt (kein Boost ohne Wiederherstellungspunkt).
- `best_performance_plan()` listet die installierten Pläne auf (`PowerEnumerate`) und wählt dann:
  1. **Höchstleistung** (`8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c`), falls installiert;
  2. sonst **Ultimative Leistung** (`e9a42b02-d5df-448d-aa00-03f14749eb61`), falls installiert;
  3. sonst wird ein klarer Fehler zurückgegeben (`PowerPlanUnavailable`).
- Ist der Leistungsplan bereits aktiv, wird nichts geändert, nichts als angewendet gezählt und der Plan nicht von FPS Booster „übernommen“.
- Andernfalls wird die ursprüngliche GUID vor dem Aktivieren ins Sitzungsprotokoll geschrieben; danach aktiviert **WIEDERHERSTELLEN**, das Beenden oder die Wiederherstellung genau diesen Plan erneut (auch einen benutzerdefinierten Plan). Alte Sitzungsprotokolle ohne GUID fallen auf **Ausgewogen** (Balanced) zurück.
- Die Software erstellt, dupliziert oder löscht keine Pläne.

> Auf manchen Laptops (Modern Standby) wird „Höchstleistung“ nicht angeboten. Du kannst „Ultimative Leistung“ einmalig mit `powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61` erstellen und FPS Booster danach neu starten.

### Speicherbereinigung (`src/optimizer/memory.rs`)

- `clean_background_memory(exclude_exe)` reduziert das Working Set von Hintergrundprozessen mit **`EmptyWorkingSet`**, ohne je einen Prozess zu schließen.
- Nur Prozesse mit mindestens **64 MiB** Working Set werden reduziert: Darunter gibt es nichts Messbares zu gewinnen.
- Werden immer ignoriert: das Zielspiel, FPS Booster selbst, kritische Systemprozesse (`System`, `Registry`, `csrss.exe`, `lsass.exe`, `dwm.exe` usw.), interaktive Shells (`explorer.exe`, `StartMenuExperienceHost.exe`, `ShellExperienceHost.exe`, `SearchHost.exe`, `ApplicationFrameHost.exe`) und Anti-Cheat-Komponenten.
- Der Name der ausführbaren Datei wird nach dem Öffnen jedes Prozesses geprüft (PID-Wiederverwendung).
- **Der Gewinn ist eine Schätzung.** Der angezeigte Wert ist die Summe der Working-Set-Reduzierungen, die vorher/nachher mit `GetProcessMemoryInfo` gemessen wurden. Gemeinsame Seiten können in mehreren Prozessen gezählt werden, und Windows kann Seiten aus der Standby-Liste oder der Auslagerungsdatei neu laden. Der Bericht zeigt zusätzlich den **verfügbaren physischen Speicher vorher → nachher** (`GlobalMemoryStatusEx`), den du im Task-Manager prüfen kannst.
- Verweigerte Zugriffe werden gezählt; andere zugängliche Prozesse werden normal behandelt. Ein Fehler wird nur zurückgegeben, wenn nichts reduziert werden konnte, einige Zugriffe verweigert wurden und kein Prozess wegen zu geringer Größe übersprungen wurde.

### Wiederherstellung nach erzwungenem Beenden (`src/optimizer/session.rs`)

- Der minimale Zustand wird **vor** jeder Änderung (Write-Ahead) in `%LOCALAPPDATA%\FPSBooster\session.txt` geschrieben. Kann das Protokoll nicht geschrieben werden, wird die Optimierung übersprungen: Ohne Wiederherstellungspunkt wird keine Änderung vorgenommen.
- Die Datei enthält nur: Version, Name des Zielprozesses, vorherige Prioritätsklasse, Kennzeichen für aktive Energie und die GUID des ursprünglichen Energieplans. Das aktuelle Format ist Version 2; Protokolle der Version 1 werden weiterhin gelesen.
- Schreibvorgänge sind atomar: eine temporäre Datei im selben Ordner, `sync_all`, dann Umbenennen. Symbolische Links und Reparse Points werden für den Ordner und die Datei abgelehnt. Der Datenordner wird mit `SHGetKnownFolderPath(FOLDERID_LocalAppData)` ermittelt; es gibt keinen Rückfall auf `%TEMP%`.
- Nach vollständiger Wiederherstellung wird die Datei gelöscht.
- **Beim nächsten Start nach erzwungenem Beenden** (Task-Manager, Absturz, Stromausfall) erkennt FPS Booster die Datei und:
  1. reaktiviert den ursprünglichen Energieplan;
  2. setzt die ursprüngliche Prioritätsklasse zurück, wenn das Ziel noch läuft (andernfalls gilt die Priorität als wiederhergestellt);
  3. zeigt das Wiederherstellungsbanner und protokolliert den Vorgang;
  4. löscht die Datei, wenn alles erfolgreich war. Bei teilweisem Fehler bleibt die Datei für einen erneuten Versuch beim nächsten Start erhalten und das Banner wird als Warnung angezeigt.
- Eine Datei, die unlesbar, zu groß oder aus einer nicht unterstützten Version ist, wird **nicht gelöscht**: Sie wird in `session.bad` umbenannt (oder `session.bad.<timestamp>`, wenn dieser Name bereits existiert) und eine Warnung wird angezeigt. Aus einer ungültigen Datei wird keine automatische Wiederherstellung durchgeführt.
- Die Datei bleibt lokal auf dem Rechner und wird nie über das Netzwerk gesendet.

### Sitzungsbericht

- Nach jedem Boost fasst eine Karte **Bericht zum letzten Boost** zusammen: Ziel, Bereitschaftsbewertung vorher → nachher, CPU-Priorität, Energieplan (mit vorherigem Plan), reduziertes Working Set mit verfügbarem Speicher vorher → nachher; eine Ergebniszeile erscheint, wenn nichts angewendet wurde.
- Der Bericht wird aus neutralen Daten aufgebaut; ein Sprachwechsel stellt ihn neu dar; das nächste **Bericht kopieren** verwendet die neue Sprache.
- Die Schaltfläche **Bericht kopieren** (Copy report) legt teilbaren Text in die Zwischenablage. **Ausblenden** (Hide) klappt die Karte ein; **Bericht anzeigen** (Show report) holt sie zurück. Der Bericht umfasst nur den letzten Boost (WIEDERHERSTELLEN erstellt keinen).
- Der Bericht nennt die Garantien: kein Prozess geschlossen, keine Registry-Änderung, exakte Wiederherstellung verfügbar.

### Voreinstellungen

Vier Schaltflächen füllen die Kontrollkästchen mit einem Klick:

- **Kompetitiv**: CPU-Priorität + Energieplan + RAM-Bereinigung;
- **CPU + RAM**: CPU-Priorität + RAM-Bereinigung, ohne den Energieplan zu ändern;
- **Nur Energie**: nur Hochleistungs-Energieplan;
- **Nur RAM**: nur Reduzierung des Working Set.

Die Optionen bleiben während eines Vorgangs und bei aktivem Boost gesperrt, um inkonsistente Zustände zu vermeiden.

### Gespeicherte Einstellungen (`src/settings.rs`)

- Zielspiel, die drei Optionsfelder und Auto-Boost werden in `%LOCALAPPDATA%\FPSBooster\settings.txt` gespeichert (Format `key=value`, `version=1`).
- Die Datei wird mit einem Limit von 1 KiB gelesen und atomar geschrieben (temporäre Datei, `sync_all`, Umbenennen) über denselben sicheren Speicher wie das Sitzungsprotokoll; Links und Reparse-Punkte werden abgelehnt.
- Eine fehlende oder nicht unterstützte Version liefert die Standardwerte (CPU-Priorität, Energieplan und RAM-Bereinigung aktiviert; Auto-Boost aus). Ungültige Werte werden ignoriert, und ein gespeichertes Ziel wird wie jeder Prozessname validiert.
- Kann die Datei nicht geschrieben werden, wird eine Warnung protokolliert und die App behält die Auswahl der aktuellen Sitzung.
- Nur Einstellungen werden gespeichert: Der aktive Boost-Zustand bleibt in `session.txt`, das die exakte Wiederherstellung steuert.

### Planvorschau und projizierte Bewertung

- Im Leerlauf zeigt die Karte Optimierungen **Was sich ändert**: CPU-Priorität (`Ziel → hohe Priorität`, bereits hoch oder übersprungen bei einem geschützten Spiel), Energieplan (Wechsel, bereits optimiert oder übersprungen, wenn kein Hochleistungsplan installiert ist) und RAM-Bereinigung (Schätzung, keine App wird geschlossen).
- Die Aktionsleiste zeigt **Nach dem Boost: X / 100 Punkte (+N)** nur für deterministische Kriterien: `+15`, wenn das Zielspiel läuft, nicht geschützt und nicht bereits hoch priorisiert ist, und `+20`, wenn ein Hochleistungsplan installiert und nicht aktiv ist. Speicher- und Prozessanzahl-Punkte werden nie projiziert.
- Tastenkürzel: `Ctrl+B` boostet, `Ctrl+R` stellt wieder her, `F5` aktualisiert. Sie werden ignoriert, solange ein Textfeld den Fokus hat oder ein Vorgang läuft. Beim Überfahren einer deaktivierten BOOSTEN-Schaltfläche wird erklärt, was fehlt.

---

## Verwendung

### Manueller Boost

1. Starte das Spiel.
2. Starte FPS Booster und bestätige die UAC-Abfrage.
3. Wähle bei Bedarf die Sprache in der Kopfzeile.
4. Suche und wähle den Spielprozess (z. B. `cs2.exe`). Mit **Kein Ziel** (No target) hebst du die Auswahl auf.
5. Aktiviere die gewünschten Optimierungen (oder klicke auf eine Voreinstellung). Der Bereich „Was sich ändert“ und die projizierte Bewertung werden aktualisiert; klicke auf **BOOSTEN** (BOOST) oder drücke `Ctrl+B`.
6. Lies Bereitschaftsbewertung und Sitzungsbericht: Jeder Schritt zeigt `OK` oder `FEHLER` im Protokoll.
7. Klicke auf **WIEDERHERSTELLEN** (RESTORE) oder drücke `Ctrl+R`, oder schließe die App, um zur ursprünglichen Prioritätsklasse und zum ursprünglichen Energieplan zurückzukehren.

### Automatischer Boost (Wächter)

1. Wähle das Zielspiel und die gewünschten Optionen.
2. Aktiviere **Auto-Boost (Wächter)**. Das Protokoll bestätigt die Überwachung. Ziel, Optionen und Auto-Boost werden gespeichert und beim nächsten Start wiederhergestellt.
3. Starte das Spiel: Der Boost wird automatisch angewendet.
4. Schließe das Spiel: FPS Booster stellt die ursprüngliche Prioritätsklasse und den ursprünglichen Energieplan automatisch wieder her.
5. Um die Überwachung zu beenden, stelle bei Bedarf wieder her und deaktiviere Auto-Boost.

Auto-Boost liest die Prozessliste etwa alle 1,2 s, nur wenn das Kontrollkästchen aktiv ist. Pro Spielstart wird ein Versuch gemacht: Ein Fehler (z. B. Anti-Cheat) führt nicht zu einer Schleife.

---

## Sicherheit, Datenschutz und Grenzen

- **Keine Anti-Cheat-Umgehung.** Eine Zugriffsverweigerung wird protokolliert, nicht erzwungen. Die Listen der durch Vanguard/Easy Anti-Cheat geschützten Spiele sind **nicht vollständig**; sie verbessern nur Fehlermeldungen und die frühe Ablehnung. Ein nicht gelistetes Spiel bleibt genauso geschützt: Die Zugriffsverweigerung wird einfach ohne Anti-Cheat-Namen gemeldet.
- **Kein Echtzeitmodus, kein Schließen von Prozessen, keine Registry-Änderung.**
- Die RAM-Bereinigung ist eine einmalige Aktion: Windows lädt Seiten bei Bedarf nach. Kritische Systemprozesse, interaktive Shells und das Zielspiel werden nie berührt. Der gemeldete Wert ist eine Working-Set-Schätzung; prüfe den verfügbaren Speicher vorher → nachher für einen überprüfbaren Wert.
- Energieplan und CPU-Prioritätsklasse werden beim normalen Beenden wiederhergestellt. Nach einem erzwungenen Beenden stellt das Sitzungsprotokoll sie beim nächsten Start automatisch wieder her. Erfolgt dieser nächste Start nicht, kann der Hochleistungsplan zwischenzeitlich aktiv bleiben: Du kannst in Windows auch manuell „Ausgewogen“ setzen.
- Wurde der ursprüngliche Energieplan zwischenzeitlich gelöscht, schlägt die Wiederherstellung sauber fehl, das Sitzungsprotokoll bleibt erhalten und das Wiederherstellungsbanner meldet den Fehler.
- Wird eine Wiederherstellung der Priorität dauerhaft verweigert (Zugriff verweigert), wird das Ziel nicht mehr verfolgt und eine Warnung erklärt, dass der Prozess seine aktuelle Priorität bis zu seinem Schließen behält. So bleibt WIEDERHERSTELLEN nicht hängen.
- Die Bereitschaftsbewertung ist ein Indikator für den Systemzustand (Ziel, Priorität, Energie, Speicher, Prozesse). Sie ist keine FPS-Messung im Spiel und garantiert keinen FPS-Gewinn.
- **Lokale Dateien:** `%LOCALAPPDATA%\FPSBooster\session.txt` enthält den Namen des Zielprozesses, die vorherige Prioritätsklasse und die GUID des Energieplans; `language.txt` enthält den aus zwei Buchstaben bestehenden Sprachcode; `settings.txt` enthält Zielspiel, Optionsfelder und das Auto-Boost-Flag. Keine dieser Dateien ist verschlüsselt oder signiert. Eine Bearbeitung von `session.txt` kann nur Aktionen anfordern, die die App als Administrator ohnehin ausführt (eine Prioritätsklasse unterhalb von Hoch, ein Wechsel des Energieplans); eine Bearbeitung von `settings.txt` wählt nur Optionen vor. Alle Dateien werden sicher neu erstellt; ungültige Sitzungsprotokolle werden als `session.bad` beiseitegelegt. Siehe [PRIVACY.md](PRIVACY.md).
- **Keine Telemetrie, kein Netzwerkzugriff.**

### Grenzen der Barrierefreiheit

- Das Hauptfenster ist **über AccessKit für Windows UI Automation** verfügbar (die Funktion `accesskit` von eframe): Bildschirmleser können seine Beschriftungen und Bedienelemente finden. Dies wurde **noch nicht mit Narrator oder NVDA geprüft**; Rückmeldungen sind willkommen.
- Die Schaltflächen BOOSTEN und WIEDERHERSTELLEN verwenden dunkelgrüne/dunkelorange Flächen mit weißem Text (Kontrast ≈ 5:1, WCAG AA). Informationstext verwendet 13 px oder mehr; die deaktivierte BOOSTEN-Schaltfläche ist grau mit grauem Text statt leuchtend grün.
- Das Design ist nur dunkel; es gibt kein helles Design und kein Hochkontrast-Design.
- Tastatur: Tab wechselt zwischen Bedienelementen, Enter/Leertaste löst sie aus; `Ctrl+B`, `Ctrl+R` und `F5` starten Boost, Wiederherstellung und Aktualisierung. Eine vollständige Tastaturnavigation und Fokusrahmen sind nicht eigens gestaltet.

---

## Bauen und Testen

Voraussetzungen: Rust **1.95 oder neuer** (die MSRV des Projekts, auch von eframe 0.38.1 benötigt) und unter Windows die MSVC-Build-Tools (Visual Studio Build Tools mit Windows SDK).

```powershell
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --release
```

Die Anwendung entsteht in `target\release\fps-booster.exe`. Windows zeigt beim Start eine UAC-Abfrage.

Die Abhängigkeiten sind in `Cargo.lock` gesperrt (eingecheckt); die CI baut mit `--locked` und Rust 1.95.0. Hauptabhängigkeiten (`Cargo.toml`):

```powershell
cargo add eframe@0.38.1 --no-default-features -F glow,default_fonts,accesskit
cargo add windows@0.101.0 -F Win32_Foundation,Win32_Security,Win32_System_Threading,Win32_System_Diagnostics_ToolHelp,Win32_System_ProcessStatus,Win32_System_Power,Win32_System_Registry,Win32_System_SystemInformation,Win32_System_Com,Win32_UI_Shell,Win32_UI_WindowsAndMessaging,Win32_Globalization
cargo add --build embed-resource@3.0.12
```

Unit-Tests laufen unter Windows (sie rufen Win32-APIs auf und schreiben in einen temporären Ordner): Schwellenwerte der Bewertung, projizierter Gewinn und projizierte Bewertung, Tipp-Sortierung, Parsen/Serialisieren von Sitzungsprotokoll und Einstellungen, atomarer Speicher, Validierung von Prozessnamen und Prioritätsklassen, Anti-Cheat-Ablehnung, Namen der Energiepläne, Vollständigkeit und Platzhalter der 5 Sprach-Tabellen, lokalisierte Darstellung von Bericht und Wiederherstellung.

### Kontinuierliche Integration

- `.github/workflows/ci.yml` läuft bei Pushes auf `main`, bei Pull Requests, manuell und wöchentlich per Zeitplan (nur Audit):
  - Windows-Job: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, Release-Build, danach eine Prüfung des Abhängigkeitsbaums (`cargo tree -e normal` für `x86_64-pc-windows-msvc`, schlägt fehl, wenn eine HTTP-/TLS-/Socket-Bibliothek erscheint).
  - Audit-Job: `cargo audit` über `rustsec/audit-check`, mit `checks: write` und `issues: write`.
- `.github/workflows/windows-release.yml` führt Formatprüfung, Lint und Tests aus, baut mit `--locked --release`, erstellt `SHA256SUMS.txt`, erstellt den Herkunftsnachweis, lädt das Artefakt hoch und veröffentlicht das Release aus dem passenden Abschnitt von `CHANGELOG.md`; ein manueller Lauf ist nur von `main` erlaubt.
- Die Workflows pinnen GitHub Actions per Commit-SHA, verwenden `persist-credentials: false` beim Checkout, halten `contents: read` auf Workflow-Ebene und gewähren `contents: write` nur dem Release-Job. Dependabot beobachtet Cargo und GitHub Actions wöchentlich, gruppiert.
- Runner: `windows-2022` (gepinnt) mit Rust `1.95.0`.

### Administratorrechte (UAC)

- [`assets/app.manifest`](assets/app.manifest) deklariert `requestedExecutionLevel level="requireAdministrator"`, Kompatibilität mit Windows 10/11 und DPI-Awareness.
- [`assets/app.rc`](assets/app.rc) referenziert dieses Manifest als `RT_MANIFEST`-Ressource (ID 1).
- [`build.rs`](build.rs) kompiliert und verlinkt diese Ressource mit `embed-resource`.

Auf einem Windows-Host bricht ein Fehler beim Einbetten des Manifests den Build ab: Es wird keine Binärdatei ohne UAC-Anfrage erzeugt. Beim Kreuzkompilieren von Linux ohne `windres`/`llvm-rc` gibt der Build nur eine Warnung aus (siehe „Kreuzprüfung“).

### Kreuzprüfung (Linux)

```bash
rustup target add x86_64-pc-windows-gnu
cargo check --locked --target x86_64-pc-windows-gnu
cargo clippy --locked --target x86_64-pc-windows-gnu --all-targets -- -D warnings
cargo build --locked --release --target x86_64-pc-windows-gnu
```

Ohne `x86_64-w64-mingw32-windres` oder `llvm-rc` wird das Manifest beim Kreuzkompilieren nicht eingebettet und `build.rs` gibt eine Warnung aus. Mit einem Ressourcenwerkzeug (z. B. llvm-mingw in `PATH`) wird das Manifest kompiliert und ein vollständiger Build kann die `.exe` erzeugen. Unit-Tests brauchen einen Windows-Host (oder Wine); sie laufen in der CI auf `windows-2022`.

---

## Projektstruktur

```text
fps-booster/
├── .github/
│   ├── dependabot.yml        # wöchentliche Cargo- und GitHub-Actions-Updates
│   ├── ISSUE_TEMPLATE/       # Vorlagen für Fehlerbericht, Funktionswunsch, geschütztes Spiel
│   ├── pull_request_template.md
│   └── workflows/
│       ├── ci.yml            # fmt, clippy, Tests, Build, Kein-Netzwerk-Prüfung, cargo audit
│       └── windows-release.yml  # MSVC-Build, Prüfsumme, Herkunftsnachweis, Release
├── assets/
│   ├── app.manifest          # UAC requireAdministrator, DPI, Windows 10/11
│   ├── app.ico               # Mehrgrößen-App-Symbol (16, 32, 48, 256)
│   ├── app.rc                # RT_MANIFEST-, ICON- und VERSIONINFO-Ressourcen
│   ├── icon_64.rgba          # Rohes 64x64-RGBA für Fenstersymbol und Kopfzeilen-Logo
│   └── icon_256.png          # Symbolvorschau für das README
├── src/
│   ├── main.rs               # eframe-Einstiegspunkt, Einzelinstanz, Fenstersymbol
│   ├── settings.rs           # Gespeichertes Ziel, Optionen und Auto-Boost
│   ├── storage.rs            # Bekannter Ordner, atomare Schreibvorgänge, begrenzte Lesezugriffe, Link-Ablehnung
│   ├── i18n/                 # Language-Enum, Schlüssel (+ ALL-Listen), Einstellungsdatei, 5 Tabellen
│   │   └── mod.rs, keys.rs, en_ui.rs, en_msg.rs, fr_ui.rs, fr_msg.rs,
│   │       es_ui.rs, es_msg.rs, de_ui.rs, de_msg.rs, pt_ui.rs, pt_msg.rs
│   ├── ui/
│   │   ├── mod.rs            # eframe::App-Implementierung und Panels
│   │   ├── app.rs            # Zustand, Wiederherstellung, Auto-Boost, Ablaufsteuerung
│   │   ├── cards.rs          # Kopfzeile, Wiederherstellungsbanner, Zielspiel, Bereitschaftsbewertung
│   │   ├── options.rs        # Voreinstellungen, Optionen und Auto-Boost
│   │   ├── controls.rs       # Aktionsschaltfläche, Aktiv-Chips, Bericht und Protokoll
│   │   ├── model.rs          # Neutrale Ergebnisse, Bericht-/Wiederherstellungsdarstellung, Formatierung
│   │   ├── style.rs          # Stile und visuelle Komponenten
│   │   └── worker.rs         # Arbeitsthread (Write-Ahead-Sitzung, Priorität, Energie, RAM)
│   └── optimizer/
│       ├── mod.rs            # Lokalisierte typisierte Fehler, RAII, Win32-Konvertierungen
│       ├── diagnostic.rs     # Bereitschaftsbewertung (reine Bewertungsfunktionen + Tests)
│       ├── process.rs        # Prozesse, Prioritätsklassen, Image-Prüfung, Anti-Cheat
│       ├── power.rs          # Energiepläne, gespeicherte ursprüngliche GUID
│       ├── memory.rs         # Working-Set-Reduzierung und verfügbarer Speicher vorher/nachher
│       └── session.rs        # Versioniertes Sitzungsprotokoll, atomarer Speicher, Quarantäne
├── build.rs                  # Integration von UAC-Manifest, Symbol- und Versionsressourcen
├── tools/
│   └── make_icon.py          # Erzeugt die Symboldateien (ohne Fremdbibliothek)
├── Cargo.toml / Cargo.lock   # gesperrte Abhängigkeiten (Rust 1.95)
├── CHANGELOG.md              # Versionsverlauf
├── SECURITY.md               # private Meldung von Sicherheitslücken, API-Audit-Karte
├── PRIVACY.md                # keine Datenerfassung, Liste lokaler Dateien
├── CONTRIBUTING.md           # Build, Prüfungen, i18n-Regeln
├── LICENSE                   # MIT
├── README.md                 # Englisch
├── README.fr.md              # Français
├── README.es.md              # Español
├── README.de.md              # Deutsch
└── README.pt.md              # Português
```

## Changelog und Lizenz

- [CHANGELOG.md](CHANGELOG.md) listet die Änderungen in v0.1.0, v1.3.1, v1.3.0, v1.2.0, v1.1.0 und v1.0.0 auf.
- Sicherheitsprobleme: siehe [SECURITY.md](SECURITY.md). Öffne für eine Sicherheitslücke kein öffentliches Issue.
- Beiträge: siehe [CONTRIBUTING.md](CONTRIBUTING.md).
- Lizenz: [MIT](LICENSE).
