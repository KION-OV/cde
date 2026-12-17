# KIONOV.cde · Gemeinsamer Projektraum

[Start](../README.md) · [PLAN und Astra](Anbindung.md) · [Ansichten](Design.md) · [Übergabe](../beispiele/uebergabe.json) · [Arbeitspakete](Arbeitspakete.md)

Interner Entwicklungsentwurf · 17.12.2026 · Die Bilder zeigen beabsichtigte Arbeitsschritte mit Beispieldaten.

> Dieses Dokument beschreibt das Produktziel. Den heute ausführbaren Umfang und die Grenzen der Entwicklungsversion zeigt die [Startanleitung](../README.md).

## Ziel und Nutzer

Ein Planlauf startet mit einer Ausgabe aus KIONOV.plan und führt über die Freigabe zur Ausführung bis zum Empfang durch zwei Firmen. Die Bauleitung muss auch vom alten Papierplan aus erkennen, ob sie den gezeigten Stand noch verwenden darf.

Projektleitung richtet den Datenraum ein. Fachbüros liefern Entwürfe. Prüfende kommentieren. Nur freigabeberechtigte Personen bestimmen den Verwendungszweck. Die Baustelle liest die für sie veröffentlichten Stände.

## Entwurfsansicht

![Planregister mit sechs Plänen, der geänderten Deckenöffnung in T-201 und Astras Hinweis auf die ausstehende Freigabe.](Bilder/KIONOV.cde.webp)

## Erste fachlich nutzbare Version

Webanwendung mit zentralem Versionsspeicher, PDF-Vorschau und unverändertem IFC-Anhang. Die erste Lieferung umfasst Planregister, Prüfanmerkung, Freigabe, Verteiler und Ausgabeprotokoll. CORE darf Kontakte vorschlagen. Eine Rolle im Büro erteilt keine Rechte im Bauprojekt.

## Daten aus KIONOV.plan

### Übernehmen

Planindex, Zeichnungsstände, Plannummern, Geschosse, Blattgrenzen, fachliche Modellpakete und Freigabezweck als Vorschlag.

### Fachdaten ergänzen

PLAN liefert einen Planstand. CDE führt Prüflauf, Gültigkeit je Zweck, Partnerrechte und Ausgabeereignisse.

### Neue PLAN-Revision prüfen

Ein geändertes Blatt erzeugt eine neue Lieferung. Gültige Ausgaben und die zugehörigen Empfangsbelege bleiben erhalten.

### An PLAN zurückgeben

Prüfkommentare, freigegebene Revision und Link zur Ausgabe.

Der Einstieg bindet drawingRegister an die PLAN-Revision. Die aktive Auswahl (T-201, D-17) ist der Startpunkt der Ansicht. Den inhaltlichen Umfang legt der Fachauftrag fest. Der Quelldatensatz bleibt unverändert. Eine bestätigte Rückgabe erzeugt eine eigene PLAN-Operation.

## Gemeinsame Arbeit mit Astra

> Bereite den Planversand vor. Was fehlt noch?

Astra liest ausschließlich die für die Rolle zugelassenen Planstände und Liefertermine. Der Agent baut pro Empfänger eine Liste erlaubter Revisionen auf, nennt jede Lücke und legt den Verteiler als Entwurf ab. Eine bisher gültige Ausgabe ersetzt eine angeforderte neue Lieferung nur nach ausdrücklicher Auswahl. Vor Versand prüft der Server alle Revisionen und Rechte erneut.

### Korrektur im laufenden Auftrag

Während Astra das Paket erstellt, ergänzt die Projektleitung eine Empfängerin. Der Vorschlag darf diese Änderung nicht verdrängen. Beim erneuten Prüfen muss die hinzugekommene Person eigene Berechtigungen für jedes Dokument besitzen.

### Arbeitsstände und Entscheidungsrechte

Erwartet → eingegangen → in Prüfung → freigegeben oder zurückgegeben. Der gültige Stand ist ein eigener Verweis je Plan und Zweck. Zurückziehen entfernt diesen Verweis mit protokolliertem Grund. Eine alte Revision rückt dabei nie automatisch nach.

Auswahl und Vorschau funktionieren auch per Tastatur und ohne Sprachdienst. Astra meldet den Abschluss erst nach Rückgabe des Fachwerkzeugs. Abbruch, Konflikt, Fehler und gesperrte Ausgabe sind getrennte Zustände. Für Rechte, Freigaben, Rücknahme und Modellwechsel gilt der [gemeinsame Vertrag](Anbindung.md).

## Fachobjekte und Schnittstellen

| Objekt | Vorgeschlagene Felder |
|---|---|
| Drawing | id, projectId, number, discipline, title, responsibleOrg, dueOn |
| Revision | id, drawingId, label, fileHash, authorId, submittedAt, parentId, use, state |
| Decision | revisionId, use, actorId, outcome, commentRef, at, expectedVersion |
| IssuePackage | id, recipientIds, revisionIds, manifestHash, state, sentAt |
| Receipt | packageId, recipientId, event, timestamp, evidenceRef |

prepareIssue(project, drawingIds, purpose, recipients) → draftId, eligible, blocked, checksums. approveRevision und sendIssue sind getrennte Befehle mit eigenem Bestätigungszeitpunkt. VIEW erhält eine lesbare Revision, SITE die freigegebene Ausgabe mit letztem Abrufzeitpunkt.

## Umsetzungsreihenfolge und Abnahme

### CDE-01 · Lieferliste und Projektrechte

Rollenmatrix für Firmen, Ordner und Zwecke anlegen. T-201 als Soll-Lieferung erfassen. Dateihash und Planrevision getrennt führen.

**Abnahmetest**

