# KIONOV.cde als Online-Dienst

Der Browser, der Dateiclient und die persönlichen Projektzugänge verwenden dieselbe Projektversion. Nur die freigegebenen Pläne im Bereich Ausgaben gelten für die Baustelle. Arbeitsdateien bleiben davon unabhängig. Der native Einzelplatz bleibt ohne Verbindung nutzbar und hat ein eigenes JSON-Archiv.

## Auf einem Server bereitstellen

Für den Dienst eine eigene Domain, einen eigenen Projektnamen und getrennte persistente Volumes je Umgebung verwenden. Die SQLite-Datenbank läuft auf einem Host. Keine parallelen Dienstkopien auf einem gemeinsam beschreibbaren Netzlaufwerk starten. Der HTTP-Dienst lauscht ausschließlich auf Loopback. Das Gateway im selben Netzwerk-Namensraum übernimmt den Webzugriff. Vor dem Start die [KIONOV-Anmeldung](Anmeldung.md) für die gewählte Stufe einrichten. Die Compose-Varianten enthalten das Anmelde-Gateway. Die öffentliche Anwendung akzeptiert ausschließlich persönliche Sitzungen über den offiziellen Aussteller und daraus erteilte, projektgebundene Sync- und VIEW-Zugänge.

### Bestehender KIONOV-Host mit Traefik

Die Datei [compose.traefik.yaml](../compose.traefik.yaml) verwendet das vorhandene externe Docker-Netz dokploy-network. Sie veröffentlicht keine Host-Ports. Den Namen der Stufe, Domain und Dateipfad vor dem Start festlegen. Folgende Angaben sind Platzhalter.

```sh
export COMPOSE_PROJECT_NAME=cde-development
export CDE_DOMAIN=cde.example.org
export CDE_STAGE=development
export CDE_CLIENT_ID=kionov-cde-web
export CDE_OIDC_FILE=/etc/kionov/cde-development/oidc
export CDE_GATE_FILE=/etc/kionov/cde-development/gate
export CDE_LEAD_ID="${BESTAETIGTE_KENNUNG:?Persönliche KIONOV-Kennung fehlt}"
docker compose -f compose.traefik.yaml config --quiet
docker compose -f compose.traefik.yaml up -d --build
```

Den Router nach Freigabe separat in die dynamische Traefik-Konfiguration des Hosts aufnehmen. Der Domainname muss auch im Gateway übereinstimmen. Andere Router unverändert lassen.

```yaml
http:
  routers:
    cde-development:
      entryPoints: [websecure]
      rule: "Host(`cde.example.org`)"
      service: cde-development
      tls:
        certResolver: letsencrypt
  services:
    cde-development:
      loadBalancer:
        servers:
          - url: http://cde-development-gateway:8080
```

### Separater Server

Auf einem eigenen Host mit freien Ports 80 und 443 und passender DNS-Zuordnung stattdessen [compose.yaml](../compose.yaml) verwenden. Caddy bezieht dort das TLS-Zertifikat. Die gleichen Umgebungsvariablen setzen und `docker compose up -d --build` ausführen. Niemals beide Varianten für dieselbe Installation starten.

Nach dem Start den HTTPS-Endpunkt /health und die Anmeldung mit einem eigenen Testprojekt prüfen. Einen unberechtigten Abruf und eine Wiederherstellung vor dem produktiven Einsatz prüfen. Für einen Rückbau mit derselben Compose-Datei stoppen, gespeicherte Volumes behalten. Datenbank und Schlüssel getrennt sichern. Die Anmeldung nutzt denselben Aussteller wie CORE. Die CDE-Projektrollen, Abrechnung und WebDAV-Zugänge sind voneinander unabhängig. Persönliche PLAN-Aufträge im eigenen Benutzerkonto am Einzelplatz öffnen. Der Server verwendet den separaten JSON-Auftragsweg.

## Windows-Ordner verbinden

