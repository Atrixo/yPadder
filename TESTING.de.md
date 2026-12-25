# Testcheckliste

[English](TESTING.md)

Diese Checkliste enthält auch manuelle Tests für Geräte und Spiele. Die [dokumentierten Messungen](docs/Hardware.de.md) nennen separat, welche Geräte tatsächlich geprüft wurden. Starte die App mit `npm run tauri dev` im Ordner `app`.

Vorbereitung: Controller anschließen, ein neues Profil „Test“ anlegen, Mapping einschalten (Schalter oben rechts oder Strg+M) und zum Ausprobieren einen Texteditor öffnen.

## 1. Tray und Hintergrundbetrieb (#5)

- [ ] Fenster schließen (X oben rechts): Das Fenster verschwindet, das Tray-Symbol bleibt, das Mapping läuft weiter (Taste A tippt noch).
- [ ] Linksklick auf das Tray-Symbol: Das Fenster erscheint wieder.
- [ ] Tray-Menü „Mapping aktiv“ abhaken: Tasten tun nichts mehr, der Schalter in der App steht auf aus.
- [ ] Tray-Menü „Profil“: Ein anderes Profil wählen; die App zeigt es an.
- [ ] Tray-Menü „Beenden“: Die App ist ganz beendet, keine Taste bleibt hängen.
- [ ] Einstellungen → „Schließen minimiert in den Tray“ aus: X beendet die App.
- [ ] Einstellungen → „Mit Windows starten“ an: In `regedit` unter `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` steht `yPadder`; wieder aus: Der Eintrag ist weg.
- [ ] Neustart mit „Mapping beim Start einschalten“: Das zuletzt genutzte Profil ist geladen und aktiv.

## 2. Auto-Profile (#5)

- [ ] Zwei Profile anlegen, z. B. „Editor“ (A = Leertaste) und „Browser“ (A = Enter).
- [ ] Einstellungen → Auto-Profile: Kurz in den Browser wechseln, zurück, „aktualisieren“: Die Exe erscheint unter „Zuletzt aktive Programme“.
- [ ] Regel per Klick auf die Exe anlegen, Profil „Browser“ wählen.
- [ ] In den Browser wechseln: Das Profil wechselt automatisch (Titelleiste und Tray-Tooltip).
- [ ] Standardprofil „Editor“ setzen und in ein anderes Programm wechseln: Es wird „Editor“.
- [ ] Regel deaktivieren (Haken aus): Der Wechsel passiert nicht mehr.

## 3. Auslöseart, Turbo und Einrasten (#6)

Alles auf Taste A im Profil „Test“:

- [ ] **Drücken** = `Q`: Q wird gehalten, solange A gedrückt ist.
- [ ] „+ Auslöseart“ → **Halten** (400 ms) = `E`: Die Rückfrage „Drücken in Tippen umwandeln?“ mit „Beide behalten“ beantworten. Kurz drücken ergibt nur Q, lang drücken ergibt Q und nach 0,4 s zusätzlich E; die Ablauf-Box beschreibt genau das.
- [ ] Drücken-Belegung entfernen, **Tippen** = `T` hinzufügen: Kurz tippen ergibt ein kurzes T; lang halten ergibt nur E, kein T.
- [ ] **Doppeltipp** = `D` hinzufügen: Zweimal schnell tippen ergibt D. Einmal tippen ergibt T, aber mit etwa 0,25 s Verzögerung.
- [ ] Hold-Zeit auf 1000 ms stellen: E kommt spürbar später.
- [ ] Taste B = `W`, **Einrasten** an: Einmal drücken läuft W dauerhaft, nochmal drücken stoppt es.
- [ ] Taste X = `Space`, **Turbo** an, 10 Hz: Gedrückt halten ergibt etwa 10 Leerzeichen pro Sekunde; der Regler auf 30 Hz macht es deutlich schneller.
- [ ] Turbo und Einrasten zusammen auf einer Taste: Einmal drücken ergibt Dauerfeuer, nochmal drücken stoppt.

## 4. Sticks und Maus (#7)

- [ ] Rechten Stick wählen, Modus **Maus**: Der Mauszeiger folgt dem Stick und bewegt sich auch diagonal gleichmäßig.
- [ ] **Tempo** auf 3000 px/s: Der Zeiger ist deutlich schneller.
- [ ] **Anlauf** auf 600 ms: Der Zeiger startet langsam und wird schneller; bei 0 ms ist er sofort voll schnell.
- [ ] **Präzisionstaste** = Schulter RB, Präzision 25 %: Mit gehaltenem RB bewegt sich der Zeiger viel langsamer.
- [ ] Kurve **Linear** gegen **Sehr weich**: Bei „Sehr weich“ lässt sich der Zeiger feiner steuern.
- [ ] Kurve **Eigene**: Punkte ziehen, dann bewegen; der Live-Punkt (türkis) läuft auf der Kurve mit.
- [ ] **Deadzone innen** auf 5 %: Driftet der Zeiger ohne Berührung? Dann den Wert erhöhen, bis er stillsteht. Den Wert hier notieren: ____
- [ ] **Anti-Deadzone** auf 20 %: Schon minimaler Ausschlag bewegt den Zeiger spürbar.
- [ ] Linker Stick, Modus **Richtungen**, Vorlage **WASD**: Stick nach oben ergibt W, nach rechts D usw.; schräg ergibt zwei Tasten.
- [ ] **Diagonalen** auf 0°: Schräg ergibt nur noch eine Taste.
- [ ] Deadzone-Form **Achsen**: Fast gerade nach oben ergibt nur W, ohne seitliches A/D.
- [ ] App schließen und neu öffnen: Alle Stick-Einstellungen sind gespeichert.

## 5. Ebenen (#8)

- [ ] „+ Ebene“ anlegen und in „Kampf“ umbenennen (Name eingeben, Enter).
- [ ] Ebene „Kampf“ wählen, unter „Aktiviert durch“ Schulter LB + „halten“ → „Festlegen“. Der Chip zeigt „Kampf · LB“ statt „nicht erreichbar“.
- [ ] Ebene **Kampf**, Taste A = `F`.
- [ ] A allein ergibt die Basis-Belegung; LB halten und A ergibt F; LB loslassen und A ergibt wieder die Basis-Belegung.
- [ ] Bei gehaltenem LB pulsiert der Chip „Kampf“ in der Ebenenleiste.
- [ ] A halten, dann LB drücken und A loslassen: Die Basis-Taste wird sauber losgelassen und bleibt nicht hängen.
- [ ] „Unbelegte Tasten aus der Basis“ an: In „Kampf“ machen nicht belegte Tasten (z. B. B) dasselbe wie in der Basis. Aus: Sie tun in „Kampf“ nichts.
- [ ] LB auf „Kampf umschalten“ ändern: Einmal drücken bleibt in Kampf, nochmal drücken kehrt zur Basis zurück.
- [ ] Taste Start → „Zu Kampf wechseln“; in Kampf: Start → „Zurück zu Basis“: Hin- und Zurückspringen funktioniert.
- [ ] Ebene „Kampf“ löschen: Ihre Belegungen und die LB-Umschaltung sind weg, die Basis ist unverändert.

