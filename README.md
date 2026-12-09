# Foto-Importer · Rust

Native lokale Fotoverwaltung in `C:\ttt\foto-importer-rust`, portiert aus
der Python-Referenz (Stand 32fbe476, nur noch lokal in `C:\ttt\foto-importer`).
Die zentralen Abläufe sind nativ implementiert und mit Regressionen abgesichert.
Vollständige Gleichwertigkeit für jede reale Kamera-/Modellkonstellation ist damit
noch nicht nachgewiesen. Der genaue Stand steht in der [Funktionsmatrix](docs/paritaet.md).

## Starten

Rust-Toolchain für Windows mit MSVC Build Tools installieren, dann im Projekt:

```powershell
cargo run --locked
```

Release bauen: `cargo build --release --locked`. Die Anwendung benötigt für
Import und Standardbildvorschau keine Python-Installation.
Direktstart: `target\release\foto-importer.exe`. Ein portables ZIP entsteht mit
`powershell -File scripts\build-release.ps1`; alte Pakete bleiben erhalten.

* **Importieren:** Quelle wählen, Tage per Datum ansehen und per Kontrollkästchen zum
  Import auswählen, Ziel und Unterordner angeben, vollständigen Zielpfad prüfen.
* **Aktive Sammlung:** links den Ordner mit deinen Fotos wählen. **Sammlung wechseln …**
  öffnet einen anderen Ordner. Beim Start öffnet die App die letzte Hauptansicht.
* **Fotos:** im Raster suchen und rechts Foto samt Metadaten prüfen.
  Unter **Fotos einlesen und prüfen** lassen sich vorhandene Fotos aufnehmen,
  Metadaten lesen und Dateien auf Fehler prüfen. **Filter** öffnet die Suchkriterien.
  Die Suchzeile findet auch bestätigte Personennamen. **Gesichter** und
  **Personen** in den Bildmetadaten lassen sich als Suchkriterien übernehmen.
  Unter **Filter** kann man die Anzahl erkannter Gesichter mit Datum,
  Kamera oder weiteren Kriterien kombinieren.
  Für **Nur diese Personen · kein weiteres erkanntes Gesicht** wähle
  die gewünschte Person unter **Alle diese Personen**. Nach einem Wechsel
  der Erkennungsregel lässt sich die Neuanalyse unter **Gesichter** starten.
  Auch schwache, unbenannte Treffer zählen bei der Suche.
* **Gesichter:** Fotos analysieren, Gruppen benennen oder ignorieren und Vorschläge
  prüfen. **Bestätigt & ignoriert** zeigt bearbeitete Gesichter. Unter **Manuell
  benennen** stehen ungruppierte Gesichter ohne Namensvorschläge. Abgewählte
  Gruppenmitglieder werden beim Bestätigen für den Namen abgelehnt. Rücknahme schützt spätere
  Nutzerentscheidungen. Die Statuszeile nennt den Stand und den nächsten Schritt.
  **Automatik & Werkzeuge** zeigt Fotoanalyse, Referenzauswahl nach Bestätigungen
  und Abgleich für Namensvorschläge sowie den Zeitplan und enthält Einrichtung,
  Export, Validierung und die ausdrücklich bestätigte Biometrie-Bereinigung.
  Nach dem Speichern rückt die nächste offene Gruppe an die bisherige
  Bildschirmposition, soweit die Liste genug Platz zum Scrollen bietet.
  Namen am Bild lassen sich anklicken; Details bieten Löschen und Referenzaktionen.
* **Personen:** Die Übersicht bietet Bearbeitung, Fotosuche, Zusammenführung
  und Familienbeziehungen. **Stammbaum**, **Gemeinsame Fotos** und **Zeitreise** zeigen die
  in der Tabelle gewählte Person. Unter **Gemeinsame Fotos** stehen dickere Linien
  für mehr gemeinsame Aufnahmen und gestrichelte Linien für eingetragene Beziehungen
  ohne gemeinsames Foto.
* **Aufgaben:** Fortschritt, Abbruch und sitzungsbezogener Verlauf.

ExifTool für Sammlungsexif und RAW-Vorschauen, Adobe DNG Converter für optionale
NEF-Konvertierung separat installieren. Werkzeugpfade in Einstellungen wählen.
Wähle unter **Gesichter** oder **Einstellungen** die Aktion **Gesichtserkennung
einrichten**. Die App lädt bei Bedarf die Windows-Laufzeit von Microsoft und die
Standardmodelle von OpenCV Zoo. Falls zuvor eine andere Laufzeit geladen war,
ist ein Neustart nötig. [Modellanleitung](models/README.md)

Originale werden ausschließlich gelesen. Vollständige Kopien werden unter freien
Zielnamen veröffentlicht. Vorhandene Zieldateien bleiben erhalten.
Bekannte Schema-Stände 1–6 werden beim ersten Schreibzugriff nach einer vorherigen
Datensicherung auf Schema 7 aktualisiert. IDs und Nutzerentscheidungen bleiben
erhalten. Unvollständige Pflicht-Quelltabellen und unbekannte Versionen werden
abgewiesen. Schema 4 bis 6 kann zunächst lesend geöffnet werden.

Arbeitsplatzeinstellungen: `%APPDATA%\FotoImporter\settings.json`, atomar
geschrieben. Für isolierte Tests überschreibt `FOTO_IMPORTER_SETTINGS` den Pfad.
Sammlung: `.myfotomanager`, Anwendungssperre `.myfotomanager.lock`. Fremde Sperren
werden nicht entfernt. Einziger Sicherungsweg ist die Datensicherung
`.myimporter.backup.NNN` (ZIP im Sammlungsordner): von Hand, täglich beim ersten Öffnen
(abschaltbar) und automatisch vor Upgrade, Detektorwechsel, „Neu verknüpfen“ und
„Einträge entfernen“. Ältere Kopien `.myfotomanager.backup` und `.myfotomanager.before-*.bak`
früherer Versionen entstehen nicht mehr und können von Hand gelöscht werden; die
Biometrie-Bereinigung entfernt Gesichtsdaten auch aus ihnen und löscht die
Datensicherungen. Fremde Sicherungskopien außerhalb der Sammlung werden nicht gesucht
oder verändert.

Rust-Adapter tragen eigene Modellschlüssel. Bestehende Python-Vektoren bleiben
erhalten; für neue Rust-Vorschläge ist eine lokale Analyse erforderlich. Fotos und
Vektoren werden nicht hochgeladen. Die automatische Netzwerkanfrage prüft
täglich den Adobe-DNG-Downloadlink per HEAD und speichert auch Fehler zwischen.
Runtime- und Modellinstallation verbinden sich erst nach Klick mit GitHub.

## Entwicklung und Dokumentation

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

[Architektur mit Diagrammen](docs/architektur.md) ·
[ADRs](ADR/README.md) · [Validierung](docs/validierung.md)

Dieses Repository enthält ausschließlich die Rust-Anwendung; der Branch `main` ist der
stabile Stand. Die frühere Python-Version liegt nur noch lokal in
`C:\ttt\foto-importer` (der Branch `python-legacy` wurde gelöscht); sie ist nur
Verhaltensreferenz.
