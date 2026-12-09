# Anwendung und Nebenläufigkeit

## Entscheidung

- **Technik:** Rust 2024, egui/eframe 0.33 (native OpenGL-Laufzeit, Mindest-Rust 1.88),
  rusqlite mit gebündeltem SQLite. `Cargo.lock` ist versioniert. Kein HTTP-Backend, keine
  Cloud, keine GPU-Inferenz.
- **Schichten:** Domainlogik in `src/core`, Oberfläche und UI-Zustand in `src/ui`,
  zentrale Grenzwerte in `src/config.rs`. Die Oberfläche enthält keine SQL- und keine
  Kopierlogik.
- **Worker:** Jede langsame Arbeit (Datenbank, Dateien, Bilddekodierung, Inferenz, Netz,
  Ordnerdialoge) läuft auf Workern. Nur der UI-Thread besitzt Texturen und UI-Zustand.
  Ergebnisse tragen eine Revision; veraltete Antworten werden verworfen.
- **Vorrang:** Interaktive Arbeit geht vor. Kopier- und DNG-Aufträge warten je Bahn in
  Eingabereihenfolge; Hintergrundarbeit prüft an Haltepunkten (`Control::checkpoint`) auf
  Abbruch und gibt nach. Nutzerschreibaufträge (Benennen, Rücknahme, Einzeländerung)
  warten nicht auf Lesevorgänge und stoppen die Hintergrundwartung vor ihrem Start.
- **Metadaten im Hintergrund:** Sind Dateien noch nie gelesen (`meta_state` pending/stale)
  und schreibt nichts anderes, startet die App Aufträge der Art `metadata-bg` („Metadaten im
  Hintergrund lesen“): Portionen zu 512 Dateien in Blöcken zu 32, damit der Haltepunkt
  binnen etwa einer Sekunde greift. Sie haben wie `maintenance` niedrige Priorität
  (zählen nicht als belegt, jeder Nutzerschreibauftrag stoppt sie, danach setzen sie fort)
  und sind pausierbar. Ebenso `index-new`, die Aufnahme importierter Dateien
  (siehe [Import](import.md)); solange sie aussteht, starten `metadata-bg` und `maintenance`
  nicht. Höchstens ein Hintergrundschreiber je Sammlung. Dateien mit Fehler
  werden nicht wiederholt. Einzelne Dateien halten einen Block nie auf: fehlende werden als
  fehlend markiert (siehe [Sammlung und Daten](sammlung-daten.md)), und scheitert ExifTool an
  einem Block, wird er halbiert, bis die schuldige Datei allein steht und `meta_state='error'`
  erhält (WARN im Diagnose-Log). Nur wenn ExifTool fehlt oder nicht startet (oder die Sammlung
  nicht erreichbar ist), endet der Lauf für die Sitzung mit einem Hinweis. Der ausdrückliche Lauf „Metadaten lesen“ nutzt weiter Blöcke zu 128.
- **Ein Schreiber je Sammlung:** Schreibaufträge der App werden je Sammlung nacheinander
  abgearbeitet; Leser nutzen eigene Verbindungen und stehen nicht in dieser Schlange.
- **Fortschritt:** Jeder lange Auftrag meldet benannte Phasen und `progress(done, total)`.
  `total = 0` bedeutet „Gesamtzahl unbekannt“, dann erscheint kein Prozentwert. Restzeit erst
  nach vier Messpunkten; 100 % erst bei vollständiger Arbeit.
- **Portionen:** Analyse und Metadatenlauf arbeiten neueste Fotos zuerst und in wählbaren
  Portionen (100, 500, 2000, 10000, alle; Standard 500), optional auf einen Ordner begrenzt
  (`core::scope`). Bereits fertige Fotos zählen nicht zur Portion.