## 6. Xpadder-Import

- [ ] Ein echtes Xpadder-Profil mit mehreren Sets importieren: Die Sets erscheinen als Ebenen mit ihren Namen.
- [ ] Set-Wechsel per Taste funktioniert wie in Xpadder (momentan bzw. umschaltend).
- [ ] Ein Profil, bei dem ein Stick die Maus steuert: Der Stick steht nach dem Import im Modus „Maus“.
- [ ] Hinweise beim Import (unten im Inspector) lesen und auffällige notieren.

## 7. Notfall-Schalter und Einzelinstanz

- [ ] Einstellungen → Notfall: Standard ist Ansicht + Menü, 1,0 s, `Ctrl+Alt+Pause`.
- [ ] Mapping an, A (z. B. Leertaste) gedrückt halten, dazu Ansicht + Menü 1 s halten: Mapping geht aus, die Leertaste ist sofort losgelassen, der Schalter in der App und das Tray-Häkchen sind aus.
- [ ] Kombination nochmal 1 s halten: Mapping ist wieder an; Ansicht und Menü lösen dabei ihre eigenen Belegungen nicht aus, bis sie losgelassen sind.
- [ ] `Ctrl+Alt+Pause` auf der Tastatur: Mapping schaltet um, auch wenn ein anderes Fenster im Vordergrund ist.
- [ ] Eigenes Tastenkürzel aufnehmen (z. B. `Ctrl+Shift+F12`): Funktioniert; ein schon belegtes Kürzel zeigt eine Fehlermeldung.
- [ ] Notfall-Schalter aus: Weder Kombination noch Tastenkürzel reagieren.
- [ ] yPadder ein zweites Mal starten (Exe doppelklicken): Kein zweites Fenster, das laufende kommt nach vorne.
- [ ] Mit Argumenten starten, während yPadder läuft: `yp-app.exe --profile "Test"` wechselt das Profil ohne Fenster; `--toggle`, `--enable` und `--disable` schalten das Mapping.

## 8. Makros

- [ ] Taste Y → „+ Mehr“ → „+ Neues Makro …“: Der Editor öffnet sich.
- [ ] „Aufnehmen“, im Editor `h`, `a`, `l`, `l`, `o` tippen, „Aufnahme stoppen“: Die Schritte erscheinen mit gemessenen Wartezeiten, oben steht die Gesamtdauer.
- [ ] Name „Hallo“, Speichern: Auf Y erscheint der Chip „▶ Hallo“.
- [ ] Mapping an, Texteditor öffnen, Y drücken: „hallo“ wird im aufgenommenen Rhythmus getippt.
- [ ] Chip anklicken: Der Editor öffnet das Makro wieder; eine Wartezeit auf 500 ms ändern, speichern und erneut ausführen: Die Pause ist spürbar länger.
- [ ] Schritte per Ziehen umsortieren: Die Reihenfolge ändert sich, beim Ausführen ebenso.
- [ ] Wiederholung **Solange gehalten**: Y halten tippt das Makro immer wieder, Loslassen stoppt sofort und keine Taste bleibt hängen.
- [ ] Wiederholung **Ein/Aus**: Einmal Y startet die Schleife, nochmal Y stoppt sie.
- [ ] „+ Maus …“ → Linksklick einfügen: Das Makro klickt.
- [ ] Während ein Makro in der Schleife läuft, den Notfall-Schalter auslösen: Alles stoppt, nichts bleibt gedrückt.
- [ ] Makro löschen (im Editor): Der Chip verschwindet auch von der Taste.
- [ ] Xpadder-Profil mit `PAUSE` in einer Belegung importieren: Daraus wird ein Makro mit dem Namen des Ziels; dafür erscheint kein Hinweis mehr.

## 9. Bedienung

- [ ] Die Pad-Übersicht zeigt neben jedem Bedienelement seine Belegung (z. B. „Leertaste“, „WASD“, „Maus“); unbelegte stehen als „nicht belegt“ da.
- [ ] Bei ausgeschaltetem Mapping eine Taste am Controller drücken: Sie wird im Editor ausgewählt. Gilt auch für Trigger (durchdrücken) und Sticks (ganz auslenken).
- [ ] Eine leere Belegung anklicken („Klicken, dann Taste drücken“) und eine Taste drücken: Sie wird übernommen.
- [ ] „+ Mehr“ öffnet ein Menü mit Maus, Ebene wechseln und Makro; Esc oder ein Klick daneben schließt es.
- [ ] Stick: Die Reiter „Belegung“ und „Feinabstimmung“ trennen Richtungen bzw. Maus von Kurve und Deadzone.
- [ ] Profilnamen oben doppelklicken, umbenennen, Enter: Der Name ändert sich auch in der Liste, im Tray und in der Titelleiste.
- [ ] Profil, Ebene und Makro löschen fragt jeweils nach; Abbrechen oder Esc lässt alles stehen.
- [ ] Fehler (z. B. ein ungültiges Tastenkürzel) erscheinen unten rechts als Meldung.
- [ ] Ohne geöffnetes Profil erscheint die Startseite mit „Neues Profil“, Import und den vorhandenen Profilen.

## 10. Rückgängig, Kopieren und Tastenkürzel

- [ ] Eine Belegung ändern, dann Strg+Z: Der alte Stand ist zurück; Strg+Y stellt die Änderung wieder her. Die Pfeile ↶ ↷ oben tun dasselbe.
- [ ] Auch Stick-Einstellungen, Ebenen, Makros und Umbenennen lassen sich rückgängig machen; nach dem Wechsel in ein anderes Profil beginnt der Verlauf neu.
- [ ] Taste A wählen, Strg+C, Taste B wählen, Strg+V: B hat jetzt die Belegung von A (alle Auslöser).
- [ ] Linken Stick kopieren und auf den rechten einfügen: Die vier Richtungen werden übernommen. Einfügen eines Sticks auf eine Taste ergibt eine Fehlermeldung.
- [ ] Entf leert die gewählte Taste; die Meldung weist auf Strg+Z hin.
- [ ] Menü „⋯“ neben dem Profilnamen: Umbenennen, Duplizieren (legt „… (Kopie)“ an und öffnet sie), Profilordner öffnen (Explorer), Löschen.
- [ ] Neben jeder Auslöser-Marke (außer „Drücken“) steht eine kurze Erklärung; mit mehreren Auslösern erscheint eine Ablauf-Box.
- [ ] „⌨ Tastenkürzel“ unten oder `?` öffnet die Übersicht, Esc schließt sie.

