# Windows-Pakete später signieren

[English](Signing.md)

Die regulären Releases bis einschließlich v2.1.0 werden ohne Signatur gebaut. Die Datei `SHA256SUMS.txt` dient zum Abgleich mit den veröffentlichten Dateien. Sie weist keine Herausgeberidentität nach.

## Voraussetzungen

- Windows x64, PowerShell 7, Rust, Node.js, die Windows-Buildwerkzeuge und das Windows SDK mit SignTool. Installiere die Frontend-Abhängigkeiten mit `npm ci --prefix app`.
- Ein öffentlich vertrauenswürdiges Codesignaturzertifikat eines Anbieters. Windows muss es unter `Cert:\CurrentUser\My` als Codesignaturzertifikat mit Zugriff auf den privaten Schlüssel erkennen. Ein Hardwaretoken muss über den Treiber des Anbieters verfügbar sein.
- Den SHA-1-Fingerabdruck zur Zertifikatauswahl und die vom Anbieter vorgegebene RFC-3161-Zeitstempel-URL. Die Dateisignatur verwendet SHA-256. Hinterlege keine Schlüssel, PINs oder Zertifikatdateien im Repository.

Vergewissere dich beim Anbieter, dass die Kette auf eine öffentliche Vertrauensstelle zurückgeht. Die lokale Windows-Kettenprüfung allein kann auch interne Vertrauensstellen akzeptieren. Selbstsignierte Zertifikate lehnt das Skript ab.

## Lokalen Build prüfen

Führe in der Projektwurzel die folgenden Befehle aus. Der erste Skriptaufruf prüft Zertifikat und Parameter. Der zweite baut die Pakete. Eine PIN gibst du ausschließlich über den Dialog des Zertifikatanbieters ein.

```powershell
$thumbprint = Read-Host 'Fingerabdruck'
$timestampUrl = Read-Host 'RFC-3161-URL'
./tools/build-signed.ps1 -Thumbprint $thumbprint -TimestampUrl $timestampUrl -ValidateOnly
./tools/build-signed.ps1 -Thumbprint $thumbprint -TimestampUrl $timestampUrl
```

Die [Windows-Signaturoptionen von Tauri](https://v2.tauri.app/distribute/sign/windows/) werden über eine temporäre Konfiguration gesetzt. Das Skript kontrolliert Authenticode-Status, Fingerabdruck und Zeitstempel von `target/release/yp-app.exe`, NSIS-Setup und MSI. Jeder Fehler bricht den Vorgang ab.

## Freigabe

Der Tag-Workflow verwendet weiterhin den unsignierten Build. Für die spätere Umstellung muss der signierte Build auf einem Windows-Rechner mit Zertifikatzugriff den bisherigen Build-Schritt ersetzen. Erzeuge erst danach die portable ZIP aus der geprüften EXE und berechne zum Schluss alle SHA-256-Prüfsummen neu. Vermische keine unsignierten und signierten Artefakte. Prüfe vor dem Veröffentlichen zusätzlich auf einer frischen Windows-Installation den Herausgeber und den Zeitstempel. Ein Dienst ohne Unterstützung für den Windows-Zertifikatsspeicher benötigt eine eigene Anbindung des Anbieters.

Für v1.0.0 sind Parameterprüfung und Abbruch bei fehlendem Zertifikat getestet. Eine erfolgreiche Signatur kann erst mit einem geeigneten Zertifikat geprüft werden.
