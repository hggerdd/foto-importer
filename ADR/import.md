# Import

## Entscheidung

- **Originale werden nur gelesen.** Der Import kopiert nach
  `<Ziel>/<Ordnername>/<Endung>/`; nichts wird verschoben oder gelöscht.
- **Vollständige Kopien ohne Ersetzen:** Je Datei entsteht eine temporäre Datei im
  Ziel-Dateisystem (blockweise Kopie mit Abbruch, Übernahme der Änderungszeit, `sync_all`),
  danach wird sie exklusiv unter dem Originalnamen oder einem freien Nummernsuffix
  veröffentlicht (`persist_noclobber`). Vorhandene Zieldateien werden nie ersetzt.
- **Teilfehler:** Fertige Kopien bleiben; ein Auftrag entfernt bei Fehler oder Abbruch nur
  seine eigene temporäre Datei.
- **Quelle beim Start:** Die App liest die gespeicherte Quelle beim Start ein. Ist sie nicht
  erreichbar (Karte oder Laufwerk nicht verbunden), ist das kein Fehler: die Importansicht
  zeigt ruhig „Quelle nicht verbunden: …“, das Diagnose-Log eine INFO-Zeile. Liest der Nutzer
  die Quelle ausdrücklich ein („Neu einlesen“, Ordnerwahl) oder importiert er, bleiben Fehler
  Fehler.
- **Ordnername** wird vor dem Start geprüft. Direkt an der Importaktion stehen die
  ausgewählte Dateizahl, der vollständige Pfad des geplanten Unterordners (sobald gültig)
  und bei gesperrter Aktion der nächste fehlende Schritt.
  Neben der Zielordnerwahl steht, ob der Zielpfad in der aktiven Sammlung liegt. Für die
  Anzeige werden Pfadteile verglichen, ohne den Ordner auf der Platte aufzulösen.
- **Warteschlange:** „Sicher importieren“ legt die gewählten Tage als Import fest und ist
  immer möglich, auch während ein anderer läuft. Ziel, Ordnername, DNG, Überspringen und
  Dateiliste gelten ab der Festlegung. Die UI hält die Imports in Reihenfolge und startet
  den nächsten erst, wenn der vorige fertig ist (nie zwei gleichzeitig, keiner fällt weg);
  ein Fehler oder Abbruch beendet nur den eigenen Import. Wartende lassen sich unter
  „Aufgaben“ zurücknehmen; dort und im Verlauf stehen je Import Ordnername, voller
  Zielordner, Tage und Ergebnis. Die Warteschlange lebt nur in der Sitzung.
- **Fortschritt in Phasen:** Der Auftragstitel nennt Ordnername und „mit DNG“; der Zähler
  gehört zur laufenden Phase: „Bereits Importiertes prüfen“, „Kopieren“ (alle Dateien),
  „DNG erstellen“ (nur NEF). Ein Import kopiert nur; er liest weder den Index neu noch die
  Sammlungsansicht.
- **Aufnahme in die Sammlung erst nach den Imports:** Hat ein Import (auch abgebrochen oder
  teilweise fehlgeschlagen) Dateien in einen Ordner mit `.myfotomanager` kopiert, merkt die
  App den Ordner sofort dauerhaft in den Einstellungen (`index_pending`). Erst wenn kein
  Import mehr wartet oder läuft und kein Nutzerauftrag schreibt, startet je Ordner der
  Auftrag „Neue Dateien in die Sammlung aufnehmen“ (`import_service::index_new_files`:
  Schreiberspur des Ordners, dann der unveränderte Schnellindex `quick_scan`). Er hat
  niedrige Priorität wie die Hintergrundschreiber, ist pausierbar, und jeder neue Import oder
  Nutzerschreibauftrag stoppt ihn; danach setzt er neu an. Erfolg nimmt den Ordner aus der
  Liste; ist es die offene Sammlung, folgen Neulesen von Ansicht und Gesichtern, die
  automatische Analyse und die Hintergrundläufe. Ein Fehler bleibt in der Liste, wird einmal
  gemeldet und erst nach dem nächsten Import dorthin oder beim nächsten Start erneut
  versucht. Beim Start werden gemerkte Ordner nach derselben Regel abgearbeitet, auch wenn
  sie nicht die offene Sammlung sind. Eine Sammlung entsteht dabei nie: fehlt
  `.myfotomanager`, fällt der Eintrag weg.
