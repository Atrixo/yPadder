# yPadder 2.1.0 für Windows

Deutsch · [English guide](Guide.md)

Mit yPadder steuerst du Programme, die Tastatur oder Maus erwarten, mit einem Gamepad. In einem **Profil** legst du fest, welche Taste welche Aktion auslöst. Der Schalter **Mapping** bestimmt, ob yPadder diese Aktionen an Windows sendet. Beim Bearbeiten kannst du das Mapping ausschalten und die Reaktion in der Diagnose prüfen.

**Um die Ausgabe sofort anzuhalten**, drücke bei aktivem Mapping **Strg+Alt+Pause** oder halte **Ansicht + Menü** eine Sekunde lang. Das sind die Standardeinstellungen. yPadder schaltet das Mapping aus und gibt gehaltene Ausgaben frei. Nochmaliges Auslösen schaltet es wieder ein. Prüfe deshalb zuerst den Schalter, falls du unsicher bist. Alternativ kannst du im Infobereich der Taskleiste mit der rechten Maustaste auf yPadder klicken und **Mapping aktiv** abwählen.

## Wegweiser

- [Einrichtung](#einrichtung) · [Schnellstart](#schnellstart) · [Controller und Kalibrierung](#controller-und-kalibrierung)
- [Profile und Vorlagen](#profile-und-vorlagen) · [Belegungen und Auslöser](#belegungen-und-auslöser) · [Ebenen und Makros](#ebenen-und-makros)
- [Sticks und Sensoren](#sticks-und-sensoren) · [Bildschirmtastatur und Spielanzeige](#bildschirmtastatur-und-spielanzeige) · [Eigene Layouts und Xpadder](#eigene-layouts-und-xpadder)
- [Automatischer Profilwechsel](#automatischer-profilwechsel) · [Mehrspieler](#mehrspieler) · [Steam und Couch-Modus](#steam-und-couch-modus)
- [Sicherungen und Umzug](#sicherungen-und-umzug) · [Updates](#updates) · [Datenschutz](#datenschutz)
- [Fehlersuche](#fehlersuche) · [Tastenkürzel](#tastenkürzel) · [Kommandozeile](#kommandozeile)

## Einrichtung

[Lade das Windows-Paket herunter](https://github.com/Atrixo/yPadder/releases/latest) und speichere auch die zugehörige Datei `SHA256SUMS.txt`.

Die Desktop-App benötigt Windows x64 und die Microsoft Edge WebView2 Runtime. Halte für die Einrichtung Maus oder Tastatur bereit. Beende eine bereits laufende Ausgabe von yPadder über das Tray-Menü **Beenden**, bevor du zwischen Installation und portabler Version wechselst. Ein zweiter Start steuert die laufende Instanz.

Die regulären Pakete bis einschließlich v2.1.0 sind unsigniert. Windows kann beim ersten Start warnen. Prüfe die Herkunft des Downloads und vergleiche seine SHA-256-Prüfsumme mit `SHA256SUMS.txt` derselben Veröffentlichung. In PowerShell kannst du sie mit `Get-FileHash -Algorithm SHA256 -LiteralPath ".\Dateiname.zip"` berechnen. Ersetze den Beispielnamen durch den tatsächlichen Dateinamen. Verwende das Paket bei einer Abweichung nicht.

| Variante | Vorgehen | Datenordner |
|---|---|---|
| Installiert | Verwende das EXE-Setup oder das MSI-Paket. Starte yPadder anschließend über Windows. | `%APPDATA%\yPadder` |
| Portabel | Entpacke die ganze ZIP in einen beschreibbaren Ordner. Lass `yPadder.portable` neben `yPadder.exe` liegen und starte diese EXE. | `Data` neben der EXE |

Die portable Ausgabe zeigt unter **Einstellungen → Allgemein** einen Hinweis. Sie ändert den Windows-Autostart nicht. Fehlt die Markierungsdatei beim Start, verwendet die App den normalen Datenordner. Das kann wie ein Verlust der Profile wirken.

Ohne gespeicherte Sprachwahl startet yPadder auf Englisch. Wähle **Settings → General → Appearance → Language → Deutsch** für die deutsche Oberfläche. Die Option **Wie Windows** musst du nach dem Umstieg einmal neu wählen, da frühere Versionen dafür keinen Wert gespeichert haben. Der Sprachwechsel lädt die Oberfläche neu. Sichere offene Dialogentwürfe vorher. **Schließen minimiert in den Tray** und **Mapping beim Start einschalten** sind anfangs aktiv. Entscheide, ob das letzte Profil beim nächsten Start sofort wirken soll. **Mit Windows starten** richtet bei der installierten Ausgabe den minimierten Start ein.

## Schnellstart

Für die Beispiele gelten die Xbox-Beschriftungen. A bezeichnet die untere, B die rechte Aktionstaste. Bei anderen Controllern orientierst du dich an der Position und der Beschriftung in yPadder.

1. Schließe das Gamepad an und drücke eine Taste. Prüfe links, welches Gerät ausgewählt ist. Schalte **Mapping** aus, falls es bereits aktiv ist.
2. Öffne **Einstellungen → Notfall**. Prüfe den Notfall-Schalter und das registrierte Kürzel. Hat die Tastatur keine Pause-Taste, wähle **Aufnehmen** und eine freie Kombination.
3. Wähle **+ Neues Profil**, gib `Schreibtest` ein und bestätige mit Eingabe. Alternativ beginnst du auf der Startseite mit **+ Leeres Profil**.
4. Wähle auf dem Pad **A**, klicke rechts auf **+ Taste** und drücke `K` auf der Tastatur. Die Belegung erscheint am Pad. Änderungen im Editor werden automatisch gespeichert.
5. Öffne **Einstellungen → Diagnose → Eingabetest**. Drücke A kurz. Du solltest den Tastendruck und K in der Vorschau sehen. Kehre zum Editor zurück.
6. Schalte **Mapping** ein. Öffne ein leeres Textdokument und drücke A erneut kurz. Ein `k` sollte erscheinen. Teste den Notfall-Schalter und prüfe, ob A danach ohne Wirkung bleibt.

Wenn die Vorschau stimmt, das Dokument aber leer bleibt, beginne bei der [Fehlersuche](#fehlersuche). Verwende zum Testen keine Chat- oder Passwortfelder.

## Controller und Kalibrierung

yPadder nutzt SDL3 und kann auf XInput zurückfallen. Die Diagnose zeigt das aktive Eingabesystem. Welche Tasten, Sensoren, Vibrationsfunktionen und Akkudaten verfügbar sind, hängt von Gerät, Verbindung und Treiber ab. Bei Bluetooth kann ein älterer Windows-Akkuwert angezeigt werden.

Normalerweise steuert der zuletzt benutzte Controller. Mit der Stecknadel neben seinem Namen legst du ein Gerät fest. Löse die Auswahl, um wieder automatisch zu wechseln. **Einstellungen → Diagnose → Übersicht → Kurz vibrieren** hilft bei identischen Geräten, sofern Vibration verfügbar ist. Bei einer Kennung über Anschluss oder Steckplatz solltest du die Auswahl und Kalibrierung nach jedem Gerätewechsel prüfen.

### Drift korrigieren

Wähle das Gerät und öffne **Einstellungen → Kalibrierung → Hardwaretest starten**. Die Ausgabe und die Navigation per Controller pausieren während der Messung für alle Spieler.

1. **Tasten prüfen** – drücke jede vorhandene Taste einmal. Nicht vorhandene oder von Windows belegte Tasten kannst du überspringen.
2. **Ruhe messen** – lege den Controller für 1,5 Sekunden ab. Bewegung startet die Messung erneut.
3. **Bereich messen** – führe beide Sticks langsam einmal ganz am Rand entlang und drücke beide Trigger vollständig durch. Jede Richtung und jeder Trigger muss mindestens 65 % erreichen.
4. **Vorschau** – vergleiche Rohwerte und korrigierte Werte. Prüfe Nullstellung und Vollausschlag. Wähle **Speichern** oder **Erneut messen**.

Die Korrektur gilt für alle Profile dieses Geräts. Die Totzonen des Profils wirken zusätzlich. **Zurücksetzen** entfernt die Gerätekorrektur. Lass nach dem Test alle Bedienelemente los.

## Profile und Vorlagen

**Vorlagen** bietet fertige Belegungen für den Desktop, Medien und Browser, fünf Spielgenres und ausgewählte Spiele. Wähle eine Vorlage, prüfe die Vorschau, benenne die Kopie und wähle **Als eigenes Profil anlegen**. Vergleiche die erwarteten Tasten mit den Einstellungen im Spiel. Prüfe bei abweichendem Tastaturlayout besonders Buchstaben und Sonderzeichen.

Der Stern am Profil markiert einen Favoriten. Der Stern in der Überschrift filtert die Liste. Über das Ordnersymbol ordnest du ein Profil einer Gruppe zu. Ein leerer Ordnername entfernt die Zuordnung. Die Suche berücksichtigt Profil und Ordner. Über **Profilaktionen** (···) kannst du unter anderem umbenennen, duplizieren, den Profilordner öffnen und löschen.

### Profilbibliothek und Austausch

Die **Profilbibliothek** enthält einen lokalen Katalog. Suche nach einem Spiel, prüfe die Vorschau und wähle **Als Kopie speichern**. Du kannst einen eigenen Namen vergeben. Die Kopie wird separat abgelegt. Öffne sie anschließend in der Profilliste, wenn du sie verwenden möchtest. **Online aktualisieren** ruft den Katalog manuell von GitHub ab. Der öffentliche Katalog ist ohne Anmeldung verfügbar. Bei Bedarf findest du die Anmeldeoption unter [Updates](#updates).

Über **Profil importieren** öffnest du eine native `.toml`-Datei in UTF-8 bis 1 MiB. Prüfe die Vorschau und bestätige eventuelle Hinweise zu Makros, Systemtasten oder wiederholten Eingaben. Gib der Kopie einen Namen mit 1 bis 60 Zeichen.

Unter **Profilaktionen → Profil teilen …** speicherst du eine Datei für andere. Lass **Eigene Namen und Beschriftungen beibehalten** ausgeschaltet, um neutrale Namen für Profil, Ebenen, Makros, Menüs und Sektoren zu verwenden. Makros enthalten weiter die aufgenommenen Tastenfolgen. Prüfe deshalb über **TOML anzeigen** den Inhalt auf private Angaben. Die Datei enthält die Belegung einschließlich ihrer Ebenen und Einstellungen für Sticks und Sensoren. Gerätezuordnungen, Auto-Profil-Regeln und Controllerbilder bleiben lokal. Den Versand der Datei übernimmst du selbst.

## Belegungen und Auslöser

Wähle zuerst die Ebene und dann das Bedienelement. Mit **+ Taste** nimmst du eine Tastaturtaste auf. Auch Esc wird erfasst. Zum Abbrechen klicke auf **Abbrechen**. Weitere Tasten in derselben Belegung werden normalerweise gleichzeitig gedrückt. **Maus, Makro …** bietet unter anderem Maustasten, Mausrad, Sondertasten und Aktionen. **+ Auslöser** ergänzt eine weitere Bedingung für dasselbe Bedienelement.

| Auslöser | Verhalten |
|---|---|
| Drücken | Beginnt sofort und hält die Ausgabe bis zum Loslassen. |
| Tippen | Reagiert auf einen kurzen Druck. Die Erkennung weiterer Tipps kann die Ausgabe verzögern. |
| Halten | Beginnt nach der eingestellten Haltezeit, etwa 400 ms. |
| Doppeltipp / Dreifachtipp | Reagiert auf zwei oder drei schnelle Tipps. |
| Loslassen | Löst beim Freigeben aus. |
| Druckdauer | Beim Loslassen zählt das Zeitfenster. Bei 200–500 ms zählt 200 mit, 500 gehört schon zum nächsten Bereich. |
| Triggerbereich | Auf LT oder RT zählt der Weg in Prozent. Bei 10–40 und 40–100 % gehört 40 zum zweiten Bereich. 100 % zählt mit. |
| Tastenfolge | Drücke zwei bis vier Tasten in Reihenfolge innerhalb des eingestellten maximalen Abstands. Lege die Folge auf ihrer letzten Taste an. Andere Belegungen der beteiligten Tasten bleiben aktiv. |

**Für zwei getrennte Aktionen** weise A über **Tippen** die Taste Q und über **Halten** die Taste E zu. Bei einem langen Druck wirkt nur E. Behältst du für Q den Auslöser **Drücken**, beginnt Q sofort und E kommt später hinzu. Der Abschnitt **So verhält sich die Taste** zeigt das Zusammenspiel.

Für **LB + A** wählst du A und unter **+ Auslöser → Kombination: zuerst halten** die linke Schulter. Halte LB, bevor du A drückst. Die Kombination ersetzt in diesem Moment die normale A-Belegung. Eine eigene **Drücken**-Belegung von LB kann gleichzeitig wirken.

- **Einrasten** schaltet beim ersten Druck ein und beim nächsten aus.
- **Turbo** wiederholt eine Aktion. Das Tempo in Hz bestimmt die Anzahl pro Sekunde, der **Ein-Anteil** die Dauer innerhalb eines Takts. Bei Turbo und Mausrad lässt sich die erste Wiederholung verzögern.
- **Reihum** wählt bei jeder Aktivierung den nächsten Ausgabeeintrag.

Ziehe mit der Maus eine belegte Taste auf eine freie, um die Belegung der aktuellen Ebene zu verschieben. Ein belegtes Ziel tauscht die Belegungen. Halte Strg zum Kopieren. Beim Übertragen zwischen Sticks wechseln die vier Richtungsbelegungen. Mausmodus und Sensoreinstellungen bleiben am ursprünglichen Bedienelement. Strg+Z nimmt die Übertragung zurück.

## Ebenen und Makros

Ein Profil enthält bis zu acht Ebenen einschließlich der Basis. Für eine zweite Belegung bei gehaltener Schultertaste gehst du so vor.

1. Erstelle mit **+ Ebene** eine Ebene namens `Karte`.
2. Wähle unter **Aktiviert durch** die Taste LB, **halten (solange gedrückt)** und **Festlegen**.
3. Belege A auf `Karte` mit M. Prüfe in der Diagnose A allein und anschließend LB + A.
4. Entscheide mit **Unbelegte Tasten aus der Basis**, ob unbenutzte Tasten weiterhin ihre Basisfunktion haben.

**Umschalten** bleibt bis zum nächsten Druck aktiv. **Wechseln** bleibt auf der Zielebene. Lege dafür auf der Zielebene einen Rückweg zur Basis an. Bei geerbten Belegungen kannst du **Für diese Ebene überschreiben** wählen.

### Einen Ablauf aufnehmen

Wähle eine Taste und **Maus, Makro … → + Neues Makro …**. Gib dem Makro einen Namen. Starte **Aufnehmen**, tippe im Editor eine kurze Folge und stoppe die Aufnahme. Pausen werden mitgemessen. Du kannst Schritte ziehen, mit Alt+↑/↓ verschieben und Wartezeiten oder Mausaktionen ergänzen. Achte bei getrenntem Drücken und Loslassen auf vollständige Paare.

**Testen** zeigt den Ablauf ohne Ausgabe an Windows. Wähle **Einmal**, **Solange gehalten** oder **Ein/Aus** und speichere. Teste eine Schleife zuerst mit ausgeschaltetem Mapping in der Vorschau. Ein Makro kann an mehreren Tasten verwendet werden. Prüfe diese Belegungen vor dem Löschen. Das Profilformat erlaubt bis zu 256 Makros mit jeweils bis zu 512 Schritten.

## Sticks und Sensoren

- **Richtungen** – wähle etwa WASD oder Pfeiltasten. Die Diagonale bestimmt, ob zwei Richtungen gleichzeitig auslösen.
- **Maus → Bewegen** – stelle das Tempo in Pixeln pro Sekunde und den Anlauf bis zur vollen Geschwindigkeit ein. Eine Präzisionstaste senkt das Tempo beim Halten.
- **Maus → Spring** – die Stickposition bestimmt den Zeigerabstand zur Mitte des Bildschirms oder aktiven Fensters. Nach dem Auslenken springt der Zeiger beim Loslassen zur Mitte zurück. Die Reichweite bezieht sich auf die kürzere Seite.
- **Feinabstimmung** – die innere Deadzone unterdrückt Drift. Die äußere hilft, den Maximalwert früher zu erreichen. Anti-Deadzone erhöht den kleinsten Ausgabewert nach der Ruhezone. Vergleiche Kreis und Achsen sowie die Antwortkurven am Live-Punkt. Im Mausmodus ruhen gespeicherte Richtungsbelegungen.
- **Gyro** – bei unterstützten Geräten bewegt eine Drehung die Maus. Stelle Empfindlichkeit, Ruhezone, Achsen und eine optionale Aktivierungstaste ein. Eine vorhandene Belegung dieser Taste wirkt zusätzlich.
- **Touchpad** – bewege den Zeiger mit einem Finger. Aktiviere bei Bedarf Antippen zum Klicken und Scrollen mit zwei Fingern. Der mechanische Klick ist separat belegbar.

## Bildschirmtastatur und Spielanzeige

Mit der Vorlage **Desktop** steuert der linke Stick den Zeiger, A und B klicken, der rechte Stick scrollt und Ansicht öffnet die Bildschirmtastatur. In eigenen Profilen gibt es die Aktion **Bildschirmtastatur ein/aus**. Wähle zuerst das Textfeld im Zielprogramm aus. Navigiere mit Steuerkreuz oder linkem Stick. A tippt, B löscht, X fügt ein Leerzeichen ein, Y bedient die Umschalttaste, Menü sendet Eingabe und Ansicht schließt. **?** zeigt weitere Kürzel. Die Layouttaste in der letzten Reihe wechselt zwischen DE · QWERTZ und US · QWERTY. Die Auswahl wird lokal gespeichert.

Unter **Einstellungen → Allgemein → Im Spiel** kannst du Profil und Ebene in einer Ecke einblenden und beim Ebenenwechsel kurz vibrieren lassen. Eine eigene Aktion **Vibration** hat einstellbare Stärke und Dauer. Bei verdeckter Spielanzeige probiere ein randloses Fenster.

**Radialmenüs** in der Editor-Kopfzeile öffnet die Einrichtung. Wähle eine Menütaste, den Stick und zwei bis zwölf Sektoren mit Beschriftung und Aktionen. Die Menütaste hat Vorrang vor ihrer normalen Belegung. Halte sie bei eingeschaltetem Mapping, lenke den Stick auf den gewünschten Sektor und lass die Taste los. Zum Abbrechen zentriere vorher den Stick oder drücke B. Lass danach alle Tasten los und zentriere die Sticks.

## Eigene Layouts und Xpadder

Unter **Profilaktionen → Controller-Layout** bearbeitest du die Ansicht des aktiven Geräts. Ohne Gerät gilt die Änderung als gemeinsamer Standard. Lade ein PNG-, JPEG-, BMP- oder WebP-Bild bis 16 MB. Verschiebe und beschrifte die Bedienelemente im Dialog. Pfeiltasten bewegen um einen Pixel, Umschalt+Pfeil um zehn. Mit **Speichern** übernimmst du den Entwurf. Die Position eines Symbols ändert keine physische Tastenfunktion.

| Dateityp | Vorgehen und Grenzen |
|---|---|
| `.xpaddercontroller` | Import und Export im Layout-Dialog. Das Format nutzt 512 × 256 Pixel und eine Transparenzfarbe. Die Tasten 1–10 folgen XInput, 11–32 lassen sich unter **Einrichten** mit separat erkannten Eingängen verbinden. Gyro und Touchpad bleiben yPadder-spezifisch. |
| `.xpadderprofile` | **Xpadder importieren** öffnet die Vorschau bis 2 MB. Wähle das Basis-Set, prüfe den Kompatibilitätsbericht und importiere in ein neues Profil. Die acht Sets werden als Ebenen übernommen. |
| Export zu Xpadder | **Profilaktionen → Xpadder-Profil exportieren** zeigt Einschränkungen an. **Aktuelle Belegung speichern** konvertiert den jetzigen Stand. **Original speichern** gibt bei verfügbarer Quelldatei den ursprünglichen Inhalt ohne spätere Änderungen aus. |

Bewahre für den Austausch zwischen yPadder-Installationen das native Profil auf. Insbesondere komplexe Auslöser, Sensoren, Makros und Radialmenüs können beim Formatwechsel abweichen. Vergleiche kritische Belegungen im Eingabetest.

## Automatischer Profilwechsel

Öffne das Zielprogramm, wechsle zurück und wähle **Einstellungen → Auto-Profile → Zuletzt aktive Programme → aktualisieren**. Lege für die passende EXE eine Regel an, wähle ein Profil und aktiviere **Profil automatisch wechseln**. Ein optionaler Teil des Fenstertitels schränkt den Treffer weiter ein.

Die erste passende aktive Programmregel hat Vorrang. Danach folgen eine erkannte Steam-Zuordnung und das Standardprofil. Ohne Standardprofil kannst du die aktuelle Auswahl beibehalten. Ignorierte Programme und bestimmte Systemfenster lösen keinen Wechsel aus. **Wechsel nach** wartet standardmäßig 700 ms. **Erst wechseln, wenn der Controller ruht** vermeidet Wechsel mitten in einer Aktion.

Mit **Profilaktionen → Dieses Profil festhalten** pausierst du den Wechsel. **Auto-Wechsel fortsetzen** hebt die Sperre auf. Das **Wechselprotokoll** erklärt die letzten 100 Entscheidungen einschließlich Wartezeiten. Du kannst es leeren.

## Mehrspieler

Erstelle zwei Profile mit getrennten Tastenbereichen, etwa WASD und Pfeiltasten. Aktiviere **Einstellungen → Allgemein → Mehrspieler → Mehrere Controller gleichzeitig verwenden**. Weise jedem Gerät sein Profil zu und schalte das Mapping ein. Geräte ohne Zuordnung bleiben inaktiv. Die Stecknadel bestimmt weiterhin die Live-Anzeige und Kalibrierung.

Jeder Spieler behält seinen Ebenenzustand. Auto-Profile ändern die festen Zuordnungen nicht. Windows erhält eine gemeinsame Tastatur und Maus. Halten zwei Spieler dieselbe Ausgabetaste, bleibt sie bis zum letzten Loslassen gedrückt. Das Spiel muss getrennte Tastenbereiche unterstützen. Notfall-Schalter und Kalibrierung wirken auf alle Spieler. Zentriere beim Wiederverbinden die Sticks und lass alle Tasten los.

## Steam und Couch-Modus

**Steam-Spiele** liest lokale Bibliotheken und Bilder aus dem Steam-Cache. Suche nach Titel oder App-ID und weise ein Profil zu. **Über Steam starten** übergibt den Start an Steam. Der automatische Wechsel wartet auf das aktive Spielfenster und berücksichtigt Regeln, Sperren und Mehrspieler. Prüfe bei Problemen das Wechselprotokoll.

Öffne **Couch-Modus** in der Seitenleiste. Die Vollbildansicht zeigt Spiele, Profile, Favoriten, Gerät und Mapping-Status. Öffne eine Kachel, um ein Profil zu aktivieren oder einem Spiel zuzuordnen. Über **Vorlagen** gelangst du zurück zur Vorlagenauswahl im Editor.

| Aktion | Controller | Tastatur |
|---|---|---|
| Navigieren und auswählen | Steuerkreuz oder linker Stick, A | Pfeile, Eingabe oder Leertaste |
| Bereich wechseln | LB / RB | Bild auf / Bild ab |
| Profilfavorit umschalten | Y | F |
| Zurück, auf der Übersicht verlassen | B | Esc |

Während die Vollbildansicht den Fokus hat, pausiert die Ausgabe an Windows. Der Schalter zeigt, ob das Mapping im Spiel aktiv werden soll. Lass beim Fensterwechsel alle Tasten los und bringe Sticks und Trigger in Ruheposition.

## Sicherungen und Umzug

Vor dem Überschreiben und Löschen legt yPadder die bisherige Profilversion ab. Je Profil bleiben bis zu 30 Stände erhalten. Öffne **Einstellungen → Sicherungen**, wähle das Profil und vergleiche Datum und Anzahl der Belegungen.

- **Als Kopie öffnen** erhält den aktuellen Stand. Damit kannst du auch ein gelöschtes Profil als eigenes Profil zurückholen.
- **Wiederherstellen** ersetzt nach Bestätigung das aktuell geöffnete Profil. Sein bisheriger Stand wird vorher gesichert. Strg+Z nimmt die Änderung zurück.

Für eine unabhängige Sicherung beende yPadder vollständig über das Tray. Kopiere den ganzen [Datenordner](#einrichtung) an einen anderen Ort. Für einen reinen Profilumzug kopiere `profiles` einschließlich versteckter Dateien in die geschlossene Zielinstallation. Sichere einen vorhandenen Zielordner zuerst separat. Prüfe anschließend Regeln und Gerätezuordnungen.

| Pfad im Datenordner | Inhalt |
|---|---|
| `profiles\*.toml` | Eigene Profile |
| `profiles\.catalog.json` | Ordner und Favoriten |
| `profiles\.backups` | Frühere Profilversionen und archivierte Originale |
| `settings.toml` | App-Einstellungen, Regeln und Zuordnungen |
| `calibration.json` und `layouts` | Gerätekorrekturen und individuelle Controlleransichten |
| `library\catalog.json` | Lokal gespeicherte Kopie des heruntergeladenen Profilkatalogs |

## Updates

Unter **Einstellungen → Allgemein → Updates** startet **Jetzt prüfen** eine einmalige Abfrage bei GitHub. Die optionale automatische Prüfung läuft beim Start und alle 24 Stunden. Sie ist anfangs aus. Öffentliche Releases und der Profilkatalog sind ohne GitHub-Anmeldung verfügbar. Lass die GitHub-CLI-Option für öffentliche Downloads aus.

Für private Releases findest du die optionale GitHub CLI unter **Updates → Erweitert**. Die Auswahl gilt auch für den Profilkatalog. Du brauchst Lesezugriff, die CLI in `%ProgramFiles%\GitHub CLI` und eine Anmeldung mit `gh auth login`.

Sichere deine Daten. Schalte das Mapping aus, schließe die Bildschirmtastatur und beende eine laufende Kalibrierung. Starte yPadder für die Aktualisierung ohne Administratorrechte. Lies die englischen **Versionshinweise**, sofern verfügbar, und bestätige **Update installieren**. yPadder vergleicht Paketname, Größe und SHA-256 mit den Release-Angaben von GitHub. Eine Prüfsumme allein bestätigt keinen Herausgeber.

Bei einer Installation startet das EXE-Setup. Beziehe bei verwalteten MSI-Installationen das passende MSI separat. Im portablen Modus ersetzt die App nur die EXE. Entpacke die neue ZIP separat für die aktuelle Offline-Dokumentation. Der Ordner `Data` bleibt erhalten und die vorherige EXE liegt danach unter `Data\previous.exe`. Beende yPadder und starte neu. Bei einem manuellen portablen Update behalte den Datenordner und die Markierungsdatei. Die [Hinweise zur Signierung](Signierung.md) erläutern die Voraussetzungen für spätere signierte Pakete.

## Datenschutz

Profile, Gerätekennungen, Bilder und Einstellungen werden lokal gespeichert. Programmregeln können selbst eingegebene Pfade und Titelteile enthalten. Für die automatische Auswahl wertet yPadder das Vordergrundfenster aus. Die Konfliktprüfung erkennt laufende Mapper. Der Eingabeverlauf umfasst 30 Sekunden. Er und das Wechselprotokoll liegen im Arbeitsspeicher. Das Protokoll speichert weder vollständige Programmpfade noch Fenstertitel.

Die lokale Steam-Erkennung verwendet installierte Dateien. Beim Spielstart übernimmt Steam. Die Updateprüfung und das manuelle Aktualisieren der Profilbibliothek kontaktieren GitHub. Dabei werden keine Profile oder Controllerdaten hochgeladen. Die GitHub CLI kann bei privaten Quellen ihre vorhandene Anmeldung verwenden. Prüfe exportierte Dateien vor dem Weitergeben. Ältere Inhalte können auch nach dem Löschen des Profils in Sicherungen liegen.

## Fehlersuche

Unter **Einstellungen → Diagnose** grenzt du den Fehler Schritt für Schritt ein.

1. **Übersicht** – stimmen Gerät, Tasten und Rohwerte? Sticks reichen von −1 bis +1, Trigger von 0 bis 1.
2. **Eingabetest** – pausiere den Verlauf und gehe mit den Pfeiltasten durch die Messungen. Vergleiche Eingabe, Profil, Ebene, aufgelöste Aktion und Windows-Ausgabe. Bei ausgeschaltetem Mapping ist die Aktion eine Vorschau. Die Annahme durch Windows bestätigt nur die Übermittlung.
3. **Konflikte** – prüfe Hinweise einzeln. Ein laufender Mapper oder zwei ähnliche Gerätenamen sind mögliche Ursachen. Teste jeweils nur eine Änderung.

| Beobachtung | Nächster Schritt |
|---|---|
| Kein Eingang | Prüfe Verbindung, Stecknadel und Gerät in der Übersicht. Teste bei gleichzeitiger USB- und Bluetooth-Verbindung nur eine Verbindung. |
| Nach dem Aufwachen keine Ausgabe | Lass alle Tasten und Trigger los, zentriere die Sticks und hebe die Finger vom Touchpad. Nach einer längeren Unterbrechung wartet yPadder auf die Ruheposition aller angeschlossenen Geräte. |
| Eingang, aber falsche Aktion | Prüfe Ebene, Basisübernahme, Mausmodus, Kombinationen, Mehrspieler und Wechselprotokoll. |
| Doppelte Aktionen | Prüfe **Drücken** plus **Halten**, Steam Input und weitere Mapper wie DS4Windows, reWASD, JoyToKey oder Xpadder. Deaktiviere testweise nur eine zusätzliche Belegung. |
| Texteditor funktioniert, Spiel reagiert nicht | Prüfe Spielbelegung, Eingabemodus und Administratorrechte. Starte das Spiel möglichst mit normalen Rechten. Für ein erhöhtes Ziel bietet yPadder einen Neustart als Administrator an. |
| Menü oder Anzeige unsichtbar | Probiere den randlosen Fenstermodus. Prüfe die Spielanzeige und die Menütaste. |
| Taste bleibt aktiv | Prüfe Einrasten und Makros in Endlosschleife. Schalte das Mapping über den Notfall-Schalter oder das Tray aus. |
| Update oder Katalog nicht erreichbar | Prüfe Netzwerk, Zugriffsrechte, gewählte Quelle und bei privaten Releases die GitHub-Anmeldung. |

yPadder erzeugt Tastatur- und Mauseingaben über Windows. Die virtuelle Ausgabe ist optional und experimentell. Physische Geräte bleiben ohne externe Konfiguration sichtbar. Spiele können eigene Controller-Eingaben parallel auswerten oder simulierte Eingaben ablehnen. Beachte die Spielregeln für Makros und Turbo.

## Tastenkürzel

Die Editor-Kürzel gelten außerhalb von Textfeldern und offenen Dialogen. **Tastenkürzel** unten im Editor öffnet die Hilfe.

| Kürzel | Funktion |
|---|---|
| Strg+M | Mapping im Editor umschalten |
| Strg+Alt+Pause | Standard für den globalen Notfall-Schalter, sofern registriert |
| Strg+Z / Strg+Y oder Strg+Umschalt+Z | Rückgängig / Wiederholen |
| Strg+C / Strg+V | Belegungen der ausgewählten Taste kopieren / einfügen |
| Entf oder Rücktaste | Ausgewählte Belegung leeren |
| Strg+D / F2 | Profil duplizieren / umbenennen |
| Pfeiltasten, Eingabe oder Leertaste | Pad-Feld wechseln und auswählen |
| ? | Hilfe öffnen |

Bei ausgeschaltetem Mapping und aktivierter Controller-Bedienung wählt ein Tastendruck im Pad zunächst das Bedienelement aus. Halte B **600 ms**, um zur Navigation zu wechseln. LB/RB wechseln Bereiche, A bestätigt, B geht zurück. Im Editor schaltet Menü + A das Mapping ein. Zum Ausschalten außerhalb der App nutze den globalen Notfall-Schalter.

## Kommandozeile

Die Desktop-App akzeptiert Argumente auch bei laufender Instanz. Das Beispiel verwendet PowerShell im entpackten portablen Ordner.

```powershell
.\yPadder.exe --disable
.\yPadder.exe --profile "Schreibtest"
.\yPadder.exe --enable
.\yPadder.exe --toggle
.\yPadder.exe --minimized
```

`--profile` sucht zuerst nach der internen ID, anschließend nach dem Profilnamen. Kontrolliere vor `--enable` im Tray das aktive Profil. Ein unbekannter Name lässt die vorherige Auswahl bestehen. `--minimized` startet im Hintergrund. Verwende bei einer installierten Ausgabe den Pfad zur Desktop-EXE.

Das separate Rust-Terminalprogramm `yp-cli` führt eine **Xpadder-Datei** direkt aus. Es ist ein eigenes Build-Ziel im Quellcode. Beende die Desktop-App vorher, damit keine doppelte Ausgabe entsteht. Im Repository mit eingerichteter Rust-Buildumgebung funktioniert folgender Aufruf.

```powershell
cargo run --locked -p yp-cli -- run ".\Beispiel.xpadderprofile" --set 1 --rate 250
```

`--set` akzeptiert 1 bis 8, `--rate` 50 bis 1000 Hz. Die Standardwerte sind 1 und 250 Hz. Ansicht + Menü eine Sekunde lang pausiert oder setzt fort. Strg+C beendet das Programm. Ein reiner Eingabemonitor steht mit `cargo run --locked -p yp-input --example monitor` bereit. Dort schaltet `r` die Vibration um und `q` beendet die Anzeige.

Für eine zeitlich begrenzte [Geräteprüfung](Hardware.de.md) kannst du die Abfrageintervalle beider Eingabesysteme vergleichen. Bewege während der Messung Sticks und Trigger und drücke einige Tasten. Die Zahl am Ende bestimmt die Dauer in Sekunden.

```powershell
cargo run --locked -p yp-input --example hardware_check -- 30
cargo run --locked -p yp-input --example hardware_check -- --xinput 30
```

## Neu in 1.0.1

Öffne **Einstellungen → Diagnose**. Vergleiche den aktiven Controller, den Grund der Profilauswahl und die wirksame Belegung mit der letzten Rückmeldung von Windows. Eine aufgelöste Aktion kann auch bei ausgeschaltetem Mapping als Vorschau erscheinen. Die Annahme durch Windows ist keine Bestätigung des Spiels.

Bei doppelten Eingaben prüfe zuerst, ob das Spiel selbst das Pad auswertet. Vergleiche anschließend jeweils mit und ohne Steam Input oder einen zweiten Mapper. Ein laufender Prozess allein beweist keinen Konflikt. Prüfe den lokalen JSON-Bericht in der Vorschau vor dem Speichern. Er enthält Zustände und Zähler, keine Gerätekennungen, Pfade, Profilnamen, Tastenfolgen oder Fenstertitel.

## Neu in 1.1.0

Wähle beim Controller **Einrichten**. Vergib einen Namen und ein Symbol. Für ein unbekanntes Gerät ordnest du die tatsächlich gemeldeten Knöpfe und Achsen einzeln zu. Zentriere die Sticks vor der Aufnahme. Betätige nur den gewünschten Eingang und kontrolliere das Ergebnis. Speichere die Gerätezuordnung getrennt vom Spielprofil. Das Übertragen auf baugleiche Geräte erfordert eine Bestätigung. Bei unklarer Identität bleibt die Ausgabe gesperrt, bis du das Pad über **Jetzt zuordnen** identifizierst.

Paddles und Zusatztasten sind nur separat belegbar, wenn Firmware und Treiber sie getrennt melden. Eine auf A gespiegelte Rücktaste ist für yPadder dieselbe Eingabe wie A. Unbekannte Joysticks und zusätzliche Eingänge sind experimentell. Kontrolliere die Belegung nach einem Wechsel von USB auf Bluetooth.

## Neu in 1.2.0

Sortiere unter **Einstellungen → Auto-Profile** die Regeln mit den Pfeilen und lege bei Bedarf Fensterklassen oder Ausschlüsse fest. Mit **Fenster auswählen** siehst du vor dem Speichern, welche Regel für ein geöffnetes Fenster gewinnt. Prüfe verdeckte Regeln und wähle **Regeln speichern**.

Öffne **Profilaktionen → Profile vergleichen**, um Änderungen aus einer Sicherung, einem anderen Profil oder der Bibliothek auszuwählen. Die gesamte Übernahme ist mit einem Schritt rückgängig zu machen. Ändert sich die Quelle zwischen Vorschau und Übernahme, öffne den Vergleich neu. Trage unter **Aktionsname und Notiz** eigene Begriffe ein und suche mit **Strg+F**. Private Notizen werden beim Teilen entfernt.

## Neu in 1.3.0

Unter Gyro die Drehkalibrierung öffnen. Im Spiel Mausbeschleunigung ausschalten und Empfindlichkeit fest einstellen. Messung starten, mit yPadder horizontal drehen, stoppen und den beobachteten Winkel bestätigen. Der Assistent zählt Mausbewegungseinheiten. Er liest keinen Spielwinkel aus. Normal und Visier getrennt messen. Ab halbem linken Trigger gilt der Visierwert. Bei Flick Stick dreht ein Ausschlag in die gewünschte Richtung. Für die klassische Bedienung die gewählte Menütaste halten (anfangs linke Schulter).

Beim Kalibrieren das Pad für den Gyro-Ruhepunkt still ablegen. Über die Pausentaste lässt sich die Korrektur kurz aussetzen. Unter Touchpad sind drei Tippzonen und vier Wischrichtungen getrennt vom mechanischen Klick belegbar. Sensoren und Drehkalibrierung sind experimentell. Die Prüfung mit echten Sensoren und in zwei Spielen steht aus.

## Neu in 1.4.0

Unter Profilaktionen → Ebenen und Einhandmodus zeigt die Vorschau, welche Belegung für jede Taste bei einer eingerasteten und einer gehaltenen Ebene gilt. Nach dem Loslassen der gehaltenen Ebene gilt wieder die eingerastete. Im Einhandmodus kannst du die Zusatztaste vor der Haupttaste drücken und das Zeitfenster verlängern. Ausweichbelegungen kopieren die Ausgaben auf eine freie Taste. Sie bleiben nach dem Abschalten des Einhandmodus verfügbar.

An einer freien digitalen Druckbelegung einen Textbaustein hinzufügen. Jeder neue Tastendruck schreibt den Text einmal in das aktive Fenster. Keine vertraulichen Inhalte speichern. Vor dem Teilen die TOML-Vorschau prüfen. Textbausteine sind beim Export standardmäßig ausgeschlossen.

## Neu in 1.5.0

Die Profilbibliothek enthält 20 lokal verfügbare Spielprofile. Suche nach Name, EXE oder Steam-App-ID und filtere nach Steuerung oder installierten Steam-Spielen. Zu jedem Profil siehst du Layout, Gerät, Spieleinstellungen und Prüfstand. Alle 20 Profile wurden technisch validiert. Der Test im jeweiligen Spiel steht aus. Speichere eine eigene Kopie oder vergleiche die gewählte Vorlage mit dem geöffneten Profil. Katalogaktualisierungen ändern keine eigenen Kopien.

Für einen Vorschlag das eigene Profil öffnen, Profilbibliothek → Profil vorschlagen wählen und die TOML-Vorschau einschließlich Makros prüfen. Speichere die Datei lokal und gib sie nur freiwillig an das Projekt weiter. Füge Spiel und Version, EXE oder Steam-App-ID, Tastaturlayout, Gerät, Änderungen im Spiel sowie die getesteten Aktionen mit Ergebnis und Datum bei. „Im Spiel geprüft“ verlangt ein nachvollziehbares Testprotokoll. Kein automatischer Upload.

## Neu in 1.6.0

Für einen erkannten Standard-DualSense unter Einstellungen → Diagnose → Übersicht den Abschnitt Licht und Trigger öffnen. Die Lichtleiste wird pro Ebene eingerichtet, L2 und R2 pro Profil. Einstellungen werden nach Gerät und Verbindung (USB oder Bluetooth) getrennt gespeichert. Erst eine bestätigte Freigabe für diese Verbindung erlaubt die Ausgabe. Alle Effekte stoppen widerruft sie. Nach neuer Verbindung ist eine erneute Freigabe nötig.

**Experimentell und standardmäßig aus.** Die Rückmeldungen von SDL wurden simuliert. Farbe, Widerstand und Rücknahme am Gerät sind über USB und Bluetooth ungeprüft. Siehe [Kompatibilität und Prüfstand](Compatibility.de.md).

## Neu in 2.0.0

### Virtuelle Pads einrichten

Die Gamepad-Ausgabe ist **experimentell**. Für Tastatur und Maus brauchst du keinen zusätzlichen Treiber. Das optionale Modul unterstützt Windows x64, SDL3-Eingabegeräte und einen bereits installierten ViGEmBus. Der Hersteller hat die Treiberpflege [eingestellt](https://docs.nefarius.at/projects/ViGEm/End-of-Life/). yPadder installiert, aktualisiert oder entfernt keine Treiber.

1. Schalte das Mapping aus und öffne **Einstellungen → Virtuelle Pads**. Ordne jedem Spielerplatz mindestens ein Gerät zu. Ein Gerät darf nur einen Platz belegen. Kläre offene Gerätezuordnungen vorher. XInput hat insgesamt vier Plätze für physische und virtuelle Geräte.
2. Wähle die Tastenbelegung und optional vertauschte Sticks oder Trigger, umgekehrte Y-Achsen und Vibration. Bei gemeinsamer Steuerung gelten alle gehaltenen Tasten, die stärkste Auslenkung je Achse und der höchste Triggerwert. Entgegengesetzte Steuerkreuzrichtungen heben sich auf.
3. Klicke **Pads verbinden**. Lasse die Eingaben los und warte auf die XInput-Plätze in der oberen Leiste. Schalte die Weiterleitung ein. Solange die virtuellen Pads verbunden sind, pausieren die Tastatur- und Mausprofile. Nach Trennung oder Not-Aus bleibt das Mapping aus. Beim nächsten Start musst du die Verbindung neu herstellen.
4. Wähle im Spiel nur die virtuellen Pads. Bei doppelten Eingaben prüfe die native Steuerung, Steam Input und weitere Mapper. Während der Einrichtung keine Geräte umstecken. Nach dem Wiederverbinden bei einer Rückfrage das Gerät bestätigen und kurz alle Tasten loslassen.

yPadder verbirgt keine Geräte. Über den optionalen Knopf lässt sich ein vorhandener HidHide-Client öffnen. Erlaube zuerst die laufende yPadder-EXE und wähle nur die gewünschten physischen Controller aus. Halte Maus und Tastatur erreichbar. Die Auswahl gilt systemweit und bleibt auch beim Beenden von yPadder bestehen. Zum Rückgängigmachen in HidHide die Geräte abwählen oder das Verbergen abschalten. Prüfe das vor einem Update oder einer Deinstallation.

### Prüfstand und Rückweg

Die getrennte Analogausgabe wurde mit XInput und SDL3 getestet, die Rückleitung von Vibrationswerten bis zum virtuellen Gerät. Die tatsächliche Motorwirkung und die Zuordnung in Spielen sind offen. Weitere Grenzen stehen in der [Kompatibilitätstabelle](Compatibility.de.md). Sichere vor dem Update den vollständigen Datenordner. Verwende beim Rückwechsel die Sicherung zur früheren Version. Ältere Versionen kennen neue Felder und Belegungen nicht.

## Neu in 2.1.0

Die Oberfläche startet standardmäßig auf Englisch. Erkennt die App eine frühere Installation, öffnet **Neu in 2.1.0** im Editor eine Übersicht der Änderungen. Unter **Einstellungen → Über yPadder** findest du Versionsnummer, Lizenztexte und Links zu Handbuch, Quellcode und Fehlermeldungen. Öffentliche [Updates](#updates) funktionieren ohne Anmeldung. Die optionale GitHub CLI findest du unter **Erweitert**.
