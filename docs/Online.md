# KIONOV.cde als Online-Dienst

Der Browser, der Dateiclient und die persönlichen Projektzugänge verwenden dieselbe Projektversion. Nur die freigegebenen Pläne im Bereich Ausgaben gelten für die Baustelle. Arbeitsdateien bleiben davon unabhängig. Der native Einzelplatz bleibt ohne Verbindung nutzbar und hat ein eigenes JSON-Archiv.

## Auf einem Server bereitstellen

Für den Dienst eine eigene Domain, einen eigenen Projektnamen und getrennte persistente Volumes je Umgebung verwenden. Die SQLite-Datenbank läuft auf einem Host. Keine parallelen Dienstkopien auf einem gemeinsam beschreibbaren Netzlaufwerk starten. Der HTTP-Dienst lauscht ausschließlich auf Loopback. Das Gateway im selben Netzwerk-Namensraum übernimmt den Webzugriff. Für die Leitung eine zufällige 256-Bit-Zeichenfolge in einer separaten Datei außerhalb des Build-Kontexts bereitstellen. Die Datei muss für UID 10001 lesbar sein. Sie darf weder in das Repository noch in das Arbeitsverzeichnis der Synchronisation gelangen.

### Bestehender KIONOV-Host mit Traefik

Die Datei [compose.traefik.yaml](../compose.traefik.yaml) verwendet das vorhandene externe Docker-Netz dokploy-network. Sie veröffentlicht keine Host-Ports. Den Namen der Stufe, Domain und Dateipfad vor dem Start festlegen. Folgende Angaben sind Platzhalter.

```sh
export COMPOSE_PROJECT_NAME=cde-development
export CDE_DOMAIN=cde.example.org
export CDE_ADMIN_FILE=/etc/kionov/cde-development/leitung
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

Nach dem Start den HTTPS-Endpunkt /health und die Anmeldung mit einem eigenen Testprojekt prüfen. Einen unberechtigten Abruf und eine Wiederherstellung vor dem produktiven Einsatz prüfen. Für einen Rückbau mit derselben Compose-Datei stoppen, gespeicherte Volumes behalten. Datenbank und Schlüssel getrennt sichern. Die CORE-Anmeldung, Abrechnung und WebDAV-Zugänge werden nicht automatisch übernommen. Persönliche PLAN-Aufträge im eigenen Benutzerkonto am Einzelplatz öffnen. Der Server verwendet den separaten JSON-Auftragsweg.

## Windows-Ordner verbinden

1. Im Browser **Arbeitsdateien** öffnen. Projektnummer ablesen und den Windows-Starter herunterladen. Die passende kionov-cde.exe im selben Ordner bereitstellen. Der Starter ist auch als [KIONOV-Sync.ps1](../Werkzeuge/KIONOV-Sync.ps1) eingecheckt. Der Client braucht curl mit Unterstützung für --variable und --expand-header.
2. Den Starter in PowerShell mit `./KIONOV-Sync.ps1` aufrufen. HTTPS-Adresse, Projektnummer und persönlichen Zugang eingeben. Ein neuer Sync-Ordner muss leer sein. Mit dem Start wird der automatische Abgleich dieses Ordners autorisiert. Der Schlüssel wird nicht in die Indexdatenbank geschrieben. Pro Gerät, Projekt und Zugang einen eigenen Ordner verwenden.
3. Dateien unter **Arbeit** ablegen. Die erste Ebene entspricht dem freigegebenen Projektordner, beispielsweise Arbeit/Statik/Abstimmung/Notizen.txt. Fachbüros mit Fachprüfungsrecht können Arbeitsstände lesen und hochladen. Prüf- und Freigaberollen mit entsprechendem Zugriff können lesen. Die Projektleitung verwaltet alle Ordner. Externe und Baustelle sehen ausschließlich ausdrücklich bereitgestellte gültige Pläne unter **Ausgaben**.
4. Bearbeitung ist offline mit den bereits heruntergeladenen Dateien möglich. Der laufende Client gleicht alle 30 Sekunden ab. Nach einem Neustart den Starter erneut öffnen. Strg+C beendet die Synchronisation. Einmaliger Lauf über `kionov-cde.exe --sync-once Ordner`, laufender Abgleich über `--sync Ordner`. Die Variablen CDE_SYNC_URL, CDE_SYNC_PROJECT und CDE_SYNC_KEY werden vom Starter gesetzt.
5. Bei konkurrierenden Änderungen bleibt die eigene Datei stehen. Die andere Version liegt unter **Konflikte**. Für eine Zusammenführung die eigene Fassung außerhalb des Arbeitsordners sichern, die Online-Version an den ursprünglichen Ort kopieren und den nächsten Abgleich abwarten. Danach Änderungen zusammenführen. Frühere lokale Versionen liegen unter **Verlauf**. Veraltete oder nicht mehr bereitgestellte Pläne werden nach erfolgreichem Abgleich nach **Nicht-aktuell** verschoben. Bereits heruntergeladene Kopien können offline weder zurückgerufen noch sicher gelöscht werden.
6. Online archivierte Dateien bleiben in der Versionsgeschichte. Die lokale Löschung allein ändert standardmäßig keine Online-Datei. Wer lokale Löschungen als Archivierung weitergeben möchte, aktiviert vor dem Start CDE_SYNC_ARCHIVE=1. Einzelne Dateien können im Browser wiederhergestellt werden. Keine automatische Planfreigabe. Keine Übernahme von .kplan, versteckten Namen, symbolischen Links oder Verzeichnisverknüpfungen. Maximale Dateigröße 32 MiB. Sämtliche Dokumentversionen zählen zum Projektlimit.

Der Client ist ein eigenständiger Rust-Prozess. Windows-Platzhalterdateien, Explorer-Statussymbole und ein automatisch eingerichteter Systemstart sind nicht enthalten.
