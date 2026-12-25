# Controller und Prüfumfang unter Windows

[English](Compatibility.md)

**DualSense-Effekte sind experimentell und standardmäßig aus.** Für USB und Bluetooth fehlen Versuche mit einem echten DualSense. Die Anzeige „Effekt an SDL übergeben“ bestätigt nur die Rückmeldung der Schnittstelle. Sichtbare Farben und spürbare Widerstände müssen am Gerät geprüft werden.

## Geräteübersicht

„Ungeprüft“ bedeutet, dass für diese Kombination kein physischer Test dokumentiert ist. Die genannten Eingänge beschreiben, was yPadder verarbeiten kann, wenn das Gerät sie getrennt meldet. Firmware, Verbindungsart und Treiber können die Auswahl einschränken.

| Gerät | Verbindung | Belegbare Eingänge | Sensoren | Vibration | Lichtleiste und Widerstand | Stand |
|---|---|---|---|---|---|---|
| Sony DualSense, 054C:0CE6 | USB | Tasten, Sticks, L2/R2, Touchpad-Klick, ggf. Mikrofontaste | Gyro und Touchpad bei Meldung | Ungeprüft | Experimentell, ungeprüft | Keine physische Prüfung |
| Sony DualSense, 054C:0CE6 | Bluetooth | Wie USB, abhängig vom Berichtmodus | Gyro und Touchpad bei Meldung | Ungeprüft | Experimentell, ungeprüft | Keine physische Prüfung |
| DualSense Edge | USB oder Bluetooth | Standardtasten und ggf. separat gemeldete Rücktasten | Bei Meldung | Ungeprüft | Ausgeschlossen | Keine physische Prüfung |
| Xbox-Controller | USB | Tasten, Sticks, Trigger, Zusatzknöpfe bei Meldung | Keine Messung | Ungeprüft | Ausgeschlossen | Erkennung und Abfrage in Ruhe geprüft |
| Xbox-Controller | Bluetooth | Tasten, Sticks, Trigger, Zusatzknöpfe bei Meldung | Keine Messung | Ungeprüft | Ausgeschlossen | Erkennung und Abfrage in Ruhe geprüft |
| DualShock 4 | USB oder Bluetooth | Standardtasten, Sticks, Trigger, Touchpad-Klick | Gyro und Touchpad bei Meldung | Ungeprüft | Ausgeschlossen | Keine physische Prüfung |
| Switch Pro | USB oder Bluetooth | Standardtasten, Sticks, Zusatzknöpfe bei Meldung | Gyro bei Meldung | Ungeprüft | Ausgeschlossen | Keine physische Prüfung |
| Unbekannter SDL-Joystick | Vom Gerät abhängig | Knöpfe, Achsen und Steuerkreuze per Gerätezuordnung | Keine Zusage | Ungeprüft | Ausgeschlossen | Eingänge virtuell geprüft |
| SDL-Testgeräte | Virtuell | Getrennte Eingaben, Rücktaste und Wiederverbindung | Keine Messung | Rückrufe geprüft | Keine echte Ausgabe | Automatisierter Test |
| XInput-Ersatzbetrieb | Steckplatz | Standardtasten, Sticks und Trigger | Keine Sensorwerte | Nach gemeldeter Fähigkeit | Ausgeschlossen | Zwei ruhende Xbox-Geräte erkannt |

Die [Messungen mit Xbox-Controllern](Hardware.de.md) stammen aus der Prüfung von 1.0. Sie umfassen keine echte Motorwirkung und keine Bestätigung der Spielreaktion. Eine Rücktaste, die dieselbe Eingabe wie A liefert, kann nicht unabhängig belegt werden.

## DualSense einrichten

