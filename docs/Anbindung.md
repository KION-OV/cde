# KIONOV.plan und Astra in KIONOV.cde

## Im aktuellen Programm

Für den gemeinsamen Arbeitsablauf siehe [Projektdienst](Projektdienst.md). Der [Einzelplatz](Planlauf.md) und der Dienst verwenden den gemeinsamen [PLAN-Adapter](../src/planauftrag.rs).

Der lokale Leser öffnet einen gespeicherten Stand im SQLite-Format 2. Die Verbindung ist schreibgeschützt. Header, Schema, Revision und SHA-256-Prüfwerte der Daten werden geprüft. Die Objektverweise müssen mit den Ebenen und den zugehörigen Wänden übereinstimmen. Ein fremdes Format, eine unvollständige Zuordnung oder beschädigte Prüfdaten führen zu einer Fehlermeldung. Der bisher geöffnete Stand bleibt verfügbar.

Je Ebene zeigt die Fachansicht „Register des eingelesenen Stands“. Grundlage sind die übernommenen Zeichenobjekte. Modellumfang nach Geschoss, ohne Planfreigabe. Die Anzeige macht keine Annahmen zu unbekannten fachlichen Eigenschaften.

Das [lokale Archiv](Planlauf.md) im Format `kionov.cde/2` enthält Modul, Projekt, Revision, Prüfwert und Bearbeitungszustand. Ein anderer Quellstand wird beim Laden abgewiesen. Speichern verwendet einen neuen Namen und prüft das Ergebnis durch Wiederlesen. Die Quelle bleibt unverändert. Zwischenstände sind lokal. Eine Serververbindung ist nicht erforderlich.

## Vorgeschlagene Übergabe

Die beiden eingecheckten JSON-Dateien enthalten ein synthetisches Modell und die erwartete Übergabe für dieses Modul. Sie sind Entwicklungsbeispiele und keine direkt in PLAN zu öffnenden Projektdateien.

- [Synthetischer Quellstand P27](../beispiele/PLAN-P27.json)
- [Auftrag und erwartetes Ergebnis](../beispiele/uebergabe.json)
- Modulkennung cde im Vertrag kionov.plan-handoff/1
- Fachaktion prepareIssue mit Fokus auf T-201, D-17

### Daten aus PLAN

Planindex, Zeichnungsstände, Plannummern, Geschosse, Blattgrenzen, fachliche Modellpakete und Freigabezweck als Vorschlag.

### Fachdaten ergänzen

PLAN liefert einen Planstand. CDE führt Prüflauf, Gültigkeit je Zweck, Partnerrechte und Ausgabeereignisse.

### Bei neuer Revision

Ein geändertes Blatt erzeugt eine neue Lieferung. Gültige Ausgaben und die zugehörigen Empfangsbelege bleiben erhalten.

### Rückgabe an PLAN

Prüfkommentare, freigegebene Revision und Link zur Ausgabe.

## Astra anbinden

1. Für den gewählten Bereich nur zulässige Daten aus dem bestätigten Quellstand lesen. Den Umfang und fehlende Werte sichtbar machen.
2. Einen typisierten Auftrag mit Projekt, Revision, Prüfwert und eindeutiger Vorgangskennung erstellen. Den Auftrag fachlich validieren, bevor ein Werkzeug läuft.
3. Das Werkzeug erzeugt einen Entwurf mit Quellen und Annahmen. Änderungen am Quellstand während des Laufs führen zu einem sichtbaren Konflikt.
4. Betroffene Objekte markieren, die vorgeschlagene Änderung erklären und Korrekturen zulassen. Übernehmen und Rücknahme protokollieren.
5. Nur eine berechtigte Person entscheidet über die Weitergabe. Das Ergebnis muss erneut gegen den Ausgangsstand geprüft werden. Einen identischen Auftrag höchstens einmal anwenden.

Der aktuelle Astra-Bereich verwendet lokale Regeln aus [fach.rs](../src/fach.rs). Modellzugriff, KI-Dienst, Werkzeugberechtigungen und sicherer Rückkanal sind getrennte Entwicklungsaufgaben.
