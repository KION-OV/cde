# Büroabgleich und Projektabschluss

## Mitgliedschaften abgleichen

Die Leitung öffnet **Mein Büro und Projekte → Büroabgleich öffnen**. Als Grundlage dient die JSON-Antwort von [CORE users](https://github.com/KION-OV/core/blob/workspace-development/src/routes/users.js) für das betreffende Büro mit `GET /api/users?status=all`. Ohne Filter liefert CORE standardmäßig nur aktive Personen. Ein Array oder eine vollständige Seite mit `users` und `pagination.total` ist zulässig. Keine Listen unterschiedlicher Büros zusammenführen.

Die Liste enthält Benutzer-UUID, Namen, CORE-Rolle und Status. Die Antwort belegt weder die Büro-ID noch die KIONOV-Kennung. Die Leitung prüft deshalb die Herkunft und trägt die CORE-Büro-ID bei der ersten Zuordnung selbst ein. Danach ist diese Kennung gebunden. Die Datei ist kein signierter Berechtigungsnachweis. Ein Dateihash dient der Wiedererkennung. Namen und E-Mail-Adressen aus der Liste bleiben im Browser.

1. Liste einlesen und Benutzer anhand geprüfter Identitäten vorhandenen Zugängen zuordnen. Online gilt eine Zuordnung für dieselbe persönliche Kennung in allen Projekten dieses Büros einschließlich Einladungen. Lokal ist ein Schlüsselzugang nur seiner Projektrolle zugeordnet. Die Büroleitung selbst bleibt separat konfiguriert.
2. Grund eingeben, Änderungen prüfen und die betroffenen Projekte kontrollieren. Fehlende Einträge bleiben unverändert. Doppelte Identitäten, widersprüchliche Zuordnungen oder eine geänderte Vorschau blockieren die Übernahme.
3. Erst die Bestätigung schreibt den Bürostand. Bei inactive oder pending löscht CDE die betroffenen Zugänge und Einladungen, entzieht Ordnerrechte und sperrt SITE-Übertragungen. Sync und VIEW prüfen beim nächsten Zugriff erneut. Bereits heruntergeladene Dateien und lokale SITE-Freigabelisten müssen am Gerät behandelt werden.
4. Über den Verlauf lässt sich der letzte Abgleich prüfen und mit Begründung zurücknehmen. Eine Rücknahme oder active stellt keine Rechte wieder her. Zugänge und Ordnerrechte müssen neu erteilt werden. Ein erneuter Entzug durch die Rücknahme wird vorher angezeigt. Der Verlauf bleibt in der Bürodatenbank erhalten.

## Lieferung abschließen

Im **Projektarchiv** zeigt **Originale und Freigaben prüfen** die Dateihashes, gültigen Revisionen je Zweck, Entscheidungen und noch offenen Empfangsbestätigungen. Das Protokoll muss für jedes Paket und jeden Empfänger die vier Schritte bis zur Bestätigung enthalten. Bei fehlender Bestätigung lässt sich weiterhin eine Sicherung exportieren. Der endgültige Abschluss bleibt gesperrt.

Mit Abschlussvermerk und Bestätigung beendet die Leitung alle Projektzugänge außer ihrem eigenen und sperrt SITE-Rückgaben. SQLite schützt die Projektzeile sowie Abschluss und Abgleichprotokolle gegen Änderung und Löschung. Die Leitung kann den Abschluss wieder öffnen und erneut exportieren. Der Hash schützt vor unbemerkten Abweichungen gegenüber dem hinterlegten Stand. Die Datenbank ist kein zertifizierter WORM-Speicher. Wer die Datenbank administriert, kann Schutzmechanismen entfernen. Vollständige Sicherungen getrennt geschützt aufbewahren.

**Wiederherstellung** erfolgt unter **Mein Büro und Projekte**. Datei wählen, Inhalt prüfen, mit dem unabhängig gesicherten Hash vergleichen und eine Kopie anlegen. CDE liest weiterhin cde.archive/1. Bei cde.archive/2 prüft es zusätzlich das Originalverzeichnis. Für beide Formate prüft es die Originalbytes, die Paketmanifeste, Ereignisfolge und die aus den Entscheidungen rekonstruierten Freigaben. Der Prüfwert der Quelle steht im Verlauf der neuen Projekt-ID. Das Ursprungsprojekt bleibt unverändert. PLAN-Auftrag, aktive Übertragungen, Zugänge und Ordnerrechte müssen neu eingerichtet werden. Für eine unabhängige Prüfung die Kopie in einer getrennten Installation anlegen.

## SITE-Rückfrage mit Terminbeleg

Unter **PLAN und SITE** liest die Büroleitung die vom Paketempfänger bereitgestellte Datei `site.draft.json` ein. Die Aufnahme gehört zum ursprünglichen Auftrag, Planbild und Raum. Ohne Anhang bleibt die bisherige Rückfrage möglich. Mit `kionov.site-schedule/1` werden Eintrags- und Versionskennung, Fotoverweis, Aufmaß, UTC-Zeiten und Erfassungsdatum geprüft. Der Fotoverweis ist ein Abgleich der Hashangaben. Die Bilddatei wird an dieser Stelle nicht eingelesen.

Die Übersicht fasst je Vorgang die Leistung in der angegebenen Einheit, Unterbrechungen in Minuten abzüglich Pause und Nacharbeiten als Stückzahl zusammen. CDE multipliziert bis zu drei Aufmaßfaktoren und rundet einmal auf Tausendstel. Die Leitung vergleicht Vorgang und Einheit mit dem aktuellen Terminplan, bestätigt jeden Vorgang und speichert ihre begründete Antwort. Offene Belege bleiben intern. Zurückgegebene Belege gehen nur als Antwort an SITE.

**Antwort.json** enthält die ursprüngliche Frage samt Anhang und die gespeicherte Antwort. Die Datei ist nur für den ursprünglichen Paketempfänger bestimmt. **Entwurf für SCHEDULE** erzeugt separat eine reduzierte site.draft.json ohne interne Notizen, CDE-Verlauf und persönliche Zeitlisten. Enthalten bleiben Autor, Frage und Leistungsbeschreibungen. Diese vor dem Export auf personenbezogene Angaben prüfen. Die Datei ausschließlich im berechtigten Projektkreis zusammen mit dem ursprünglichen Paket verwenden. SCHEDULE prüft den Vorgang, die Einheit, die PLAN-Quelle und das separat bestätigte Manifest. Erst dort entscheidet die zuständige Person über die Fortschreibung.

Eine korrigierte Ausgabe derselben Aufnahme benötigt eine neue Belegversion und einen Änderungsgrund. Nach einem Export ist zusätzlich ein neuer SITE-Auftrag für dieselbe Firma erforderlich. Die alte Prüfung bleibt im Verlauf und kann nicht erneut ausgegeben werden. Für andere Aufnahmen ist ein eigener SITE-Auftrag nötig. Abgelaufene oder entzogene Pakete sperren beide Dateien. Bereits gespeicherte Kopien müssen außerhalb von CDE gesondert behandelt werden.
