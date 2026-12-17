# Berechtigte Übertragung zwischen CDE und SITE

Die Projektleitung wählt im Projektdienst unter **Planregister** die konkrete PNG-Revision und den Zweck Ausführung. Die Berechtigung zur Ausführung muss von einer Freigaberolle ausdrücklich erteilt worden sein. Das Original muss zum gegenwärtigen PLAN-Stand gehören. Der Empfänger braucht einen aktiven persönlichen Zugang und das Ausführungsrecht im Projektordner.

Unter **PLAN und SITE** die bestätigte snapshot.json einlesen. Nur die erlaubten Räume angeben. Empfänger wählen. **SITE darf für diese Ausgabe und diesen Empfänger eine Rückfrage mit Dateien ausgeben** ist zunächst ausgeschaltet. Erst das Ankreuzen und die Bestätigung beim Erzeugen setzen transfer im Manifest. Jede weitere Ausgabe erfordert eine neue Entscheidung. Der lokale Einzelplatz erstellt weiterhin reine Lesepakete. Für eine dokumentierte Rückgabe den Projektdienst verwenden.

## Paket und unabhängige Freigabe

1. manifest.json, snapshot.json und plan.png unverändert in einem neuen Ordner sichern. Der Hash des Manifests wird im Projektdienst angezeigt. Die Datei enthält eine eigene operationId. snapshotHash bezeichnet den PLAN-Stand, kplanDigest den internen Revisionsprüfwert. snapshotFileHash und planHash gelten für die exakten ausgegebenen Bytes.
2. Die unabhängige Freigabestelle prüft das Manifest, die Person, die Raumliste und die Quelle. Sie führt auf dem SITE-Gerät eine eigene Liste KIONOV_SITE_RIGHTS mit einem bestätigten Manifestprüfwert pro Zeile einschließlich sha256:. CDE erzeugt oder ändert diese Liste nicht. Ist für den Projektdienst ebenfalls KIONOV_SITE_RIGHTS konfiguriert, prüft CDE den Eintrag zusätzlich beim Rücklauf. Die Listen gehören niemals in das Paket.
3. In SITE die passende .kplan öffnen, dann unter Begehung das Offline-Paket über manifest.json importieren. Raum wählen, Punkt auf dem Plan markieren, Adressat und Rückfrage ergänzen. Vorschlag übernehmen, den Auftrag in die Warteschlange aufnehmen und die lokale Dateiausgabe ausdrücklich auslösen.
4. Die erzeugte site.draft.json in CDE unter **Rückfragen** prüfen und übernehmen. CDE vergleicht den vollständigen Auftrag, den Zeitpunkt, die noch gültige Freigabe, Empfängerrechte, Planhash, Raum und Prüfpunkt. Eine zweite Übernahme desselben Vorgangs wird verhindert. Medien aus dem SITE-Ausgabeordner bleiben getrennt. CDE übernimmt die Referenzen in der Frage. Eine Antwort kann gespeichert und als JSON ausgegeben werden.

## Entzug und erneute Vergabe

Unter **SITE-Ausgaben** die betroffene Ausgabe entziehen. Den alten Hash zusätzlich aus den unabhängigen Listen entfernen. Ein bereits getrenntes Gerät kennt den Entzug erst nach der Aktualisierung seiner Liste oder dem Import einer neueren Ausgabe. Der Projektdienst weist den entzogenen Auftrag sofort zurück. Die Originaldaten und die Prüfsummen bleiben erhalten. Wechsel des Ausführungsstands, Schlüsselwechsel, Sperrung, Entzug des Ordnerrechts, Modellwechsel oder Archivwiederherstellung beenden die bisherige Übertragung. Die Wiedervergabe eines Leserechts reaktiviert keinen alten Auftrag. Ein neues Paket benötigt eine neue operationId, einen späteren Abrufzeitpunkt und eine erneute unabhängige Bestätigung.

## Synthetischer Rundlauf

[Projektrundlauf.py](../Werkzeuge/Projektrundlauf.py) verwendet eine temporäre Datenbank und lokal erzeugte Testdaten. Mit Python und dem Pfad zur gebauten Anwendung aufrufen. Ein optionaler zweiter Parameter gibt einen neuen Ausgabeordner an. Der Test lässt CDE die Originaldateien erzeugen und prüft das Rückgabeformat mit einer synthetisch aufgebauten site.draft. Die SITE-Anwendung wird dabei nicht gestartet. Für den separaten Abgleich die synthetische Testbau.kplan und das freigegebene Paket verwenden. Es werden weder Schlüssel noch Berechtigungslisten exportiert. Die Testdatenbank wird nach dem Durchlauf entfernt.
