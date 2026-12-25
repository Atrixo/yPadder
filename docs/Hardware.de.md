# Geräteprüfung für yPadder 1.0

[English](Hardware.md)

## Messung unter Windows x64

Zwei angeschlossene Xbox-Controller blieben während der Messung in Ruhe. Der Standardzugriff über SDL3 erkannte einen Controller über Bluetooth mit gemeldeten 100 % Akku und den zweiten per Kabel. Beide hatten unterschiedliche Gerätekennungen. XInput lieferte für beide einen Steckplatz und keine verwertbaren Akkuwerte. Die Anzeige lässt den Transport in diesem Fall offen. Die [XInput-Gerätefähigkeiten](https://learn.microsoft.com/en-us/windows/win32/api/xinput/ns-xinput-xinput_capabilities) allein reichten bei diesen Geräten nicht aus, um die aktive Verbindung zuverlässig zu unterscheiden.

| Messwert | SDL3 | XInput |
|---|---:|---:|
| Laufzeit | 120 s | 60 s |
| Gemeinsame Abfragen beider Geräte | 30.000 | 15.000 |
| Mittlere Frequenz | 250 Hz | 250 Hz |
| Zusätzliche Geräteauskünfte | 240 | 120 |
| Median der Abfragedauer | 44 µs | 12 µs |
| 95. Perzentil der Abfragedauer | 85 µs | 15 µs |
| 99. Perzentil der Abfragedauer | 166 µs | 26 µs |
| Längste Abfrage | 4,751 ms | 2,828 ms |
| 99. Perzentil des Startabstands | 4,251 ms | 4,261 ms |
| Größter Startabstand | 10,289 ms | 7,199 ms |
| Trennungen | 0 | 0 |

Gemessen wurde die Zeit in `Backend::poll` im lokalen Debug-Build. Der Startabstand erfasst zusätzlich den Einfluss der Windows-Zeitplanung. Beides sind Werte für diesen Rechner, keine Messung der gesamten Verzögerung bis zur Spielreaktion. Pro Controller trat in jedem Lauf ein initiales Zustandsereignis auf. Die Eingabewerte lagen im gültigen Bereich.

### Nachstellen

Im Projektverzeichnis mit angeschlossenen Controllern ausführen. Die Zahl gibt die Dauer in Sekunden an. Der Test erzeugt keine Tastatur-, Maus- oder Vibrationsausgabe. Die erste Zusammenfassung nennt das tatsächlich verwendete Backend.

```powershell
cargo run --locked -p yp-input --example hardware_check -- 120
cargo run --locked -p yp-input --example hardware_check -- --xinput 60
cargo test --locked -p yp-input --no-default-features
```

In einer getrennten portablen Windows-Testinstanz wurden zwei Geräte verschiedenen leeren Profilen zugewiesen. Beide Zuweisungen blieben nach dem Speichern bestehen. Auch ein Profil aus einer Vorlage und eine Sicherung eines bearbeiteten Profils wurden im portablen Datenverzeichnis geprüft.

## Automatisierte Belastungsfälle

- In 60 simulierten Sekunden bei 250 Hz wurden statt 14.640 noch 3.840 vollständige Statusdaten für die Oberfläche aufgebaut. Das entspricht 73,8 % weniger Aufbauten in diesem Leerlaufszenario. Die Zahl regelmäßiger Statusmeldungen blieb bei 120. Ein separater Test erfasste 500 aufeinanderfolgende Tastenwechsel unmittelbar. Diese Zählung sagt nichts über eine prozentuale CPU-Ersparnis aus.
- Ein eigener Windows-Prozess mit deaktivierten physischen SDL-Treibern erzeugt zwei gleichartige virtuelle Pads. Der Test prüft beide Sticks, Trigger, Tasten, getrennte Vibrationsbefehle über Rückrufe, 250 gleichzeitige Zustandswechsel, das Abziehen unter Last und die Wiederverbindung. Ausführen mit `cargo test --locked -p yp-input --test virtual_gamepads`.
- Die Mehrspielertests prüfen zwei aktive Geräte, gemeinsam gehaltene Tasten, Freigaben, Trennung während einer simulierten zehnminütigen Pause sowie die Rückkehr bei neutralen Eingaben.
- Verzögerungen ab einer halben Sekunde unterbrechen die Ausgabe. Die Tests prüfen, dass Maus, Mausrad, Makros und Vibration beim Wiederanlaufen keine aufgestauten Aktionen abspielen.
- Die Tests für den Ersatzbetrieb prüfen Kalibrierbereich, Hotplug, Gerätesuche, Vibration ohne Verbindung, Akkustufen und widersprüchliche Verbindungsdaten.

## Grenzen

Die Messung erfasst keine aktive Betätigung, echte Motorwirkung, physische Trennung und Wiederverbindung oder Eingabe in laufenden Spielen. Weitere Modelle wie DualSense oder Switch Pro sowie deren Gyro- und Touchfunktionen wurden nicht physisch geprüft. Zur Prüfung am eigenen Gerät dient die [Testcheckliste](../TESTING.de.md).
