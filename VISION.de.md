# yPadder – Vision und Stand von Version 1.0

[English](VISION.md)

yPadder soll Spiele und Windows-Anwendungen mit einem Gamepad bedienbar machen, wenn sie Tastatur oder Maus erwarten. Nutzer sollen ihre Belegung verstehen, gefahrlos ausprobieren und auch ohne Maus zwischen vorbereiteten Profilen wechseln können.

Die folgenden Tabellen trennen den Funktionsumfang von 1.0 von längerfristigen Ideen. Die Kennungen A–F beziehen sich auf die ursprünglichen Planungsbereiche. Für die Bedienung von yPadder gibt es ein [deutsches Handbuch](docs/Handbuch.md) und eine [englische Anleitung](docs/Guide.md).

## Was Version 1.0 bietet

| Bereich | Umgesetzt | Grenzen |
|---|---|---|
| A · Eingabe | SDL3 mit XInput als Rückfall, Gerätewechsel im Betrieb, Kalibrierung, Live-Anzeige, optionale Vibration, Gyro-Maus und Touchpad | Treiber und Verbindung bestimmen, welche Gerätefunktionen verfügbar sind. Die Gerätekennung kann an einen Anschluss gebunden sein. |
| B · Belegung | Drücken, Tippen, Halten, Mehrfachtipps, Loslassen, Druckdauer, Tastenfolgen, Triggerbereiche, Kombinationen, Reihum, Turbo, Makros und Ebenen | Bis zu acht Ebenen einschließlich Basis und 256 Makros mit jeweils bis zu 512 Schritten pro Profil. |
| C · Maus | Richtungen, relative Zeigerbewegung, Spring-Modus für Bildschirm oder Fenster, Geschwindigkeit, Anlauf, Präzision, Totzonen, Kurven und Mausrad | Die Ausgabe geht an die gemeinsame Windows-Tastatur und -Maus. Ein Spiel kann diese Eingaben ignorieren oder das physische Gamepad parallel auswerten. |
| D · Profile und Dateien | Eigene TOML-Profile, lokale Sicherungen, Favoriten, Ordner, Vorlagen, Profilbibliothek, manuelles Teilen, Xpadder-Import und -Export sowie eigene Controllerbilder | Der Kompatibilitätsbericht benennt Einschränkungen bei der Konvertierung. Ein archiviertes Xpadder-Original enthält keine späteren Änderungen. |
| E · System | Automatische Profilwahl nach Vordergrundprogramm, optionalem Titelteil und Steam-Zuordnung, Mehrspieler mit festen Geräteprofilen, Notfall-Schalter, Tray, Einzelinstanz, portable Ausgabe und optionale Updateprüfung | Administratorrechte sind für den Normalbetrieb entbehrlich. Für erhöht gestartete Ziele gibt es einen optionalen Neustart mit entsprechenden Rechten. |
| F · Oberfläche | Tauri 2 und Svelte, Deutsch und Englisch, helle und dunkle Darstellung, Controller-Navigation, Couch-Modus, Bildschirmtastatur, Rückgängig/Wiederholen, Radialmenüs, Spielanzeige und Diagnose | Anzeigen in separaten Fenstern können im exklusiven Vollbild verdeckt sein. Die Browser-Demo simuliert Geräte und ersetzt keinen Test unter Windows. |

## Leitlinien für weitere Änderungen

- **Eingaben nachvollziehbar machen.** Der Eingabetest trennt Rohwerte, Belegung und die von Windows angenommene Ausgabe. Ob das Zielprogramm die Aktion verarbeitet, muss dort geprüft werden.
- **Das Abschalten erreichbar halten.** Ein Profilwechsel, das Trennen eines Controllers und der Notfall-Schalter müssen gehaltene Ausgaben freigeben. Änderungen am Laufzeitverhalten brauchen Tests für diese Übergänge.
- **Profile weiterverwenden.** Das native Format soll lesbar und versioniert bleiben. Bei fremden Formaten sollen die Vorschau, Hinweise und die Möglichkeit zum Erhalt der Originaldatei das Risiko eines Datenverlusts verringern.
- **Lokale Nutzung ermöglichen.** Die Grundfunktionen und mitgelieferten Profile sollen offline verfügbar bleiben. Downloads von Updates und Katalogen sowie der Austausch eigener Profile sollen für den Nutzer erkennbar sein.
- **Bedienung und Laufzeit getrennt prüfen.** Rust verarbeitet Eingaben unabhängig von der Oberfläche. Automatisierte Tests der Engine und der Oberfläche ergänzen die [manuellen Prüfungen](TESTING.de.md). Geräte- und Spielkompatibilität erfordert Messungen mit realer Hardware.

## Offene Ideen

Diese Ansätze stammen aus der ursprünglichen Planung. Sie sind weder Bestandteil des zugesicherten Funktionsumfangs von 1.0 noch für ein bestimmtes Release eingeplant.

| Bereich | Zu klären |
|---|---|
| A / C | Welchen Nutzen haben adaptive Trigger, Gyro als Stick, Flick-Stick und alternative Kamerasteuerung für unterstützte Geräte und Spiele? |
| B / D | Wie lassen sich komplexere Ebenenmodelle und größere Profile verständlich bearbeiten und mit vorhandenen Dateien austauschen? |
| D / F | Für welche Geräte lohnen sich zusätzliche mitgelieferte Vektoransichten und weitere Übersetzungen? |
| E | Brauchen Nutzer zusätzliche Auswahlkriterien wie Fensterklassen oder reguläre Ausdrücke? Wie lässt sich die Regelpriorität dabei sichtbar halten? |
| Ausgabe | Die experimentelle Ausgabe in 2.0 nutzt einen vorhandenen ViGEmBus. Eine gepflegte Alternative und die Praxistests in Spielen bleiben offen. |

## Technische Orientierung

Der [ursprüngliche Projektentwurf vor Version 1.0](https://github.com/Atrixo/yPadder/blob/v0.6.0/VISION.md) enthält den Vergleich der UI-Toolkits und die einzelnen Planungskennungen.

Die Implementierung nutzt eine Rust-Engine, SDL3 beziehungsweise XInput für die Eingabe, Windows `SendInput` für Tastatur und Maus sowie Tauri 2 mit Svelte und TypeScript für die Oberfläche. Die [Projektübersicht](README.de.md) nennt die Module und den Build-Ablauf. Aussagen über mögliche Toolkits, Speicherverbrauch, Abtastraten und Signierung in frühen Entwürfen sind keine Messwerte oder Releasegarantien.