- **Einstellungen in drei Bereichen:** Arbeitsplatz in `%APPDATA%\FotoImporter\settings.json`
  (atomar geschrieben, `FOTO_IMPORTER_SETTINGS` überschreibt den Pfad; auch „Sicherungen
  behalten“ der Datensicherung, siehe [Sammlung und Daten](sammlung-daten.md)), Sammlungsoptionen in
  der Sammlungsdatenbank (`settings`, `face_settings`), Modellbeschreibungen als Manifeste
  unter `models/`. Dazu ein reiner Beschleunigungs-Cache in
  `%LOCALAPPDATA%\FotoImporter\cache` (`Settings::cache_dir`; neben einer eigenen
  Einstellungsdatei, wenn `FOTO_IMPORTER_SETTINGS` gesetzt ist; `FOTO_IMPORTER_CACHE`
  überschreibt): Startansicht und Vorschauen der Sammlung, Personenliste der Zeitreise und
  Personengraph (`core::local_cache`, siehe [Zeitreise](zeitreise.md) und
  [Personen](personen.md); siehe
  [Sammlungsansicht](sammlungsansicht.md)). Er darf jederzeit fehlen oder gelöscht werden.
- **Einstellungen wirken sofort, ohne Speichern-Knopf:** Schalter und Auswahllisten
  speichern beim Ändern; Pfadfelder beim Fokusverlust, mit Enter, beim Verlassen der
  Ansicht und sofort nach „Auswählen …“, nicht bei jedem Tastendruck. Ein Pfad wird vorher
  geprüft (Datei bzw. Ordner mit Modellbeschreibungen vorhanden); ein ungültiger bleibt im
  Feld stehen, erscheint als Fehlerhinweis der Einstellungen und wird nicht gespeichert.
  Folgen nur bei echter Änderung: ein neuer ExifTool-Pfad gibt dem gestoppten
  Hintergrundlauf eine neue Chance, ein neuer Converter liest dessen Version neu, nur eine
  geänderte Modellauswahl schreibt in die Sammlung. Die Arbeitsplatzdatei wird bewusst auf
  dem UI-Thread geschrieben (atomar mit `sync_all`, nur bei solchen Einzelereignissen, nie je
  Frame): gemessen 2026-11-21 mit `examples/settings_save_bench.rs` (Debug-Build, lokale SSD,
  200 Läufe) Median 2 ms, Maximum 7 ms. Liegt `%APPDATA%` auf einem langsamen oder
  Netzlaufwerk, gehört das Speichern auf einen Worker.
- **Gesichtserkennung einrichten:** Ein Knopf startet nacheinander die vorhandenen
  Aufträge „Laufzeit herunterladen“ (falls die Laufzeit fehlt) und „Modellgewichte
  installieren“ (falls die Standardgewichte fehlen). Der zweite Schritt beginnt nur nach
  erfolgreichem ersten; Fehler oder „Abbrechen“ beenden die Kette. Ist beides vorhanden,
  steht dort „eingerichtet“. Ob Laufzeit und Gewichte da sind, fragt die Ansicht „Gesichter“
  nicht in jedem Frame ab: Das Ergebnis gilt bis zu `SETUP_CHECK_INTERVAL` (5 s) und wird
  sofort neu geprüft, wenn sich Pfade oder Modellwahl ändern oder eine Installation bzw. ein
  Download endet.
- **Navigation:** Die Seitenleiste bietet Importieren, Fotos, Gesichter und Personen.
  Aufgaben und Einstellungen stehen unten (`NAV_MAIN`, `NAV_BOTTOM`). Die Zeitreise ist kein
  Hauptpunkt, sondern eine Ansicht der gewählten Person (siehe [Personen](personen.md)).
  Der normale Start öffnet die zuletzt besuchte Hauptansicht (`last_main_view` in den
  Arbeitsplatzeinstellungen). Ohne Eintrag öffnet sich Importieren. Aufgaben und
  Einstellungen ändern diese Startansicht nicht. Gesichter und Personen laden beim Start
  direkt, wenn ihre Hauptansicht wieder geöffnet wird. Der Hinweis des Quellscans beim
  Start gehört zu Importieren.