- **Tagesstreifen nach dem Festlegen:** Auswahl, angezeigter Tag und Ordnername werden
  sofort geleert. Tage zeigen den Stand ihres letzten Imports derselben Quelle: eingeplant
  und laufend ausgegraut und gesperrt, importiert mit „Erneut importieren“ ausdrücklich
  wählbar, Fehler hervorgehoben und wieder wählbar. Ein Klick auf das Datum zeigt die
  Vorschau. Ein eigenes Kontrollkästchen bestimmt die Importauswahl. „Alle auswählen“
  überspringt eingeplante, laufende und bereits importierte Tage.
- **Vorrang:** Imports haben höchste Priorität. Während Imports warten oder laufen, starten
  weder die Aufnahme in die Sammlung noch Hintergrundschreiber oder die automatische
  Analyse; ein neuer Import stoppt sie sofort.
- **Datumsquelle wählbar:** Dateisystemdatum oder Aufnahmedatum aus EXIF/IPTC mit Rückfall
  auf das Dateisystem. Zeitstempel werden nicht umgedeutet.
- **Duplikate überspringen (wählbar):** bevorzugt über die Kameraidentität; schwache Treffer
  über Name und Größe werden zusätzlich per schnellem Inhaltshash geprüft. Weil der Index
  Kopien erst nach der Aufnahme kennt, gelten zusätzlich die Quelldateien als importiert,
  die frühere Imports dieser Sitzung ins selbe Ziel kopiert haben.
- **ExifTool** liefert Sammlungsmetadaten und eingebettete RAW-Vorschauen, ausschließlich
  lesend. Der Quellscan funktioniert auch ohne ExifTool.
- **DNG (optional):** Der separat installierte Adobe DNG Converter läuft als eigener Prozess
  je Datei, ohne Shell und ohne Konsolenfenster, in einer eigenen Warteschlange. Je Import
  laufen bis zu `DNG_PARALLEL` (3) Umwandlungen gleichzeitig, weil der Converter je Datei
  kaum mehr als einen Kern nutzt; jede hat ihren eigenen Zwischenordner. Die Ausgabe
  entsteht zuerst temporär und wird nach geprüftem Erfolg mit demselben Schutz veröffentlicht.
  Vorhandene DNGs und RAWs bleiben.
- **Adobe-Versionsprüfung:** höchstens ein Versuch je lokalem Kalendertag (auch Fehler werden
  gemerkt), nur eine HEAD-Anfrage an den bekannten Adobe-Link (fünf Sekunden, höchstens acht
  Weiterleitungen, nur HTTPS auf `download.adobe.com`). Die lokale Version wird aus den
  Dateieigenschaften gelesen, ohne den Converter zu starten. Kein Download, keine Installation.

## Grenzen

Keine Garantie bei Stromausfall oder auf Netzlaufwerken. Wird derselbe Tag nach einem
Neustart erneut importiert, bevor die Aufnahme lief, erkennt „Überspringen“ ihn nicht; es
entstehen Kopien mit Nummernsuffix (nie Ersetzungen). Die DNG-Prüfung stellt Erfolg und
nicht leere Datei fest, nicht die inhaltliche Richtigkeit. Echter Adobe-Lauf und seltene
Kamera-Metadaten sind nicht umfassend geprüft.

## Beim Ändern beachten

Keine automatische Quelllöschung, keine Ersetzung vorhandener Dateien. Temporäre Reste nie
fremden Aufträgen zuordnen oder löschen. Kollision, Wiederholung, Fehler und Abbruch mit
echten Dateisystemtests prüfen.