## 11. Überarbeitung nach UX-Review

- [ ] Fenster auf 960×620 verkleinern: Das Pad zeigt die Belegungen als lesbare Liste unter dem Controller; ab etwa 1150 px Breite erscheinen wieder die Beschriftungen mit Führungslinien.
- [ ] Taste aufnehmen und Esc drücken: Esc wird belegt. Abbrechen geht über „Abbrechen“ oder einen Klick daneben.
- [ ] „+ Mehr“ → Sondertasten (Windows-Taste, Druck, Medien) und F13 bis F24 lassen sich belegen.
- [ ] Turbo: „Tempo“ und „Ein-Anteil“ zeigen den Wert schon beim Ziehen.
- [ ] Auf einer Ebene mit „Unbelegte Tasten aus der Basis“ zeigen geerbte Belegungen „↳ …“ gedämpft; „Für diese Ebene überschreiben“ kopiert sie.
- [ ] Makro-Editor: Titel nennt die Taste, Esc oder „Abbrechen“ fragt bei Änderungen nach, Alt+↑/↓ verschiebt Schritte, „▶ Testen“ markiert die Schritte im Takt.
- [ ] Löschen-Dialoge haben „Abbrechen“ im Fokus; Enter löscht also nicht sofort.
- [ ] Pad mit Tab erreichen, Pfeiltasten wechseln das Bedienelement mit sichtbarem Fokusrahmen; Kurvenpunkte lassen sich mit Pfeiltasten verschieben.
- [ ] Unten rechts erscheint nach Änderungen kurz „✓ Gespeichert“.
- [ ] Erste Belegung bei ausgeschaltetem Mapping: Meldung mit „Einschalten“.
- [ ] „+ Neues Profil“ auf der Startseite legt sofort ein Profil an und öffnet die Umbenennung.

## 12. Schutz vor versehentlichem Profilwechsel

Vorbereitung: zwei Profile und eine Auto-Profil-Regel für ein Programm (z. B. den Browser).

- [ ] Mit Alt+Tab durch die Fenster blättern, ohne loszulassen: Es wird nicht gewechselt. Erst wenn das Programm etwa 0,7 s im Vordergrund ist, wechselt das Profil.
- [ ] Taskleiste, Startmenü, Windows-Suche oder eine Benachrichtigung anklicken: Kein Wechsel.
- [ ] Im Browser einen Stick ausgelenkt oder eine Taste gehalten lassen und das Fenster wechseln: Der Wechsel passiert erst, wenn der Controller ruht.
- [ ] Nach einem automatischen Wechsel erscheint „Automatisch zu … gewechselt (programm.exe)“ mit „Zurück zu …“; der Knopf stellt das alte Profil wieder her.
- [ ] Pause-Symbol oben neben Rückgängig klicken (es erscheint der Chip „Auto-Wechsel pausiert“): Auto-Profile wechseln nicht mehr. Dasselbe über das Tray-Menü „Profil fixieren“; beide Stellen zeigen den gleichen Zustand.
- [ ] Einstellungen → „Wechsel nach“ auf 0 s: Wechsel sofort. Auf 3 s: deutlich verzögert.
- [ ] Bei einem Programm unter „Zuletzt aktive Programme“ auf „ignorieren“ klicken: Es löst keinen Wechsel mehr aus und steht unter „Nie wechseln bei“.

## 13. Programme mit Administratorrechten

- [ ] yPadder normal starten, dann den Task-Manager (läuft als Administrator) in den Vordergrund holen: Oben erscheint ein gelber Hinweis „Taskmgr.exe läuft mit Administratorrechten …“, und Windows zeigt einmalig eine Benachrichtigung.
- [ ] Zurück in ein normales Programm wechseln: Der Hinweis verschwindet.
- [ ] „Als Administrator neu starten“ im Hinweis (oder im Tray-Menü): Windows fragt nach; nach „Ja“ startet yPadder neu mit demselben Profil, gleichem Mapping-Zustand und dem Abzeichen „Administrator“ in der Titelleiste. Belegungen wirken jetzt auch im Task-Manager.
- [ ] Bei der Windows-Rückfrage „Nein“ wählen: Eine Meldung erscheint, yPadder läuft normal weiter.
- [ ] Einstellungen → „Mit Windows starten“ und „Mit Administratorrechten starten“: Windows fragt einmal nach. In der Aufgabenplanung steht „yPadder (Administrator)“, der Autostart-Eintrag in der Registry ist weg. Nach Neuanmeldung startet yPadder ohne Rückfrage als Administrator (auch im Akkubetrieb).
- [ ] Haken wieder entfernen: Die Aufgabe wird nach einer Rückfrage gelöscht, der normale Autostart-Eintrag ist zurück.

## 14. Weitere Controller (SDL3)

