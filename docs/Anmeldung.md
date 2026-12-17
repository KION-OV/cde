# KIONOV-Anmeldung für CDE

Im Online-Betrieb läuft der Browser über das Anmelde-Gateway. Caddy reicht den Verkehr ausschließlich an 127.0.0.1:8972 weiter. Der Rust-Dienst lauscht im selben Netzwerk-Namensraum auf 127.0.0.1:8971. Nur das Gateway sendet die bestätigte Personenkennung mit dem internen Dienstgeheimnis. Die beiden Ports dürfen nicht veröffentlicht werden. Der eigenständige lokale Dienst ohne CDE_HOSTED verwendet weiterhin seine lokalen Schlüssel. Eine Online-Datenbank darf nicht als lokaler Dienst gestartet werden.

## Extern einzurichten

1. **Stufe und Adresse wählen.** Für jede Installation die eigene CDE-Domain mit DNS, HTTPS und passendem Router einrichten. Dieselbe Stufe wie für das zugehörige CORE verwenden. Die vom Dienst akzeptierten Aussteller sind festgelegt.

| CDE_STAGE | Aussteller |
|---|---|
| development | https://login-dev.kionov.com/realms/kionov-dev |
| beta | https://login-beta.kionov.com/realms/kionov-beta |
| production | https://login.kionov.com/realms/kionov |

2. **Eigenen vertraulichen Client im vorhandenen Realm registrieren.** Als CDE_CLIENT_ID ist kionov-cde-web oder kionov-cde-web mit einem durch Bindestrich abgetrennten Stufennamen vorgesehen. Die Registrierung erfolgt durch die KIONOV-Administration. Pro Stufe ausschließlich die konkrete Rücksprungadresse `https://<CDE_DOMAIN>/callback` erlauben. Keine Platzhalter oder fremden Redirects. Authorization Code mit PKCE S256, Client-Authentifizierung per client_secret_basic, Scope openid und RS256 für ID-Tokens verwenden. Keine Passwortanmeldung am Client und keine implizite Anmeldung. Der Aussteller muss iss in der Rückrufantwort und einen Refresh-Token liefern. Die üblichen KIONOV-Anmeldefaktoren bleiben beim Aussteller. CORE- und SITE-Clients und deren Cookies sind für CDE nicht verwendbar.
3. **Serverzugriff freigeben.** Das Gateway braucht validiertes HTTPS zum gewählten Aussteller. Unter dessen /protocol/openid-connect werden auth, token, certs, token/introspect und revoke verwendet. Der Client muss eigene Access-Tokens prüfen und Refresh-Tokens widerrufen können. Das Ergebnis der Introspektion muss active, sub, iss, client_id und exp für denselben aktiven Benutzer und Client enthalten. Bei nicht erreichbarer oder negativer Prüfung wird die Sitzung beendet. Die tatsächliche Wirksamkeit zentraler Sperren hängt von der Introspektionsantwort des offiziellen Dienstes ab.
4. **Leitung festlegen.** CDE_LEAD_ID ist die 64-stellige kleingeschriebene Hexdarstellung des SHA-256-Werts über den exakten Aussteller, ein Nullbyte und das vom Aussteller bestätigte, stabile sub des CDE-Clients in UTF-8. Die Eingaben sind durch die autorisierte Verwaltung abzugleichen. Die Kennung kann aus dem Verzeichnis mit Node.js berechnet werden. Dazu KIONOV_ISSUER und KIONOV_SUB im geschützten Administrationskontext setzen.

```sh
node -e "const {KIONOV_ISSUER:i,KIONOV_SUB:s}=process.env;if(!i||!s)throw Error('Eingaben fehlen');console.log(require('node:crypto').createHash('sha256').update(i).update(Buffer.from([0])).update(s).digest('hex'))"
```

Die konfigurierte Leitung hat Zugriff auf alle Projekte dieser Instanz. Sie wird nie aus einer E-Mail-Adresse, einem Namen oder der ersten Anmeldung abgeleitet. Zur Änderung beide Dienste mit neuer Konfiguration neu erstellen. Die vorherige Identität im zentralen Dienst nach Bedarf sperren.