1. Im Browser **Arbeitsdateien** öffnen. Projektnummer ablesen und den Windows-Starter herunterladen. Die passende kionov-cde.exe im selben Ordner bereitstellen. Der Starter ist auch als [KIONOV-Sync.ps1](../Werkzeuge/KIONOV-Sync.ps1) eingecheckt. Der Client braucht curl mit Unterstützung für --variable und --expand-header.
2. Den Starter in PowerShell mit `./KIONOV-Sync.ps1` aufrufen. Unter **Mein Zugang** einen Sync-Code erstellen. HTTPS-Adresse, Projektnummer und diesen Code eingeben. Im lokalen Schlüsselbetrieb gilt der persönliche Schlüssel. Ein neuer Sync-Ordner muss leer sein. Mit dem Start wird der automatische Abgleich dieses Ordners autorisiert. Der Code wird nicht in die Indexdatenbank geschrieben. Pro Gerät, Projekt und Zugang einen eigenen Ordner verwenden.
3. Dateien unter **Arbeit** ablegen. Die erste Ebene entspricht dem freigegebenen Projektordner, beispielsweise Arbeit/Statik/Abstimmung/Notizen.txt. Fachbüros mit Fachprüfungsrecht können Arbeitsstände lesen und hochladen. Prüf- und Freigaberollen mit entsprechendem Zugriff können lesen. Die Projektleitung verwaltet alle Ordner. Externe und Baustelle sehen ausschließlich ausdrücklich bereitgestellte gültige Pläne unter **Ausgaben**.
4. Bearbeitung ist offline mit den bereits heruntergeladenen Dateien möglich. Der laufende Client gleicht alle 30 Sekunden ab. Nach einem Neustart den Starter erneut öffnen. Strg+C beendet die Synchronisation. Einmaliger Lauf über `kionov-cde.exe --sync-once Ordner`, laufender Abgleich über `--sync Ordner`. Die Variablen CDE_SYNC_URL, CDE_SYNC_PROJECT und CDE_SYNC_KEY werden vom Starter gesetzt.
5. Bei konkurrierenden Änderungen bleibt die eigene Datei stehen. Die andere Version liegt unter **Konflikte**. Für eine Zusammenführung die eigene Fassung außerhalb des Arbeitsordners sichern, die Online-Version an den ursprünglichen Ort kopieren und den nächsten Abgleich abwarten. Danach Änderungen zusammenführen. Frühere lokale Versionen liegen unter **Verlauf**. Veraltete oder nicht mehr bereitgestellte Pläne werden nach erfolgreichem Abgleich nach **Nicht-aktuell** verschoben. Bereits heruntergeladene Kopien können offline weder zurückgerufen noch sicher gelöscht werden.
6. Online archivierte Dateien bleiben in der Versionsgeschichte. Die lokale Löschung allein ändert standardmäßig keine Online-Datei. Wer lokale Löschungen als Archivierung weitergeben möchte, wählt beim Starter -Archivieren oder beim direkten Programmstart CDE_SYNC_ARCHIVE=1. Einzelne Dateien können im Browser wiederhergestellt werden. Keine automatische Planfreigabe. Keine Übernahme von .kplan, versteckten Namen, symbolischen Links oder Verzeichnisverknüpfungen. Maximale Dateigröße 32 MiB. Sämtliche Dokumentversionen zählen zum Projektlimit.

Der Client ist ein eigenständiger Rust-Prozess. Windows-Platzhalterdateien, Explorer-Statussymbole und ein automatisch eingerichteter Systemstart sind nicht enthalten.

## Umbenennungen und Konflikte

Im Browser unter **Arbeitsdateien** umbenennen oder im synchronisierten Ordner verschieben. Innerhalb desselben obersten Projektordners erkennt der Client einzelne Dateien anhand der Dateikennung. Dabei können sich Name und Inhalt ändern. Alte und neue Version werden gemeinsam gespeichert. Eine vorhandene Zieldatei wird nicht überschrieben. Bei einer gleichzeitigen Änderung der Quelle zuerst die Datei zurückverschieben und den Konflikt klären. Kopien, Hardlinks und Programme, die eine Datei beim Speichern ersetzen, können neue Kennungen erzeugen. In diesen Fällen Quelle und Ziel getrennt prüfen. Für reine Änderungen der Großschreibung einen Zwischennamen verwenden und zweimal abgleichen.

Für die gezielte Entscheidung den laufenden Abgleich stoppen. Beispiel für einen bereits gemeldeten Konflikt im zuvor verbundenen Ordner mit gesonderter Projektauswahl im Starter

```powershell
./KIONOV-Sync.ps1 -Konflikt 'Arbeit/Statik/Bericht.txt' -Behalten online
```

Mit **online** die aktuelle Serverfassung übernehmen und die lokale Fassung im Verlauf sichern. Mit **lokal** die eigene Version als neue Version hochladen. Bei lokaler Löschung bedeutet **lokal** die ausdrückliche Online-Archivierung. Die Entscheidung gilt nur für den bereits gemeldeten lokalen Hash und die gemeldete Online-Version. Die restlichen Dateien werden einmal mit abgeglichen. Der lokale Index bleibt im Ordner. Downloads brauchen ein lokales Dateisystem mit Hardlinks wie NTFS. Nach einem Abbruch holt der Client fehlende Dateien beim folgenden Lauf erneut. Eine nicht mehr sichtbare Arbeitsdatei wird bei einem erfolgreichen Listenabgleich nach Nicht-aktuell verschoben. Bei einer vollständigen Zugangssperre endet der Client ohne weitere Übertragung.