- [ ] Xbox-Controller wie bisher: wird erkannt (Name z. B. „XInput Controller #1“ oder „Xbox Series X Controller“), alle Tasten, Sticks und Trigger reagieren in der Pad-Übersicht.
- [ ] DualSense oder DualShock 4 per USB und per Bluetooth: wird erkannt, die Beschriftungen wechseln auf ✕ ○ □ △, L1/R1, L2/R2, Create/Options. Die Trigger laufen stufenlos.
- [ ] Switch-Pro-Controller oder 8BitDo im Switch-Modus: Beschriftungen B/A/Y/X, L/R, ZL/ZR, −/+. Die untere Taste (B) entspricht positionsgleich „A“ bei Xbox.
- [ ] Controller im laufenden Betrieb ab- und wieder anstecken: Die Anzeige „Kein Controller verbunden“ erscheint und verschwindet wieder, Belegungen wirken danach weiter.
- [ ] yPadder minimiert im Tray, ein Spiel im Vordergrund: Eingaben kommen weiter an (Hintergrund-Ereignisse).
- [ ] Vibration (sofern ein Profil sie nutzt) funktioniert mit DualSense und Xbox.
- [ ] Hinweis: Steam Input kann PlayStation- und Switch-Controller zusätzlich als virtuellen Xbox-Controller melden; das behandelt Schritt 4.

## 15. Steam Input und mehrere Controller

- [ ] Steam starten, DualSense oder Switch-Controller anschließen: In der Seitenleiste erscheint „Steam kann Eingaben verdoppeln“; „Mehr“ klappt die Erklärung auf; „Steam-Einstellungen“ öffnet die Controller-Einstellungen von Steam; „Verstanden“ blendet den Hinweis dauerhaft aus.
- [ ] Mit nur einem Xbox-Controller und Steam erscheint der Hinweis nicht.
- [ ] In Steam das Desktop-Layout für den Controller aktiv lassen und Mapping einschalten: Eingaben kommen doppelt an (erwartet). Desktop-Layout in Steam ausschalten: Nur noch yPadder reagiert.
- [ ] Ein Spiel über Steam starten, während yPadder läuft: yPadder zeigt keinen zusätzlichen „Steam Virtual Gamepad“, nur den echten Controller.
- [ ] Zwei Controller anschließen: Beide stehen in der Seitenleiste. Der zuletzt benutzte wird automatisch aktiv (grüner Punkt), ein Wechsel lässt keine Taste hängen.
- [ ] Pin-Symbol neben einem Controller klicken: Er ist fest gewählt, der andere wird ignoriert – auch nach einem Neustart von yPadder. Nochmal klicken: wieder automatisch.

## 16. Bildschirmtastatur und Desktop-Modus

- [ ] Startseite → „Desktop-Vorlage“: Ein Profil „Desktop“ entsteht. Mapping an: linker Stick = Maus (RB halten = langsam), rechter Stick = Mausrad, A/RT = Linksklick, B/LT = Rechtsklick, X = Enter, Y = Esc, Steuerkreuz = Pfeiltasten, Menü = Windows-Taste, LB = Browser zurück.
- [ ] Notepad öffnen und „Ansicht“ drücken: Die Bildschirmtastatur erscheint unten mittig über allen Fenstern; Notepad behält den Fokus (Cursor blinkt weiter).
- [ ] Mit Steuerkreuz oder linkem Stick wählen (Halten wiederholt), A tippt: Text erscheint in Notepad – auch ä, ö, ü, ß, € (AltGr+e), @ (AltGr+q).
- [ ] B = Rücktaste, X = Leertaste, Y = Umschalt (einmal für den nächsten Buchstaben, zweimal feststellen), Start = Enter, LB/RB = Cursor nach links/rechts.
- [ ] Während die Tastatur offen ist, lösen die normalen Belegungen nichts aus (A klickt nicht), und keine Taste bleibt hängen.
- [ ] „Ansicht“ erneut oder „Schließen“: Die Tastatur verschwindet; „Ansicht“ öffnet sie nicht sofort wieder, solange die Taste noch gehalten wird.
- [ ] Mit der Maus auf Tasten klicken funktioniert ebenfalls, ohne Notepad den Fokus zu nehmen.
- [ ] Tray-Menü „Bildschirmtastatur“ öffnet und schließt sie auch ohne Mapping.
- [ ] Inspector → „+ Mehr“ → Aktionen → „Bildschirmtastatur ein/aus“ lässt sich auf jede Taste legen.
- [ ] Einstellungen → Auto-Profile → „Desktop-Vorlage anlegen und hier verwenden“: Das Desktop-Profil wird Standard, sobald kein Spiel-Profil passt.

## 17. Gyro und Touchpad (DualSense, DualShock 4, Switch Pro)

- [ ] Im Pad den Eintrag „Gyro“ wählen: Die Balken für Neigen, Drehen und Rollen bewegen sich mit dem Controller. Mit einem Xbox-Controller erscheint der Hinweis, dass kein Gyro vorhanden ist.
- [ ] „Gyro steuert die Maus“ an, Mapping an: Den Controller nach rechts drehen bewegt den Zeiger nach rechts, nach oben neigen nach oben. Falls eine Richtung falsch ist: „umkehren“ prüfen und melden.
- [ ] Controller ruhig hinlegen: Der Zeiger driftet nicht (sonst „Ruhezone“ erhöhen).
- [ ] „Aktiv: Nur solange gehalten“ + R1: Gyro wirkt nur mit gedrückter R1. „Außer solange gehalten“: R1 pausiert den Gyro (zum Nachgreifen).
- [ ] „Waagerecht durch: Seitlich neigen“: Den Controller seitlich kippen bewegt den Zeiger waagerecht.
- [ ] Im Pad den Eintrag „Touchpad“ (oder die Touchpad-Fläche in der Grafik) wählen: Finger auf dem Touchpad erscheinen live als Punkte.
- [ ] „Touchpad als Trackpad“ an: Ein Finger bewegt den Zeiger, kurzes Antippen klickt, zwei Finger hoch/runter scrollen.
- [ ] Den Touchpad-Klick unten wie eine Taste belegen (z. B. Rechtsklick) – funktioniert unabhängig vom Trackpad.
- [ ] Profil speichern und neu laden: Gyro- und Touchpad-Einstellungen bleiben erhalten; Strg+Z macht Änderungen rückgängig.

## 18. Überarbeitung nach UX-Review 2

**Tastennamen je Controller**
- [ ] Mit DualSense: Pad, Inspector, Toasts („Taste ✕ geleert“), Ebenen-Auswahl „Aktiviert durch“, Gyro-Taste, Notfall-Tasten und die Hilfe der Bildschirmtastatur zeigen ✕○□△, L1/R1, L2/R2, Create/Options. Mit Switch-Controller entsprechend B/A/Y/X, L/R, ZL/ZR, −/+.
- [ ] Xbox- und PlayStation-Controller gleichzeitig: Einen per Pin fixieren – die Beschriftungen folgen dem fixierten Controller und springen nicht beim Drücken am anderen.
- [ ] In der Seitenleiste steht unter dem Namen die Familie (Xbox, PS, Switch), bei mehreren Controllern zusammen mit „steuert gerade“ bzw. „verbunden“.

**Bedienung mit dem Controller** (Mapping aus, yPadder im Vordergrund)
- [ ] Im Editor steht „Taste drücken zum Auswählen · B 600 ms halten zum Navigieren“. Der Hinweis bleibt bei 960 × 620 vollständig sichtbar. B gedrückt halten, dann mit dem Steuerkreuz navigieren.
- [ ] Im Pad wählt ein Tastendruck die Taste aus. B halten (ca. 0,6 s) verlässt das Pad; danach bewegen Steuerkreuz und linker Stick den Fokus.
- [ ] LB/RB wechseln zwischen Seitenleiste, Pad, Inspector und sichtbaren Meldungen. A klickt das fokussierte Element, B geht zurück (schließt Menüs/Dialoge, verlässt die Einstellungen).
- [ ] Bei Reglern und Auswahllisten ändern links/rechts den Wert.
- [ ] Menü/Options halten + A schaltet das Mapping ein bzw. aus.
- [ ] In den Einstellungen „yPadder mit dem Controller bedienen“ ausschalten: Der Controller-Modus ist aus.

**Kopfzeile und Menüs**
- [ ] Fenster schmaler als 1100 px: Der Mapping-Schalter zeigt „An“/„Aus“.
- [ ] Profilmenü („⋯“-Symbol): Umbenennen, Duplizieren, Ordner, Löschen funktionieren.
- [ ] „Maus, Makro …“: Das Suchfeld hat sofort den Fokus; Tippen filtert (z. B. „rad“ → Mausrad). Maus und Makro stehen oben; Sondertasten und F13–F24 lassen sich aufklappen.

**Gyro und Touchpad**
- [ ] Mit Xbox-Controller ohne aktives Gyro/Touchpad im Profil: Keine Gyro- oder Touchpad-Einträge im Pad.
- [ ] Gyro „Nur solange gehalten“ + R1, R1 zusätzlich mit einer Taste belegt: Im Pad steht bei R1 „… · Gyro“, im Inspector von R1 der Hinweis mit „Gyro öffnen“, im Gyro-Panel die Warnung über die Doppelbelegung.
- [ ] Regler sind gedimmt, solange Gyro bzw. Trackpad aus ist; der Inspector-Kopf zeigt „Gilt für alle Ebenen“.
- [ ] Gyro gewählt, Strg+C oder Entf: Hinweis, dass es nichts zu kopieren gibt.
- [ ] Ebenen-Auswahl „Aktiviert durch“ bietet weder „Gyro“ noch „Touchpad“ an (Touchpad-Klick nur mit Touchpad-Controller).

**Bildschirmtastatur**
- [ ] Bei offener Tastatur: Rechter Stick bewegt die Maus, R2/RT klickt – ohne die Tastatur zu schließen. Gyro und Trackpad wirken, falls im Profil an.
- [ ] Neue Tasten: Esc (Zeile 2 rechts), Strg (unten; z. B. Strg + a markiert alles), ⇪ hält Großschreibung dauerhaft, ⇧ nur für ein Zeichen.
- [ ] Mit zwei Monitoren: Die Tastatur öffnet auf dem Monitor des Vordergrundfensters. Verschoben und wieder geöffnet: gleiche Position.
- [ ] L3 dockt die Tastatur oben bzw. unten an.
- [ ] Die Hilfezeile ist aus 2–3 m lesbar und zeigt die Tastensymbole des Controllers.

**Administrator-Hinweis**
- [ ] Task-Manager öffnen, Mapping aus oder Controller unbenutzt: Kein Hinweis, keine Benachrichtigung.
- [ ] Spiel als Administrator, Mapping an und Controller benutzt (oder Regel vorhanden): Hinweis erscheint. Unter „Mehr“: „Immer als Administrator starten …“ springt zur Einstellung, „Für dieses Programm nicht mehr anzeigen“ setzt es auf die Ignorierliste.
- [ ] „Als Administrator neu starten“, Windows-Abfrage ablehnen: Meldung „Neustart abgebrochen …“, yPadder läuft weiter. Das Badge „Administrator“ in der Titelleiste ist grün.

**Profile und Einstellungen**
- [ ] „Zurück zu … und fixieren“ nach automatischem Wechsel: Nach Alt+Tab ins Spiel bleibt das Profil.
- [ ] Gerade pausiert: In den Einstellungen steht „Gerade pausiert (Profil fixiert) – Fortsetzen“.
- [ ] „Erst wechseln, wenn der Controller ruht“ + Stick halten: Fußzeile zeigt „Wechsel zu … wartet, bis der Controller ruht …“.
- [ ] Auto-Profile aus: Abhängige Felder sind gedimmt. Programme mit Regel erscheinen als „✓ exe → Profil“. „+ exe“ ordnet dem gerade geöffneten Profil zu. Regel löschen → „Rückgängig“ stellt sie wieder her.
- [ ] Desktop-Vorlage zweimal wählen: Beim zweiten Mal öffnet sich das vorhandene Profil (Neuanlage nur über „Trotzdem neu anlegen“). Der Toast bietet „Mapping einschalten“.
- [ ] Steam-Hinweis „Verstanden“, danach in den Einstellungen „Steam-Hinweis wieder anzeigen“: Er erscheint wieder.
- [ ] Fixierter Controller ausgeschaltet: Er bleibt gedimmt mit „nicht verbunden“ und „Lösen“ sichtbar.

## Notizen

Fehler bitte mit Schritt, Erwartung und tatsächlichem Verhalten notieren:

-

## 19. Überarbeitung nach UX-Review 3

**Fenster und Kopfzeile**
- [ ] Fenster auf die Mindestgröße (960 × 620) ziehen: Profilname und Mapping-Schalter sind vollständig sichtbar, nichts ist abgeschnitten.
- [ ] Die Titelleiste zeigt „yPadder / Profilname“ bzw. „yPadder / Einstellungen“.
- [ ] Der Administrator-Hinweis bleibt einzeilig; die beiden Nebenaktionen stehen unter „Mehr“.
- [ ] Profilmenü („⋯“): Kürzel stehen rechts. Mit Auto-Profilen gibt es „Dieses Profil festhalten“; danach zeigt die Kopfzeile „Auto-Wechsel pausiert“ und das Menü „Auto-Wechsel fortsetzen“.
- [ ] Scrollbalken sind überall schmal und passen zum hellen bzw. dunklen Design.

**Seitenleiste**
- [ ] Lange Controller-Namen umbrechen auf zwei Zeilen statt abgeschnitten zu werden.
- [ ] Hinweise (Steam, Kabel + Bluetooth) sind eine Zeile und klappen beim Klick auf.
- [ ] Profile werden nur noch über das Profilmenü gelöscht; „Einstellungen“ bleibt unten sichtbar, auch wenn die Liste scrollt.

**Pad und Belegungsliste**
- [ ] Unbelegte Felder zeigen nur den Tastennamen (gestrichelt); beim Überfahren oder Auswählen erscheint „+ belegen“.
- [ ] Gedrückte Tasten färben ihr Feld türkis ein, die Auswahl bleibt der violette Rahmen.
- [ ] Bei 1240 × 800 ist das Pad deutlich größer als vorher, die Beschriftungen im Pad sind gut lesbar – auch im hellen Design.
- [ ] Kleines Fenster: Die Liste ist einzeilig (Name links, Belegung rechts). Gyro über das Pad auswählen: Die Liste scrollt zum gewählten Feld.

**Inspector**
- [ ] Weit nach unten scrollen: Kopf mit Tastenname und Kopieren/Einfügen/Leeren bleibt sichtbar.
- [ ] „+ Auslöser“ öffnet dasselbe Menü wie „Maus, Makro …“ (mit Kurzbeschreibung rechts).
- [ ] „Halten“ zeigt „ab [400] ms“ und rechts „Entfernen“.
- [ ] „+ Taste“ ist der Hauptknopf; bei wenig Platz nach unten öffnet das Menü nach oben.
- [ ] „So verhält sich die Taste“ ist eingeklappt und zeigt beim Aufklappen den Ablauf.
- [ ] Gyro bzw. Trackpad aus: Die Regler sind grau.

**Ebenen**
- [ ] Neue Ebene bei Mindestgröße: Name, Option, „Löschen“ und „Festlegen“ sind vollständig sichtbar. Ohne Taste steht „ohne Taste“ (neutral), „Festlegen“ ist hervorgehoben.

**Makro-Editor und Dialoge**
- [ ] Neues Makro ohne Schritte: „Speichern“ ist deaktiviert. „+ Maus“ öffnet ein Menü; Esc schließt nur das Menü, nicht den Editor.
- [ ] Tastenkürzel-Dialog: getrennte Abschnitte „Tastatur“ und „Controller“, Hintergrund weichgezeichnet.

**Einstellungen**
- [ ] Sechs Reiter zeigen Allgemein, Auto-Profile, Notfall, Diagnose, Kalibrierung und Sicherungen. „Immer als Administrator starten …“ im Hinweis öffnet „Allgemein“ und hebt die Option hervor.
- [ ] Darstellung → Design: „Hell“ und „Dunkel“ wirken sofort (auch auf die Bildschirmtastatur), „Wie Windows“ folgt dem System. Nach Neustart bleibt die Wahl erhalten.
- [ ] Zuletzt aktive Programme: eine Zeile pro Programm mit „Regel anlegen“ und „Ignorieren“.

**Bildschirmtastatur**
- [ ] Die Hilfe ist einzeilig (vier Kürzel); „?“ zeigt alle. Die Feststelltaste heißt „⇪ Fest“.

## 20. Tastenkombinationen (Chords)

- [ ] Taste A wählen → „+ Auslöser“ → unter „Kombination: zuerst halten“ „Schulter LB“ wählen: Es erscheint eine Karte „LB + A“. Die Taste A selbst wird in der Liste nicht angeboten.
- [ ] Karte „LB + A“ mit R belegen, A normal mit Leertaste. Mapping an: A allein tippt Leertaste. LB halten, dann A: R statt Leertaste.
- [ ] A halten, dann LB dazu: Es bleibt bei Leertaste (die Reihenfolge zählt).
- [ ] LB + A halten, LB zuerst loslassen: R bleibt gedrückt, bis A losgelassen wird.
- [ ] LB zusätzlich mit „Tippen“ belegt: LB kurz allein löst die Belegung aus; nach LB + A löst das Loslassen von LB nichts aus.
- [ ] LB zusätzlich mit „Drücken“ belegt: In der Karte „LB + A“ steht der Hinweis, dass LB weiterhin die eigene Belegung auslöst.
- [ ] Im Pad zeigt A „Leertaste +1“; unter „So verhält sich die Taste“ steht die Zeile „Mit LB gehalten: …“.
- [ ] Einrasten, Turbo, Maus, Makro und Ebenenwechsel funktionieren in der Kombinationskarte wie sonst.
- [ ] Stick-Richtung (z. B. Linker Stick → Hoch) mit Kombination: Karte heißt „LB + Hoch“.
- [ ] Kopieren/Einfügen überträgt Kombinationen mit; „Leeren“ entfernt sie; „Entfernen“ in der Karte löscht nur diese Kombination.
- [ ] Profil schließen und neu öffnen: Die Kombination ist noch da. In der `.toml`-Datei steht `chord = "button.left_shoulder"`.
- [ ] Auf einer durchlässigen Ebene ohne eigene Belegung für A gilt die Kombination der Basis weiter.

## 21. Spring-Modus der Maus

- [ ] Rechter Stick → Maus → „Spring“: Tempo, Anlauf und Präzisionstaste verschwinden; „Reichweite“ und „Mitte von“ erscheinen. Im Pad steht „Maus (Spring)“.
- [ ] Mapping an, Stick in Ruhe: Der Zeiger bleibt, wo er ist. Stick auslenken: Der Zeiger steht passend zur Stick-Stellung um die Bildschirmmitte.
- [ ] Stick loslassen: Der Zeiger springt in die Mitte zurück.
- [ ] Reichweite 100 %: Voller Ausschlag nach oben/unten erreicht den Bildschirmrand, links/rechts bleibt im selben Abstand (kürzere Seite zählt). Reichweite 25 %: entsprechend kleiner Kreis.
- [ ] „Mitte von: Fenster“ mit einem kleinen Fenster im Vordergrund: Der Zeiger bewegt sich um die Fenstermitte.
- [ ] Zwei Monitore: Die Mitte ist die des Monitors mit dem Vordergrundfenster.
- [ ] Deadzone und Kurve aus „Feinabstimmung“ wirken auch im Spring-Modus.
- [ ] Zurück auf „Bewegen“: Der Stick schiebt den Zeiger wieder wie vorher.
- [ ] Xpadder-Profil mit Mausmodus „Spring“ auf einem Stick importieren: Der Stick steht danach auf „Spring“.
- [ ] Profil neu öffnen: Die Einstellung bleibt; in der `.toml` steht `spring = true`.

## 22. Sprache und Erststart

- [ ] Ohne gespeicherte Sprache startet yPadder auch unter deutschem Windows auf Englisch. Unter **Settings → General → Appearance → Language** bleibt die Wahl von **Deutsch** nach einem Neustart erhalten.
- [ ] „Wie Windows“ folgt nach einem Neustart der Windows-Sprache. Nach einem Update von v2.0.0 diese Option einmal neu auswählen, da ältere Versionen dafür keinen Wert speicherten.
- [ ] Englisch: Startseite, Editor, Pad-Felder, Inspector, Ebenen, Makro-Editor, Einstellungen (alle vier Reiter) und Tastenkürzel-Dialog zeigen keinen deutschen Text. Eigene Namen (Profile, Ebenen, Makros) bleiben unverändert.
- [ ] Englisch: Tastennamen in Belegungen sind englisch (z. B. „Space“, „Left Ctrl“, „Arrow ↑“, „Left mouse button“).
- [ ] Englisch: Das Tray-Menü ist englisch („Open yPadder“, „Mapping on“, „Quit“), ebenso der Tooltip.
- [ ] Englisch: Die Bildschirmtastatur zeigt englische Hilfe; ohne gespeicherte Layoutwahl startet sie mit US QWERTY. Die manuelle Wahl von DE QWERTZ bleibt gespeichert.
- [ ] Englisch: Ein Xpadder-Profil mit Hinweisen importieren – die Hinweise sind englisch.
- [ ] Englisch: Eine Fehlermeldung auslösen (z. B. Profil mit leerem Namen umbenennen) – die Meldung ist englisch.
- [ ] Sprache wechseln und yPadder neu starten: Die Wahl bleibt erhalten.

## 23. Profilwechsel, Notfall und Diagnose

- [ ] Mit leerem Profilordner nur per Controller die erste Karte auswählen, Einstellungen öffnen und zurückkehren. Bei 1240 × 800 und 960 × 620 mit A und Enter dasselbe Pad-Feld auswählen.
- [ ] Ein Profil öffnen und in den Auto-Profilen die Desktop-Vorlage anlegen. Im Editor eine Taste ändern. Nach erneutem Öffnen beider Profile erscheint die Änderung ausschließlich in Desktop.
- [ ] Während einer Bearbeitung das Vordergrundprogramm wechseln. Das neu aktivierte Profil und dessen tatsächliche Ausgaben müssen zusammenpassen. Eine verspätete Änderung darf das neue Profil nicht überschreiben.
- [ ] Ein von einer anderen Anwendung belegtes Notfallkürzel wählen. Nach der Fehlermeldung und nach einem Neustart funktioniert das bisherige Kürzel weiter.
- [ ] Unter Einstellungen → Diagnose alle Tasten, Sticks und Trigger nacheinander betätigen. Eingabebackend, Gerät, Rohwerte, Ebene und die zuletzt ausgelöste Belegung abgleichen. Auch ohne Mapping müssen die Rohwerte sichtbar sein.
- [ ] Bei geöffneter Bildschirmtastatur RT gedrückt halten und über das Tray beenden. Nach dem Beenden darf die linke Maustaste nicht gedrückt bleiben.

## 24. Geräte, Diagnose und Profilsicherungen (v0.3.0)

- [ ] Zwei Controller desselben Typs anschließen. Unter Diagnose → Übersicht jeden einzeln vibrieren lassen, sofern unterstützt. Einen Controller fest auswählen, neu verbinden und die Gerätekennung prüfen. Bei Steckplatzerkennung den Hinweis prüfen.
- [ ] Beim Wechsel zwischen USB und Funk die Anzeige für Verbindung, Akkustand und Ladezustand mit den Treiberdaten vergleichen. Ohne Telemetrie darf kein erfundener Prozentwert erscheinen.
- [ ] Den Hardwaretest mit eingeschaltetem Mapping beginnen. Alle verfügbaren Tasten prüfen und die Ruhemessung durch Bewegung unterbrechen. Erst bei Ruhe darf sie abschließen. Während des Tests dürfen keine Belegungen ausgelöst werden.
- [ ] Beide Sticks am Rand entlang bewegen und beide Trigger durchdrücken. Rohwerte und Korrektur in der Vorschau vergleichen, speichern, Anwendung neu starten, Profil wechseln und Korrektur zurücksetzen.
- [ ] Während einer Messung das Gerät trennen oder die Ansicht verlassen. Bei gedrücktem Trigger wieder verbinden. Erst nach dem Loslassen dürfen neue Belegungen ausgegeben werden.
- [ ] Im Eingabetest ohne Mapping die Vorschau, mit Mapping die Windows-Ausgabe prüfen. Bei einem Ebenenwechsel pausieren, in Einzelschritten zurückgehen und fortsetzen. Nach 30 Sekunden müssen alte Messungen aus der laufenden Ansicht verschwinden.
- [ ] Unter Konflikte doppelte Belegungen, einen weiteren Mapper und unterschiedliche Programmrechte prüfen. Nach Beseitigung und Aktualisierung müssen die entsprechenden Meldungen verschwinden.
- [ ] Im Wechselprotokoll Regelpriorität, Standardprofil, Sperre, ignoriertes Programm und Warten auf Ruhe prüfen. Protokoll leeren und nach einem Neustart kontrollieren, dass keine alten Entscheidungen erscheinen.
- [ ] Ein Testprofil mehr als 30-mal ändern. Den letzten Stand wiederherstellen und die Änderung zurücknehmen. Das Profil löschen, neu starten und eine Sicherung als unabhängige Kopie öffnen.

## 25. Bedienkomfort (v0.4.0)

- [ ] Zwei Profile favorisieren, eines einem Ordner zuweisen und nach dem Ordner suchen. Nach Neustart umbenennen und die gespeicherte Zuordnung prüfen.
- [ ] Belegungen in kompakter und breiter Ansicht verschieben, tauschen und mit Strg kopieren. Überschreiben abbrechen und mit Strg+Z die gesamte Änderung rückgängig machen.
- [ ] Tipp, Doppeltipp, Dreifachtipp, Loslassen und Tastenfolge einschließlich Timeout prüfen. Zeitfenster und Triggerbereiche jeweils unmittelbar vor und auf den Grenzen testen.
- [ ] Verzögerte Wiederholung und zyklische Auswahl über mehrere Aktivierungen prüfen. Mapping während einer Wiederholung ausschalten.
- [ ] Im randlosen Spiel die vier Positionen der Anzeige, Fokus, Mausklicks und Ebenenwechsel prüfen. Vibration testen und das Gerät während eines Impulses trennen.
- [ ] Im Radialmenü ausgewählte Aktion genau einmal auslösen. In Neutralstellung, mit B und bei Gerätewechsel abbrechen. Prüfen, dass weder Maus noch Tasten hängen bleiben.

## 26. Mehrspieler, Dateiaustausch und portabler Modus (v0.5.0)

- [ ] Zwei Controller verschiedenen Profilen zuweisen, dann demselben Profil. Ebenenwechsel, Not-Aus und getrennte Zuordnung nach Neustart prüfen.
- [ ] Mit beiden Spielern dieselbe Tastatur- und Maustaste halten. Ein Gerät trennen. Die jeweilige Ausgabe muss bis zur Freigabe am anderen Gerät aktiv bleiben.
- [ ] Xpadder-Datei mit mehreren Sets importieren, anderes Basis-Set wählen und Bericht mit den tatsächlichen Ebenen vergleichen. Original bytegenau prüfen. Neue Belegung exportieren und erneut importieren.
- [ ] Mit eigenem Bild eine Taste per Maus und Pfeiltasten versetzen. Layout speichern und Gerät wechseln. Controllerdatei exportieren und erneut öffnen.
- [ ] Die ZIP in einen beschreibbaren Ordner mit Leerzeichen entpacken. Einstellungen, Profil, Favorit und Kalibrierung speichern. Nach Verschieben des geschlossenen Programms müssen alle Daten unter Data erhalten bleiben.

## 27. Spiele und Updates (v0.6.0)

- Öffne die Steam-Ansicht und prüfe Hauptbibliothek, weitere Laufwerke, Suche und Spiele ohne lokales Bild. Verknüpfe ein Profil und prüfe den Vorrang einer expliziten Regel im Wechselprotokoll.
- Erstelle aus einer Spielvorlage ein neues Profil. Vergleiche die Belegungen mit der Vorschau und prüfe, ob die übrigen Profile erhalten bleiben.
- Öffne den Couch-Modus und wechsle Bereiche per Schultertasten und Tastatur. Prüfe beim Fokuswechsel, dass gehaltene Tasten keine Ausgabe im Spiel auslösen.
- Prüfe Updates ohne Anmeldung, mit Zugriff und ohne Netzwerk. Brich eine angebotene Installation ab. Prüfe im isolierten portablen Testverzeichnis den Erhalt von Data, die vorherige EXE und die Zurückweisung geänderter Downloads. Verwende für Installertests eine separate Windows-Testumgebung.

## 28. Profilbibliothek und Stabilität (v1.0.0)

- [ ] Öffne die Bibliothek offline, suche nach einem Spiel und kontrolliere beide Sticks und die Tasten in der Vorschau. Speichere eine Kopie. Das aktuelle Profil und der Mapping-Schalter bleiben unverändert.
- [ ] Lade den Katalog einmal mit und einmal ohne Zugriffsrechte. Nach einer fehlgeschlagenen Abfrage muss die lokale Auswahl erhalten bleiben. Prüfe auch das Verhalten bei einer älteren Katalogrevision.
- [ ] Teile ein Testprofil mit Makros und eigenen Namen. Prüfe die neutralen Bezeichnungen und den Warnhinweis vor dem Speichern. Importiere die Datei als neue Kopie und vergleiche die Makroschritte mit der Vorschau.
- [ ] Brich Import und Export ab. Prüfe, dass keine Kopie entstanden ist. Dateien mit unzulässigen Belegungen oder mehr als 1 MiB müssen abgewiesen werden.
- [ ] Prüfe mit zwei zugewiesenen Controllern im Texteditor, dass gemeinsam gehaltene Tasten erst beim letzten Loslassen freigegeben werden. Prüfe nach dem Standby das Ausbleiben wiederholter Ausgaben bis zur Neutralstellung.
- [ ] Prüfe, ob die portable ZIP beide Handbücher enthält und sich nach vollständigem Entpacken starten lässt. Vergleiche die Prüfsummen aller drei Pakete mit dem Manifest.

## Abnahme 1.0.1

- [ ] Zwei Controller, einer ohne Spielerprofil. Fixiertes Profil und deaktivierte Ausgabe einzeln prüfen.
- [ ] Überschriebene Basisbelegung und abgewiesene Ausgabe unterscheiden. Doppelbelegung mit und ohne Steam prüfen.
- [ ] JSON-Vorschau mit gespeicherter Datei vergleichen. Namen, Gerätekennungen und persönliche Inhalte dürfen nicht enthalten sein.

## Abnahme 1.1.0

- [ ] Zwei gleichartige Pads in umgekehrter Reihenfolge verbinden. Bei nicht eindeutiger Identität bleibt die Ausgabe bis zur Zuordnung aus.
- [ ] Achse, Hat und separat gemeldete Rücktaste lernen, speichern, erneut laden und zurücksetzen. Eine gespiegelte Taste erfordert eine Konfliktentscheidung.
- [ ] Bestehende Profile aus dem Ordner crates/yp-formats/tests/v1 laden und alle Zuordnungen vergleichen.

## Abnahme 1.2.0

- [ ] Zwei Fenster mit derselben EXE unterscheiden und verdeckte Regeln in der Vorschau prüfen.
- [ ] Zwei Änderungen gemeinsam übernehmen und zurücknehmen. Eine veraltete Vorschau und ein Schreibfehler dürfen das aktive Profil nicht ändern.
- [ ] Nach Notizen suchen, dann den Export auch mit eigenen Beschriftungen auf private Notizen prüfen.

## Abnahme 1.3.0

- Automatisiert mit simuliertem Eingang Drehung um 90° und 180°, Drift, Menütaste, Geräte ohne Sensor und Gesten prüfen.
- Offen bleiben Messungen in Portal 2 und Half-Life 2 mit fester Empfindlichkeit ohne Beschleunigung (±5 % bei 90° und 180°), echter Gyro, Touchpad, Standby und Profilwechsel am Gerät.

## Abnahme 1.4.0

- Automatisiert Fahrzeug einrasten, Karte halten, loslassen und Fahrzeug prüfen. Vorgemerkte Tasten und Modifikatoren mit Not-Aus lösen.
- Deutsche und US-Tastatur mit Z/Y und Sonderzeichen, Umlaute in DE sowie Textausgabe bei neuem Druck und Standardexport ohne Bausteine prüfen.
- Reale Eingabe mit unterschiedlichen Windows-Zielfenstern und einhändiges Spielen bleiben manuell zu prüfen.

## Abnahme 1.5.0

- Katalog offline, Suche nach App-ID und Programmdatei, neue Revision, beschädigte und alte Versionen, unabhängige Kopie, Vergleich und lokale Vorschau testen.
- 20 von 20 Profilen technisch validieren. Spielprüfung für 0 von 20 dokumentiert. Pro Spiel Version, Gerät, Tastaturlayout, Einstellungen und getestete Aktionen vor Freigabe als im Spiel geprüft festhalten.

## Abnahme 1.6.0

- Automatisiert unterstützte Gerätekennung, Transport, Triggerberichte, Freigabe, Profilwechsel, Trennung, Wiederholung nach Fehler und Rücknahme prüfen.
- Offene Hardwaretests für beide Verbindungen stehen in [Compatibility.md](docs/Compatibility.de.md). Eine erfolgreiche SDL-Rückgabe ist kein physischer Nachweis.

## Abnahme 2.0.0

- Automatisiert zwei Plätze, gemeinsame Steuerung, analoge Grenzen, Tastenänderung, Wechselsperre, Not-Aus am zweiten Gerät, Wiederanlauf in Ruhe und abgelaufene Vibrationswerte prüfen.
- Lokaler Windows-Versuch mit vorhandenem signiertem ViGEmBus 1.21.442.0 und zwei bereits erkannten Xbox-Geräten. Zwei virtuelle Ziele erscheinen auf XInput-Platz 3 und 4. SDL3 ordnet beide dem virtuellen Bus zu. Die horizontalen Werte 1010 und 1515 erscheinen in XInput und SDL3 getrennt. Rückmeldungen der virtuellen Motoren und Rückkehr zur vorherigen Gerätezahl wurden geprüft.
- Offen bleiben Fahrspiel mit analoger Lenkung und Gas, lokales Zweispielerspiel, physisches Abziehen und Wiederanschließen, genau eine Aktion je Tastendruck im Spiel, spürbare Vibration und das Zusammenspiel mit HidHide. Keine Aussage über die Unterstützung eines bestimmten Spiels.
- Rückwechsel nur mit gesicherter Datenkopie testen. Bei portablen Updates den Ordner Data erhalten.