5. **Geheimnisse getrennt bereitstellen.** CDE_OIDC_FILE ist der absolute Host-Pfad zur Datei mit dem Clientgeheimnis (mindestens 32 Zeichen). CDE_GATE_FILE ist der absolute Host-Pfad zu einem davon unabhängigen, zufälligen 256-Bit-Wert als 64 kleine Hexzeichen. Beide Dateien außerhalb des Repositorys verwahren. Die Compose-Dienste lesen sie als UID 10001. Der Rust-Dienst erhält nur das interne Geheimnis. Weder Werte noch Anmeldecodes, Token, Callback-Parameter oder Cookies protokollieren. Vorhandene Zugangsprotokolle des vorgeschalteten Routers entsprechend konfigurieren.
6. **Starten und abnehmen.** Die passende [Compose-Variante](Online.md) verwenden. /health prüft die Erreichbarkeit des Anwendungsdienstes. Den Anmeldeweg mit dem offiziellen Stufenkonto, einer zweiten Person ohne Rolle, einem bekannten Projekt und dem Entzug eines laufenden Ordnerabgleichs separat prüfen. Die lokale Prüfung ersetzt diesen Schritt nicht.

## Persönliche Rollen

Die Person öffnet den KIONOV Login auf der CDE-Seite. Ohne Zuordnung sieht sie nur ihre eigene Kennung. Mit Projekten findet sie die Kennung unter **Mein Zugang**. Die Projektleitung gleicht die Kennung über einen bestätigten zweiten Weg ab, wählt den vorhandenen Eintrag unter **Projektrechte** und bestätigt **Mit Rolle verbinden**. Die Berechtigungen für Ordner und Zwecke bleiben gesonderte Entscheidungen. Nach der ersten Zuordnung erneut anmelden. Die gleiche Kennung kann in verschiedenen Projekten unterschiedliche Rollen haben. Pro Projekt darf sie nur einen Personeneintrag belegen.

Bei **Zugang und Rechte entziehen** entfernt CDE die Zuordnung, Ordnerrechte und Verteilerwahl und sperrt zugeordnete SITE-Übertragungen. Andere Rollen derselben Person in anderen Projekten bleiben bestehen. Die frühere Personenzuordnung bleibt in der Datenbank für die Rollenhistorie erhalten. Für einen Personalwechsel einen neuen Eintrag anlegen. Eine erneute Zuordnung derselben Person erzeugt einen neuen Berechtigungsstand. Die ursprüngliche Sitzung kann ihn nicht nutzen. Die Zugriffskontrolle prüft ihn innerhalb der jeweiligen Projekttransaktion. Geöffnete Browseransichten prüfen den Zugriff zusätzlich im Minutentakt, solange die Seite aktiv und verbunden ist.

Persönliche Bindungen und laufende Anmeldungen werden nicht aus einem JSON-Archiv wiederhergestellt. Das Archiv enthält die protokollierten Kennungen. Nach einer Wiederherstellung Rollen und Empfänger prüfen und ausdrücklich neu verbinden. Beim Wechsel vom Schlüsselbetrieb zum Online-Dienst werden bestehende Schlüssel nicht als KIONOV-Identität akzeptiert. Das gilt auch für die Leitung.

## Sync und Abmeldung

Unter **Mein Zugang** einen Sync-Code für das aktuelle Projekt erzeugen und im Windows-Starter eingeben. Der Code ist auf die Dateifunktionen dieses Projekts begrenzt. Er erlaubt keine Freigabe und keine Rollenverwaltung. Der Client bindet den lokalen Index an Server, Projekt, Person und Berechtigungsstand. Nach einer normalen Neuanmeldung ist derselbe Ordner mit einem neuen Code wieder nutzbar. Nach Entzug und späterer Wiedervergabe einen leeren Ordner verwenden. Lokale Änderungen aus dem bisherigen Ordner getrennt prüfen.

Jeder neue Code ersetzt den vorherigen für dieses Projekt in dieser Sitzung. **Sync beenden** sperrt diesen Code. Abmeldung beendet alle Codes dieser CDE-Sitzung und fordert beim Aussteller den Widerruf des Refresh-Tokens an. Andere KIONOV-Anwendungen werden dabei nicht abgemeldet. Die CDE-Sitzung dauert höchstens acht Stunden und endet spätestens bei fehlgeschlagener Bestätigung. Sie liegt ausschließlich im Arbeitsspeicher einer Gateway-Instanz. Ein Neustart beendet alle Sitzungen. Bei einem Verbindungsabbruch bleiben heruntergeladene Daten lokal verfügbar. Ein Entzug kann bereits kopierte Dateien nicht löschen.

## Lokale Prüfung

Für den isolierten Test im Verzeichnis anmeldung die fixierten Pakete mit `npm ci --ignore-scripts --no-audit --no-fund` installieren. `node test.mjs <Pfad-zur-gebauten-CDE>` benötigt Port 8971 auf Loopback. Der Test startet einen temporären Rust-Dienst, erzeugt flüchtige Signaturschlüssel und beantwortet die Ausstelleraufrufe ausschließlich im Testprozess. Es werden keine echten Konten angelegt oder externen Dienste geändert.