## Lokale KI für Astra

Der lokale Projektdienst übernimmt die persönlichen Einstellungen aus der Startumgebung. Für den bereits laufenden Grat-Server vor dem Start mit `--serve` die folgenden Werte setzen. Datenbankpfad und Zugang wie im [Projektdienst](Projektdienst.md) einrichten.

```powershell
$env:CDE_AI_MODEL = 'grat'
$env:CDE_AI_PORT = '18473'
```

Der Astra-Bereich der Weboberfläche zeigt das konfigurierte Modell. Zum Ändern den Dienst mit der eigenen Umgebung neu starten. Die Option `--grat` allein ändert die native Darstellung. Sie startet keinen Modellserver. Grat erhält eine strukturierte Anfrage mit deaktiviertem Denkmodus und höchstens 384 Ausgabetokens. Frage und vorgeschlagener Text sind bearbeitbar. Der Standardport für Grat ist 18473, für andere Modelle 11434.

Das Modell muss lokal über /v1/chat/completions erreichbar sein. Für den Containerbetrieb ein geprüftes lokales llama.cpp-Server-Image unter CDE_LLAMA_IMAGE und eine lokale GGUF-Datei mit absolutem Pfad unter CDE_GGUF festlegen. CDE_AI_MODEL ist der Modellalias. Beim Start als zweite Compose-Datei `-f compose.ki.yaml` angeben. Der Modellserver lauscht ausschließlich auf Loopback. Das Overlay lädt kein Modell herunter. Nur vertrauenswürdige lokale Modelle und Images ohne Weiterleitung verwenden.

Astra erhält auf Anforderung die Frage, sichtbare Registerinformationen einschließlich Kommentaren und bei der Leitung die Firmenliste. Originaldateien, Journal, Aufträge und Anmeldegeheimnisse gehören nicht zum Modellkontext. Die lokale Prüfung kontrolliert die Auswahl, Zugänge und Freigaben nach dem Modellaufruf erneut. Die Leitung kann den Text korrigieren, die Auswahl im Verteiler bearbeiten und den Entwurf erneut prüfen. Andere interne Rollen können Vorschläge als Prüfkommentar einsetzen. Die Übernahme in die Eingabe lässt sich zurücknehmen. Freigabe und Bereitstellung bleiben getrennte Entscheidungen.

### Freies Gespräch im Entwicklungszweig

Bei konfiguriertem lokalem Modell in der rechten Leiste mit **Astra fragen** beginnen. Im Desktop dazu den Arbeitsbereich des Planregisters öffnen. Ein normaler Satz genügt. Beschreibe etwa, für welches Gewerk die gültigen Pläne vorbereitet werden sollen. Bei mehreren passenden Firmen die Rückfrage im selben Feld beantworten. Eine Korrektur kann sich auf die bisherige Auswahl beziehen. Das Gespräch bleibt im Arbeitsspeicher. Beim Projekt- oder Rollenwechsel wird es zurückgesetzt.

Die Vorschau unterscheidet Rückfrage, Auskunft, Soll-Lieferung, Prüfkommentar und Verteiler. Verteilervorschläge prüft das Register erneut anhand der ausgewählten Firmen, aktuellen Revisionen und Rechte. Kommentarvorschläge sind an den ausgewählten Stand gebunden. Termine und Zuständigkeiten vor dem Speichern im Formular prüfen. Das Modell kennt keinen bürospezifischen Feiertagskalender. Ein Ausfall lässt die manuelle Facharbeit verfügbar. Die produktive Installation verwendet weiterhin den unter [Betrieb](../betrieb/README.md) beschriebenen Stand.

### Einzelprüfung mit Grat am 17. Dezember 2026

Im Windows-Projektdienst mit temporärer Datenbank wurde über die Browseroberfläche genau ein Vorschlag beim lokalen Grat-Server auf Port 18473 angefordert. Das synthetische Projekt enthielt T-201, Revision A, mit Freigabe zur Ausführung und Leserecht für Testbau Nord. Grat wählte Blatt 0 und Empfänger 2 korrekt aus. Die lokale Prüfung ergab einen verwendbaren Plan und keine offenen Punkte. Der Begleittext „Keine weiteren Angaben vorhanden.“ war zu allgemein. Der Text wurde im Browser bearbeitet und die Vorschau verworfen. Die Projektsicht blieb unverändert bei Version 10, ohne gespeicherten Entwurf und mit null Paketen. Es fand kein Versand statt. Diese Einzelprüfung belegt die Kopplung für diesen Fall. Sie belegt keine allgemeine Textqualität oder fachliche Freigabe durch das Modell.
