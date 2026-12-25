[![yPadder – Controllerbelegung unter Windows](https://raw.githubusercontent.com/Atrixo/yPadder/main/docs/media/banner.png)](https://atrixo.github.io/yPadder/)

# yPadder

Steuere Spiele und Programme unter Windows mit deinem Controller. Mit der Vorlage **Ego-Shooter** bewegst du dich per linkem Stick wie mit **WASD**, der rechte Stick übernimmt die Maus und **A** die Leertaste. Beim Fensterwechsel kann yPadder automatisch ein anderes Profil laden.

[English](README.md) · [Handbuch](docs/Handbuch.md) · [Controller-Kompatibilität](docs/Compatibility.de.md) · [Hardwareprüfung](docs/Hardware.de.md) · [Projektziele](VISION.de.md)

## Downloads für Windows x64

**[EXE-Setup v2.1.0](https://github.com/Atrixo/yPadder/releases/download/v2.1.0/yPadder_2.1.0_x64-setup.exe)** · [MSI](https://github.com/Atrixo/yPadder/releases/download/v2.1.0/yPadder_2.1.0_x64_en-US.msi) · [Portable ZIP](https://github.com/Atrixo/yPadder/releases/download/v2.1.0/yPadder_2.1.0_x64-portable.zip) · [Aktuelle Version](https://github.com/Atrixo/yPadder/releases/latest)

Du benötigst die Microsoft Edge WebView2 Runtime. **Die Pakete sind unsigniert.** Windows kann beim ersten Start warnen. Vergleiche vor dem Öffnen die [SHA-256-Prüfsumme](docs/Handbuch.md#einrichtung) mit [SHA256SUMS.txt](https://github.com/Atrixo/yPadder/releases/download/v2.1.0/SHA256SUMS.txt). Die Prüfsumme bestätigt die Übereinstimmung der Dateien. Sie weist keine Herausgeberidentität nach.

[Installation mit Scoop](https://github.com/Atrixo/scoop-bucket)

## Erste Schritte

Die [30-Sekunden-Demo (MP4, Englisch)](https://atrixo.github.io/yPadder/yPadder-demo.mp4) zeigt dir mit simulierten Eingaben, wie du ein Profil erstellst, die Belegung für WASD und die Leertaste prüfst und den rechten Stick einstellst.

1. Verbinde den Controller und starte yPadder. Die Oberfläche startet standardmäßig auf Englisch. Wähle **Settings → General → Appearance → Language → Deutsch**.
2. Schalte **Mapping** aus. Erstelle unter **Vorlagen** ein eigenes Profil oder wähle **Xpadder importieren**.
3. Überprüfe die Belegung unter **Einstellungen → Diagnose → Eingabetest**. Schalte das Mapping anschließend im Editor ein.
4. Zum Stoppen drücke **Strg+Alt+Pause** oder halte **View + Menu** eine Sekunde lang gedrückt. Die Tastenkombination kann das Mapping wieder einschalten. Prüfe deshalb zuerst den Schalter.

[Editor](https://raw.githubusercontent.com/Atrixo/yPadder/main/docs/media/editor.png) · [Vorlagen](https://raw.githubusercontent.com/Atrixo/yPadder/main/docs/media/templates.png) · [Diagnose](https://raw.githubusercontent.com/Atrixo/yPadder/main/docs/media/diagnostics.png) · [Kurzdemo der Stick-Kurven](https://raw.githubusercontent.com/Atrixo/yPadder/main/docs/media/curves.gif) mit simulierten Eingaben in der englischen Browseransicht.

**Experimentell** sind Gyro, Flick Stick, Touch-Gesten, DualSense-Effekte und die Ausgabe über ein oder zwei virtuelle Xbox-360-Controller. Die DualSense-Effekte sind anfangs ausgeschaltet. Für virtuelle Controller brauchst du SDL3 und einen bereits installierten [ViGEmBus](https://docs.nefarius.at/projects/ViGEm/End-of-Life/). Der Treiber wird nicht mehr gepflegt. yPadder installiert keine Treiber. Für Tastatur und Maus brauchst du ihn nicht.

## Controller prüfen

Unter **Einstellungen → Diagnose** gibt es drei Ansichten.

- **Übersicht** zeigt Rohwerte, Geräte, Verbindung und Akkustand, soweit der Treiber sie meldet. Bei Bluetooth kann yPadder den zuletzt von Windows gemeldeten Akkustand anzeigen. Der Wert kann verzögert sein. Bei unterstützten Geräten hilft **Kurz vibrieren**, gleich aussehende Controller zu unterscheiden. Ohne eindeutige Kennung gelten Auswahl und Kalibrierung für den Steckplatz. Prüfe beides, wenn du den Controller wechselst.
- **Eingabetest** zeigt die letzten 30 Sekunden. Pausiere die Ansicht und gehe mit den Pfeiltasten durch die Messungen. Vergleiche Rohwerte, Profil, Ebene und Aktionen mit der Ausgabe. Bei ausgeschaltetem Mapping berechnet yPadder eine Vorschau ohne Eingaben zu senden. Eine Annahme durch Windows sagt noch nichts darüber aus, ob das Spiel die Eingabe verarbeitet hat.
- **Konflikte** prüft unter anderem doppelte Belegungen, mögliche Doppelverbindungen, weitere laufende Mapper und abweichende Administratorrechte. Ein laufendes Programm allein belegt keinen Konflikt. Teste die vorgeschlagenen Änderungen einzeln.

### Kalibrieren

Wähle unter **Einstellungen → Kalibrierung** den **Hardwaretest**. Halte Maus oder Tastatur bereit, da während der Messung die Ausgabe und die Navigation per Controller pausieren. Prüfe die Tasten, lege den Controller für die Ruhemessung ab und bewege danach beide Sticks am Rand entlang. Drücke beide Trigger ganz durch. Vergleiche in der Vorschau Rohwerte und korrigierte Werte, bevor du speicherst.

Die Korrektur liegt in `%APPDATA%\yPadder\calibration.json` und gilt für alle Profile des jeweiligen Controllers. Die Totzonen im Profil wirken zusätzlich. **Zurücksetzen** entfernt die Gerätekorrektur.

## Profilwechsel und Wiederherstellung

Unter **Einstellungen → Auto-Profile → Wechselprotokoll** siehst du die letzten 100 Entscheidungen bei aktiven Auto-Profilen. Die Liste enthält den Programmnamen, die passende Regel oder das Standardprofil und den Grund für einen Wechsel oder eine Wartezeit. Fenstertitel und Programmpfade werden im Protokoll nicht gespeichert. Das Protokoll lässt sich leeren und bleibt wie der Eingabeverlauf nur im Arbeitsspeicher.

Vor dem Überschreiben und Löschen legt yPadder die vorherige Version in `%APPDATA%\yPadder\profiles\.backups` ab. Pro Profil bleiben bis zu 30 Stände erhalten. Schlägt die Sicherung fehl, bleibt das Original erhalten. Unter **Einstellungen → Sicherungen** kannst du eine Version als neues Profil öffnen, auch nach dem Löschen des Originals. Beim aktuell geöffneten Profil kannst du den Stand nach Bestätigung direkt wiederherstellen und die Änderung mit Strg+Z zurücknehmen.

## Belegungen und Profile organisieren

Ziehe eine belegte Taste mit der Maus auf eine freie Taste, um ihre Belegungen auf der angezeigten Ebene zu verschieben. Bei einem belegten Ziel tauschen beide Tasten ihre Belegungen. Mit gedrückter Strg-Taste kopierst du sie. Vor dem Überschreiben fragt yPadder nach. Strg+Z macht den gesamten Schritt rückgängig. Bei Sticks werden die vier Richtungsbelegungen übertragen. Mausmodus und Sensoreinstellungen bleiben am ursprünglichen Stick.

Der Stern neben einem Profil markiert es als Favorit. Der Stern in der Überschrift filtert die Liste. Über das Ordnersymbol kannst du einen Ordner wählen oder einen Namen eingeben. Leere den Namen, um das Profil aus der Gruppe zu nehmen. Die Suche findet Profile und Ordner. Ordner sind Gruppen in der Seitenleiste. Die Dateien bleiben am selben Ort, sodass automatische Regeln und Sicherungen erhalten bleiben.

### Zusätzliche Auslöser

- **Loslassen** löst beim Freigeben der Taste aus. **Dreifachtipp** wartet auf drei schnelle Tastendrücke. Bei mehreren Tipparten kann die kürzere Aktion erst nach Ablauf der Erkennungszeit feststehen.
- Eine **Tastenfolge** besteht aus zwei bis vier nacheinander gedrückten Tasten. Der maximale Abstand ist einstellbar. Bei einer Kombination hältst du dagegen die Zusatztaste während des Tastendrucks.
- Für unterschiedliche **Druckdauern** kannst du Zeitfenster in Millisekunden definieren. Beim Loslassen entscheidet die erreichte Dauer.
- Auf LT und RT lassen sich Bereiche in Prozent vergeben. Bei 10–40, 40–80 und 80–100 % gehört 40 % bereits zum zweiten und 100 % noch zum letzten Bereich.
- Bei Turbo und Mausrad kannst du die erste Wiederholung verzögern. Mit zyklischer Auswahl wechselt jede Aktivierung zum nächsten Ausgabeeintrag.

### Im Spiel

Unter **Einstellungen → Allgemein → Im Spiel** kannst du Profil und Ebene in einer Bildschirmecke anzeigen und Ebenenwechsel mit einem kurzen Vibrationsimpuls bestätigen. Die Anzeige liegt als separates Fenster über dem Spiel. Verwende den randlosen Fenstermodus, falls sie im exklusiven Vollbild nicht sichtbar ist. Eine Vibration lässt sich auf unterstützten Geräten auch als Belegung mit eigener Stärke und Dauer hinzufügen.

Öffne **Radialmenüs** in der Kopfzeile des Editors. Wähle eine Menütaste, einen Stick und die Aktionen der Sektoren. Halte die Menütaste bei aktivem Mapping gedrückt, lenke den Stick in die gewünschte Richtung und lass die Taste los. Zentriere den Stick oder drücke die rechte Aktionstaste (Xbox B), um abzubrechen.

## Mehrspieler

Unter **Einstellungen → Allgemein → Mehrspieler** kannst du mehrere Controller gleichzeitig verwenden. Lege für jeden Spieler ein Profil an, etwa WASD für Spieler 1 und Pfeiltasten für Spieler 2. Weise es dem jeweiligen Gerät zu und aktiviere das Mapping. Geräte ohne Zuordnung bleiben im Mehrspielermodus inaktiv. Die Auswahl des aktiven Controllers bestimmt weiterhin, welchen Controller du in der Diagnose siehst.

Jeder Spieler behält seine eigenen Ebenen und seinen eigenen Zustand. Wenn beide dieselbe Ausgabetaste halten, bleibt diese bis zum letzten Loslassen gedrückt. Tastatur und Maus sind gemeinsame Windows-Geräte. Für getrennte Spieler muss das Zielspiel passende Tastenbereiche unterstützen. Beim Trennen werden Ausgaben freigegeben. Lass beim Wiederanschließen alle Tasten los und zentriere die Sticks.

## Xpadder und eigene Controllerbilder

- **Xpadder importieren** öffnet die Vorschau einer `.xpadderprofile`-Datei. Wähle das Set für die Basis. Die übrigen Sets werden als Ebenen übernommen. Prüfe den Kompatibilitätsbericht und importiere in ein neues Profil.
- **Profilaktionen → Xpadder-Profil exportieren** zeigt vor dem Speichern an, was sich übertragen lässt. Du kannst die aktuelle Belegung ausgeben oder bei importierten Profilen die unveränderte Originaldatei speichern. Xpadder kann nicht alle yPadder-Funktionen darstellen.
- **Profilaktionen → Controller-Layout** öffnet den Layout-Editor. Lade ein eigenes Bild (PNG, JPEG, BMP oder WebP), platziere die Tasten und beschrifte sie. Die Pfeiltasten verschieben ein Element um einen Pixel, mit Umschalt um zehn. Die Zuordnung gilt für den aktiven Controller. Ohne Gerät bearbeitest du die gemeinsame Standardansicht.
- Der Layout-Editor liest und schreibt `.xpaddercontroller` mit einem Bild von 512 × 256 Pixeln. Tasten 1–10 folgen der XInput-Zuordnung. Zusätzliche Tasten 11–32 lassen sich bei separat erkannten Eingängen in der Gerätezuordnung verbinden. Gyro und Touchpad bleiben yPadder-spezifisch.

## Portabler Modus

Beende zuerst eine laufende yPadder-Instanz. Entpacke die **portable ZIP** vollständig in einen beschreibbaren Ordner und starte `yPadder.exe`. Die leere Datei `yPadder.portable` neben der EXE aktiviert den Modus beim Start. Unter **Einstellungen → Allgemein** erscheint ein entsprechender Hinweis.

Profile, Sicherungen, Kalibrierung, Einstellungen, Layouts und WebView2-Daten liegen unter `Data` neben der EXE. Der Windows-Autostart bleibt unverändert. Um vorhandene Profile zu übernehmen, kopiere bei geschlossener App den Ordner `%APPDATA%\yPadder\profiles` nach `Data\profiles`. Bei einem manuellen Update ersetze nur die Programmdateien. Bewahre `Data` auf.

## Spiele und Vorlagen

Unter **Vorlagen** kannst du dir die Belegung vorab ansehen und daraus ein eigenes Profil anlegen. Die zehn Vorlagen decken Windows, Medien, fünf Genres sowie Minecraft Java Edition, Stardew Valley und Terraria ab. Prüfe im Spiel, ob dessen Tastaturbelegung noch den Standardwerten entspricht.

**Steam-Spiele** liest die lokal installierten Spiele aus den Steam-Bibliotheken. Cover und Symbole stammen aus dem lokalen Cache. Ein Klick auf **Über Steam starten** übergibt das Spiel an Steam. Weise dem Spiel ein Profil zu und aktiviere **Auto-Profile** für den Wechsel beim Fensterwechsel. Explizite Programmregeln haben Vorrang. Ein fixiertes Profil oder feste Zuweisungen im Mehrspielermodus bleiben aktiv.

Der **Couch-Modus** zeigt Spiele, Profile und Favoriten im Vollbild. Navigiere mit Steuerkreuz oder Pfeiltasten, bestätige mit A oder Eingabe und gehe mit B oder Esc zurück. Die Schultertasten oder Bild auf und Bild ab wechseln den Bereich. Y oder F schaltet einen Profilfavoriten um. Die Buchstaben beziehen sich auf das Xbox-Layout. Solange die Ansicht den Fokus hat, pausiert die Ausgabe. Lass beim Wechsel ins Spiel alle Tasten und Sticks los.

## Updates

Unter **Einstellungen → Allgemein → Updates** kannst du die neueste stabile Version einmalig oder automatisch beim Start und alle 24 Stunden abfragen. Die automatische Suche ist anfangs ausgeschaltet. Öffentliche Downloads funktionieren ohne Anmeldung. Die optionale GitHub CLI für private Releases findest du unter **Updates → Erweitert**. Die Option gilt auch für die Profilbibliothek. Schalte sie für öffentliche Downloads aus. Lies die englischen Versionshinweise, bevor du die Installation bestätigst. Profile und Gerätedaten werden dabei nicht übertragen.

Bestätige die Installation bei ausgeschaltetem Mapping ohne Administratorrechte. Schließe vorher Kalibrierung und Bildschirmtastatur. yPadder prüft Paketname, Größe und SHA-256 anhand der [Release-Daten von GitHub](https://docs.github.com/en/rest/releases/assets). Diese Prüfung ersetzt keine Codesignatur. Bei einer installierten Version startet das EXE-Setup. Für eine verwaltete MSI-Installation kannst du die MSI manuell beziehen. Im portablen Modus ersetzt yPadder nur die EXE und bewahrt die vorherige Fassung unter `Data\previous.exe` auf. Starte die App danach neu. Für die aktualisierte Offline-Dokumentation entpacke die neue ZIP separat.

## Profilbibliothek

Die Bibliothek enthält 20 Spielprofile. Die Prüfung in den Spielen steht für alle 20 noch aus. Suche in der Profilbibliothek nach einem Spiel, prüfe die Belegungen und speichere eine eigene Kopie. Die mitgelieferten Profile funktionieren offline. Die manuelle Aktualisierung lädt den [Katalog](https://github.com/Atrixo/yPadder/blob/main/library/games.json) aus dem Repository. Der öffentliche Katalog ist ohne Anmeldung verfügbar.

Zum Teilen exportierst du ein Profil als TOML-Datei und gibst die Datei selbst weiter. Prüfe eigene Namen, Makros und Tastenfolgen vor dem Weitergeben. Übernimm fremde Profile erst nach Kontrolle der Vorschau. Die App veröffentlicht keine Profile automatisch.

## Aufbau

| Pfad | Inhalt |
|---|---|
| `crates/yp-formats` | Eigene Dateiformate sowie Import und Export von `.xpadderprofile` und `.xpaddercontroller` |
| `crates/yp-input` | Controller-Eingabe: `Backend`-Trait, SDL3-Backend (Xbox, DualSense, DualShock 4, Switch Pro, 8BitDo …) mit XInput als Rückfallebene, Hotplug, Rumble, normalisierte Werte (Sticks −1…1, Trigger 0…1) |
| `crates/yp-model` | Gemeinsame Typen: Controller-Zustand, Mapping (Control → Outputs), Ausgabeereignisse |
| `crates/yp-output` | Tastatur und Maus über SendInput (Scancodes), lässt beim Beenden alles los |
| `crates/yp-engine` | Mapping-Engine als reine Funktion: Deadzones, Diagonalen, Maus mit Subpixeln, Mausrad |
| `crates/yp-cli` | Profil mit `ypadder run <profil.xpadderprofile>` ohne Oberfläche ausführen |
| `crates/yp-autoprofile` | Vordergrundfenster beobachten, Auto-Profil-Regeln, Erkennung von Programmen mit Administratorrechten |
| `app/` | Desktop-App: Tauri 2 + Svelte 5 + TypeScript |
| `tools/` | Hilfsskripte für Release-Pakete und Signierung |

## Entwicklung

Zum Bauen brauchst du Rust ab 1.92, Node.js 22.x ab 22.12, WebView2, CMake ab 3.24 und die MSVC-C++-Buildtools. Beim ersten Build wird SDL3 aus dem Quellcode kompiliert.

Findet CMake keine Visual-Studio-Installation mit C++-Werkzeugen, den Generator vorgeben, z. B. in PowerShell: `$env:CMAKE_GENERATOR = 'Visual Studio 16 2019'`. Ohne SDL3 baut `cargo build --no-default-features -p yp-input` nur das XInput-Backend.

```powershell
cargo test --workspace --locked
```

```powershell
npm ci --prefix app
npm run tauri --prefix app -- dev
```

Die automatisierten Oberflächentests laufen in Chromium mit der Browser-Demo und simulierten Controller-Ereignissen. Die Rust-Tests prüfen die Tauri-Befehle auch über die IPC-Schnittstelle. Für die Prüfung mit einem angeschlossenen Controller gibt es [TESTING.de.md](TESTING.de.md).

```powershell
Set-Location app
npm ci
npx playwright install chromium --only-shell
npm run check
npm run test:ui
```

## Weitere Werkzeuge

Mit diesem Befehl startest du ein Xpadder-Profil direkt. Strg+C beendet das Programm. Halte View + Menu eine Sekunde lang gedrückt, um zu pausieren.

```powershell
cargo run -p yp-cli -- run pfad/zum/profil.xpadderprofile
```

Der Eingabemonitor zeigt Achsen, Trigger und Tasten live. Mit `r` schaltest du Rumble um, mit `q` beendest du den Monitor.

```powershell
cargo run -p yp-input --example monitor
```

## Sprachen

Wähle die Sprache unter **Einstellungen → Allgemein → Darstellung → Sprache**. Deutsch ist die Quellsprache.

- Frontend: Texte stehen als `` tr`…` `` im Code; die englischen Entsprechungen liegen in `app/src/lib/i18n.en.ts`, Schlüssel ist der deutsche Text mit `{0}`, `{1}` für eingesetzte Werte. Fehlt ein Eintrag, erscheint der deutsche Text.
- Rust: `yp_model::i18n::tr("deutsch", "english")` und `trf!` für Texte mit eingesetzten Werten.

## Release

Dieser Befehl erzeugt das NSIS-Setup und die MSI unter `target/release/bundle`.

```powershell
npm run tauri --prefix app -- build
```

Für ein Release aktualisierst du die Versionen in Cargo, Tauri und npm samt Lockdateien und die Downloadlinks. Lege die Versionshinweise in `docs/releases/vX.Y.Z.md` ab. Nach dem Merge startet der passende Tag den [Release-Workflow](https://github.com/Atrixo/yPadder/actions/workflows/release.yml). Prüfe Pakete, Abhängigkeitsliste und SHA-256-Prüfsummen im Entwurf vor der Veröffentlichung. Ein [Build mit vertrauenswürdigem Codesignaturzertifikat](docs/Signierung.md) ist separat vorbereitet.

## Lizenz

Für yPadder kannst du zwischen der [MIT-Lizenz](LICENSE-MIT) und der [Apache-Lizenz 2.0](LICENSE-APACHE) wählen. Beachte die [Hinweise zu Drittanbietern](THIRD-PARTY-NOTICES.txt).