- **Sammlung einmal wählen:** Unter „Aktive Sammlung“ steht in der Seitenleiste der Ordnername
  (voller Pfad im Hinweistext) mit dem einzigen Knopf zum Wechseln („Sammlung wechseln …“,
  ohne Sammlung „Sammlung wählen …“). Die Ordnerwahl prüft vor jedem Wechsel
  (`PhotoApp::choose_collection`): Importquelle, Ordner in ihr und Ordner auf einer
  Speicherkarte (ein Pfadteil `DCIM`) werden mit Fehlerhinweis abgelehnt
  (`core::collection::collection_folder_problem`). Ein Ordner, der die Quelle enthält, ist
  erlaubt, denn die Sammlung darf einen Zwischenordner wie `__einzuordnen` als Quelle haben. Eine vorhandene Sammlung öffnet sofort;
  ein Ordner ohne `.myfotomanager` wird erst nach der Rückfrage „Hier eine neue Sammlung
  anlegen?“ zur Sammlung, vorher wird nichts geschrieben. Ansichten ohne Sammlung
  zeigen einen Leerzustand, der dorthin weist. Alles, was beim Wechsel endet oder neu
  gelesen wird (Entwürfe, Filter, Seiten, Auswahl, Rücknahmen, Revisionen), steht in
  `PhotoApp::set_collection`.
- **Gebauter Stand sichtbar:** Unten links steht Git-Branch und Commit des Builds („main ·
  1af9a4e“, „+“ bei ungesicherten Änderungen), damit sich bei Fehlern ein Versionsproblem
  ausschließen lässt. `build.rs` liest beides beim Bauen; ohne Git steht dort „unbekannt“.
- **Diagnose-Log:** Schalter „Diagnose-Log schreiben“ unter Einstellungen (Arbeitsplatz,
  `diagnostic_log`, Standard an, wirkt sofort); Ordner `%APPDATA%\FotoImporter\logs` neben
  der Einstellungsdatei, nie in einer Sammlung. Aufrufer nutzen die `log`-Makros mit
  ausdrücklichem Bereich (`target: "job"`) oder `core::diag::span` für Zeiten. `log` ist
  schon über eframe im Baum; Schreiber und Rotation sind eigener, kleiner Code (`core::diag`),
  weil `tracing`/`tracing-appender` keine größenbasierte Rotation mit
  Gesamtgrenze bieten und `file-rotate` mehr Abhängigkeiten bringt als es spart.
  Formatiert wird auf dem aufrufenden Thread, geschrieben auf einem eigenen Thread über eine
  begrenzte Warteschlange (`DIAG_QUEUE`); ist sie voll, gehen Zeilen verloren und werden
  gezählt, die Oberfläche wartet nie. Durchgehend geschrieben: Nach jedem Leeren der
  Warteschlange (also Millisekunden nach dem Einreihen) geht alles ans Betriebssystem und
  übersteht damit Absturz, Hängen und Abschießen; Warnungen sofort, Fehler und Paniken sofort
  mit `sync_data` bis auf die Platte, alles andere spätestens nach `DIAG_SYNC_INTERVAL` (5 s,
  Stromausfall). Der Panik-Haken wartet bei voller Warteschlange auf Platz und höchstens
  `DIAG_PANIC_FLUSH` (2 s), bis die Zeile auf der Platte steht, erst dann läuft der
  bisherige Haken (Release ohne `panic = "abort"`). Der Explorer zeigt die Größe einer offenen
  Logdatei unter NTFS verzögert (oft 0 Bytes), weil der Verzeichniseintrag erst beim
  Schließen nachgeführt wird; der Inhalt ist trotzdem lesbar. Dateien
  `foto-importer-<Zeitstempel>.log` zu höchstens
  `DIAG_FILE_BYTES` (30 MB), alle zusammen höchstens `DIAG_TOTAL_BYTES` (300 MB); beim
  Beginn einer neuen Datei werden die ältesten gelöscht, andere Dateien im Ordner nie.
  Format je Zeile: `2026-11-19 18:25:03.123 INFO  job ende art=faces dauer_ms=73.4 …`
  (Ortszeit, Stufe, Bereich, Schlüssel=Wert, Texte in Anführungszeichen, Zeilenumbrüche als
  „ | “). Fremde Crates nur ab Warnung. Inhalt: Sitzungsbeginn mit Version, Build und
  Einstellungen; Startphasen (Einstellungen, App-Aufbau, erster Frame); im Bereich `frame`
  jeder Frame ab `DIAG_SLOW_FRAME_MS` (50 ms, gemessen von eframe: Aufbau, Tessellierung,
  Zeichnen) mit Ansicht, hochgeladenen Texturen und übernommenen Aufträgen; alle
  `DIAG_FRAME_SUMMARY` (10 s) eine Zusammenfassung (Frames, Mittel, p95, Maximum, langsame),
  nur solange gezeichnet wird; im Bereich `job` Start und Ende jedes Auftrags aus `launch`
  mit Art (`JobKind`, Namen wie `mutation`, `faces`, `metadata-bg`), Dauer, Ergebnis (ok, verworfen
  wegen Revision, abgebrochen, Fehler mit Text), Fortschritt, Phasenzeiten und Anzahlen;
  Abgleich (MatchCache bereit/vollständig), langsame oder fehlerhafte Vorschauen,
  Datenbank-Öffnen ab `DIAG_SLOW_DB_OPEN_MS` oder mit Fehler, Migrationen; jeder Hinweis
  der Oberfläche (Fehler als Warnung), fehlgeschlagenes Speichern der Einstellungen; Panik
  auf jedem Thread mit Ort und Backtrace (sofort auf der Platte). Kosten (2026-11-19,
  `examples/diag_bench.rs`, Debug-Build): ausgeschaltet 15 ns je Zeile, eingeschaltet 8 µs
  (Formatieren und Einreihen); im Normalbetrieb wenige Zeilen je Sekunde.