1. Verbinde den Standard-DualSense und öffne das gewünschte Profil. Kläre zuerst eine eventuell offene Gerätezuordnung. Im Mehrspielerbetrieb gilt das Profil, das dem jeweiligen Gerät zugeordnet ist.
2. Öffne **Einstellungen → Diagnose → Übersicht**. Suche beim gewünschten Gerät nach **DualSense · USB** oder **DualSense · Bluetooth**. Der Abschnitt erscheint nur für das Standardmodell mit passender Sony-Kennung, SDL3-HIDAPI, erkanntem PS5-Typ, bekanntem Transport und gemeldeter RGB-Lichtleiste. Die Erkennung allein ist keine Funktionszusage.
3. Öffne **Licht und Trigger**. Aktiviere die Lichtleiste einzeln pro Ebene und wähle jeweils eine Farbe. Stelle L2 und R2 getrennt auf 0 bis 8. Null schaltet den Widerstand aus. Beginne beim Test mit Stufe 1. Der Widerstand gilt im gesamten Profil, ab der dritten von zehn Wegzonen.
4. Über **Speichern** bleiben die Werte lokal. Für eine tatsächliche Ausgabe setze zusätzlich **Beim Speichern für diese Verbindung freigeben** und bestätige die Nachfrage. Wenn das Mapping läuft, können sich Licht und Widerstand sofort ändern. Die Freigabe gilt pro Profil und endet beim Trennen oder Beenden.
5. Mit **Alle Effekte stoppen** widerrufst du sämtliche DualSense-Freigaben des betreffenden Controllers für diese Verbindung. **Zurücksetzen → Speichern** entfernt die gespeicherten Werte für das ausgewählte Profil und die aktuelle Verbindungsart.

Die Datei `dualsense.json` liegt neben den Einstellungen im lokalen oder portablen Datenverzeichnis. Sie unterscheidet Gerätekennung, USB oder Bluetooth sowie Profil-ID. Freigaben bleiben nur im Arbeitsspeicher. Beim Teilen eines Profils werden die Einstellungen nicht mitgegeben. Farben folgen den Ebenennummern. Prüfe sie nach dem Umbau einer Ebenenfolge.

## Zurücksetzen und Grenzen