Ein externes Büro ohne Recht findet T-201 weder über Suche noch über einen direkten Dateilink. Zwei Dateien mit abweichendem Hash unter demselben Revisionsbuchstaben lösen einen Konflikt aus.

### CDE-02 · Planprüfung und Freigabe

PDF-Seite und normierte Koordinate am Kommentar speichern. Die gültige Revision je Zweck in einer Transaktion umstellen.

**Abnahmetest**

Beim Eingang von C gilt B weiter. Nach Freigabe von C führt der QR-Code von B zur Warnung. Der alte Kommentar verweist weiterhin auf B.

### CDE-03 · Astra und Verteiler

Sechs Pläne aus dem Register mit Empfängern, Ständen und Freigaben abgleichen. Eine Vorschau mit Sperrgründen speichern.

**Abnahmetest**

Fünf Revisionen sind verwendbar, T-201 C bleibt gesperrt. Kein Versandereignis entsteht. Eine während der Vorschau entzogene Berechtigung blockiert die Ausgabe.

### CDE-04 · Nachvollziehbare Zustellung

Freigegebenes Manifest unveränderbar sichern. Versandversuche, Bereitstellung, Abruf und Bestätigung separat schreiben.

**Abnahmetest**

Doppeltes Bestätigen erzeugt nur ein Paket. Ein bereitgestelltes Paket ohne Abruf zeigt keinen Empfang. Ein Offline-Gerät zeigt den letzten Prüfzeitpunkt.

### CDE-05 · Projektabschluss

Dateien, Planregister, Entscheidungen und Prüfsummen in ein Archiv exportieren. Wiederherstellung in getrennter Testumgebung durchführen.

**Abnahmetest**

Ein unabhängiger Import findet alle sechs Originale über ihre Prüfsummen und rekonstruiert den gültigen Stand für den gewählten Zweck.

## Ansichten und Agentenaufträge

Die Bilder sind Zielbilder. Der erste Lieferumfang ist oben abgegrenzt. Auch spätere Funktionen sind hier visualisiert.

### [Planregister](Bilder/KIONOV.cde.webp)

**Schalplan Decke EG** · T-201 · Revision C · Zur Prüfung

> Bereite den Planversand vor. Was fehlt noch?

Ich habe sechs Pläne abgeglichen und das Paket vorbereitet. Für T-201 fehlt die Freigabe von C. Auf der Baustelle gilt weiterhin B.

Nächste Handlung im Entwurf ist „Freigabe prüfen“.

### [Modelleingang](Bilder/KIONOV.cde-eingang.webp)

**Lieferung 08** · 03.02.2027 · Eingang · In Prüfung

> Prüfe die neue Lieferung. Sind alle Fachmodelle da?

Ich habe drei Dateien dem Lieferplan zugeordnet. Das Elektromodell fehlt. Die Rückfrage an das Fachbüro liegt im Entwurf bereit.

Nächste Handlung im Entwurf ist „Rückfrage öffnen“.

### [B und C im Vergleich](Bilder/KIONOV.cde-vergleich.webp)

**Öffnung D-17** · T-201 · Decke EG · Geändert

> Prüfe, ob die Öffnung größer geworden ist oder nur verschoben wurde.

Ich habe die Achsen beider Pläne zur Deckung gebracht. D-17 ist gleich groß und liegt 60 cm weiter östlich. Ich habe die Stelle für die Prüfung markiert.

Nächste Handlung im Entwurf ist „Zur Anmerkung“.

### [Prüfung und Freigabe](Bilder/KIONOV.cde-pruefung.webp)

**Prüfschritt 03** · Revision C · Ausführung · Ausstehend

> Fasse die bisherigen Rückmeldungen zusammen. Wer muss noch entscheiden?

Ich habe zwei Rückmeldungen übernommen. Die Bauleitung muss die neue Lage von D-17 bestätigen. Die Freigabe bleibt offen.

Nächste Handlung im Entwurf ist „Belege ansehen“.

### [Zugriff je Firma](Bilder/KIONOV.cde-verteiler.webp)

**Elektro · extern** · Empfänger 04 · Eingeschränkt

> Welche Pläne darf ich an die Elektroplanung weitergeben?

Ich habe für Elektro Süd zwei zulässige Pläne ausgewählt. Drei Dateien bleiben ausgeschlossen. Zusätzliche Rechte habe ich nicht vergeben.

Nächste Handlung im Entwurf ist „Teilpaket prüfen“.

### [Empfangsbestätigung](Bilder/KIONOV.cde-nachweis.webp)

**Paket 10** · T-201 C · Ausführung · 1 Antwort offen

> Wer hat den freigegebenen Schalplan ausdrücklich bestätigt?

Zwei Firmen haben den Empfang bestätigt. Holzbau West hat die Datei abgerufen. Ich habe eine Erinnerung für diese Firma vorbereitet.

Nächste Handlung im Entwurf ist „Erinnerung prüfen“.

## Pilot und Ausbau

**Im Pilot messen**

Zeit vom Eingang bis zum vollständig geprüften Verteiler, fehlgeleitete Revisionen und ungeklärte Lieferungen. Eine unberechtigte Ausgabe stoppt den Pilot.

**Grenzen**

Keine automatische Freigabe, keine öffentliche Datei hinter einem QR-Code und keine Aussage über den rechtlichen Beweiswert eines Abrufs.

**Weitere Entwicklung**

Anschließend Lieferkalender, mehrstufige Prüfketten, Modellvorschau und OpenCDE-Anbindung untersuchen. Für den kostenlosen Betrieb vor einer breiten Freigabe ein komplettes Pilotprojekt mit mehreren Revisionen sichern und zurückspielen. Speicher, Übertragungsdauer und Wiederherstellungszeit protokollieren.