- **Oberfläche:** Ein Arbeitsbereich, Kontext rechts, sichtbare
  Aufgaben. Eine Hauptaktion je Kontext, Leerzustände mit Einstieg, konkrete Fehlermeldungen:
  Bekannte Fehler erscheinen als verständlicher Satz, der Originaltext steht im Verlauf.
  Hinweise gehören zur Ansicht, in der die Aktion (bei Aufträgen: der Start) stattfand, und
  erscheinen nur dort. Normale Hinweise verschwinden nach `NOTICE_SECONDS` (15 s), Fehler
  bleiben bis zum Schließen. Ein laufender Auftrag erscheint je Ansicht nur einmal (in der
  Aufgabenansicht als Karte, sonst in der Fußleiste).
  Ergebnisse gelten erst nach erfolgreichem Speichern als gespeichert.

## Grenzen

Ein laufender einzelner Inferenz- oder Betriebssystemaufruf und eine gestartete
Adobe-Konvertierung lassen sich nicht sofort unterbrechen. Automatik (nach Import, 03:00 Uhr)
läuft nur bei geöffneter App.

## Beim Ändern beachten

Neue teure Arbeit an Worker, Abbruch und Fortschritt anbinden; Aufträge über `launch`
erscheinen damit auch im Diagnose-Log. Eigene Logzeilen immer mit Bereich ohne `::`
(`target: "…"`), sonst gelten sie als fremd und erscheinen erst ab Warnung. Fehler, die
nicht als Hinweis erscheinen (Hintergrund, Zusatzangaben, Beenden), mindestens als Warnung
loggen; nichts wird still verworfen. Abbrüche und von Revisionen abgelöste Antworten sind
keine Fehler. Einstellungen werden über `PhotoApp::save` gespeichert (Hinweis bei Fehler,
danach `configure_backup`), direkt über `Settings::save` nur beim Beenden (dann Warnung). Neuer Zustand, der nur für
eine Sammlung gilt, wird in `set_collection` zurückgesetzt. Ansichten wechseln über
`open_view`, `set_face_mode` und `set_person_mode`, damit die passende Seite gelesen wird
(`page_mode`). Neue Grenzwerte gehören in
`config.rs`, nicht in Widgets. Für jede neue Einstellung den Geltungsbereich festlegen.
Fortschrittsereignisse dürfen Eingabefelder und Namensentwürfe nicht neu aufbauen.