- Beim Ausschalten des Mappings, im Einrichtungsdialog, bei der Kalibrierung, während einer Pause nach Standby, beim Wechsel zu einem Profil ohne Freigabe und beim normalen Beenden fordert yPadder für zuvor genutzte Kanäle den neutralen Zustand an. Die Lichtleiste erhält RGB 0/0/0, die Trigger den Aus-Befehl. Die ursprüngliche Farbe anderer Anwendungen lässt sich damit nicht wiederherstellen.
- Lehnt SDL einen Befehl ab, widerruft yPadder die Freigaben für dieses Gerät und fordert das Zurücksetzen an. Bei einem Fehler wiederholt es die Rücknahme während des Betriebs höchstens einmal pro Sekunde. Beim Beenden versucht es die Rücknahme bis zu dreimal. Bei Verbindungsverlust oder Absturz lässt sich die physische Rücknahme nicht garantieren. Nach neuer Verbindung startet yPadder ohne Freigabe.
- Über Bluetooth können [erweiterte SDL-Berichte](https://wiki.libsdl.org/SDL3/SDL_HINT_JOYSTICK_ENHANCED_REPORTS) die Nutzung mit anderen DirectInput-Anwendungen bis zur nächsten Verbindung beeinträchtigen. Die Farbe kann während des Verbindungsaufbaus verzögert erscheinen. yPadder erzwingt keine globale Änderung des Berichtmodus.
- Die Implementierung nutzt [SDL_SetGamepadLED](https://wiki.libsdl.org/SDL3/SDL_SetGamepadLED) und [SDL_SendGamepadEffect](https://wiki.libsdl.org/SDL3/SDL_SendGamepadEffect). Der [SDL3-PS5-Treiber](https://github.com/libsdl-org/SDL/blob/release-3.4.18/src/joystick/hidapi/SDL_hidapi_ps5.c) übernimmt die USB- und Bluetooth-Rahmen. Die [Diskussion zur Triggerausgabe in SDL](https://github.com/libsdl-org/SDL/issues/5125) und die [Beschreibung der Trigger-Effekte](https://gist.github.com/Nielk1/6d54cc2c00d2201ccb8c2720ad7538db) erläutern die herstellerspezifischen Daten.

## Offene Praxisprüfung

Für USB und Bluetooth je einen getrennten Versuch protokollieren. Windows-Version, Controller-Modell, Firmware, SDL-Version und weitere aktive Controller-Software festhalten. Jeweils die gemeldeten Tasten, Gyro, Touchpad, kurze Vibration, zwei verschiedene Ebenenfarben und die getrennte Reaktion von L2 und R2 prüfen. Abschließend Mapping anhalten, Profil wechseln, normal beenden und bei einem zweiten Durchlauf unter aktiven Effekten trennen. Nach Wiederverbindung müssen die Freigaben aus sein. Pro Schritt die sichtbare oder spürbare Wirkung vermerken. Erst nach dokumentierter Prüfung den jeweiligen Tabellenstatus ändern.

Für reproduzierbare Prüfungen ohne physische Effekte dienen `cargo test --locked -p yp-input --lib dualsense`, `cargo test --locked -p yp-app --lib runtime::dualsense` und im Verzeichnis `app` der Aufruf `npm run test:ui -- tests/dualsense.spec.ts`.

## Virtuelle Geräte in 2.0

| Kombination | Ergebnis | Offen |
|---|---|---|
| ViGEmBus 1.21.442.0, Windows x64, zwei virtuelle Xbox-360-Controller | Treibersignatur lokal geprüft. XInput und SDL3 erkannten beide Ausgänge zusätzlich zu zwei vorhandenen Xbox-Geräten. Analogwerte und Vibrationsbefehle konnten den Plätzen zugeordnet werden. | Test in Spielen, Hotplug echter Controller und Motorwirkung |
| Gemeinsame Bedienung eines Platzes | Automatisiert mit simulierten Eingabewerten geprüft | Gemeinsames Spielen mit zwei Personen |
| Externer HidHide-Client | Bedienung mit simulierter Schnittstelle geprüft. Keine automatischen Änderungen an Geräten. | Reale Sichtbarkeit je Spiel und Rückweg mit installiertem HidHide |

### Treiberentscheidung

- Die [Pflege von ViGEmBus ist eingestellt](https://docs.nefarius.at/projects/ViGEm/End-of-Life/). Die experimentelle Ausgabe spricht einen bereits installierten Treiber über [vigem-client 0.1.4](https://crates.io/crates/vigem-client/0.1.4) an. Der MIT-Lizenztext des Clients ist unter Virtuelle Pads einsehbar. Das Projekt verteilt keine Treiberdateien, installiert keinen Dienst und verlangt für dieses Modul keinen Lizenzkauf.
- Der optionale [HidHide-Client](https://github.com/nefarius/HidHide/blob/master/INSTALL_LAYOUT.md) wird ausschließlich auf ausdrücklichen Wunsch geöffnet. Vor dem Entfernen von yPadder die manuelle Geräteauswahl im Client zurücknehmen. Anschließend yPadder beenden und deinstallieren oder den portablen Ordner nach Datensicherung entfernen. Vorhandene Treiber bleiben für andere Programme installiert. Prüfe vor einem separaten Entfernen, welche Programme auf sie angewiesen sind. Installation und vollständige Deinstallation fremder Treiber wurden auf dem Testsystem nicht durchgeführt.
- [libvirtualhid](https://app.lizardbyte.dev/libvirtualhid/virtual-hid-driver/) erfordert für virtuelle Gamepads unter Windows eine Lizenz. Für diese Version wurde keine Lizenz erworben. Verteilungsrechte und Preis für eine Integration in yPadder sind ungeklärt. Es gibt keine XInput-Zusage dafür.

### Verhalten bei Verbindungsfehlern

Beim Anlegen prüft yPadder die neu hinzugekommenen XInput-Plätze mit einem minimalen Achsenwert von 1 bzw. −1 und der Rückkehr zur Nullstellung. Bei keinem eindeutigen Ergebnis bricht der Start ab. Neue Xbox-360-Geräte werden auf den virtuellen Bus geprüft. Ist der Ursprung nicht feststellbar, kann die erneute Auswahl eines Geräts erst nach dem Trennen der virtuellen Ausgabe möglich sein.

Ausbleibende Meldungen führen zu einer neutralen Ausgabe. Der Hilfsprozess gibt Geräte beim Schließen der Verbindung frei. Bei einem Fehler endet die Weiterleitung mit deaktiviertem Mapping. Der Treiber und ein eventuell separat konfiguriertes HidHide bleiben davon unberührt.
