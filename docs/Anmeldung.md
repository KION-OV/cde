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
3. **Serverzugriff freigeben.** Das Gateway braucht validiertes HTTPS zum gewählten Aussteller. Unter dessen /protocol/openid-connect werden auth, token, certs, token/introspect und revoke verwendet. Der Client muss eigene Access-Tokens prüfen und Refresh-Tokens widerrufen können. Im produktiven Realm pro Client einen Audience Mapper für die eigene Client-ID im Access-Token konfigurieren. Sonst lehnt der Aussteller die Introspektion ab. Für die gemeinsame Installation mit VIEW gilt die [Betriebsanleitung](../betrieb/README.md). Das Ergebnis der Introspektion muss active, sub, iss, client_id und exp für denselben aktiven Benutzer und Client enthalten. Bei nicht erreichbarer oder negativer Prüfung wird die Sitzung beendet. Die tatsächliche Wirksamkeit zentraler Sperren hängt von der Introspektionsantwort des offiziellen Dienstes ab.
4. **Leitung festlegen.** CDE_LEAD_ID ist die 64-stellige kleingeschriebene Hexdarstellung des SHA-256-Werts über den exakten Aussteller, ein Nullbyte und das vom Aussteller bestätigte, stabile sub des CDE-Clients in UTF-8. Die Eingaben sind durch die autorisierte Verwaltung abzugleichen. Die Kennung kann aus dem Verzeichnis mit Node.js berechnet werden. Dazu KIONOV_ISSUER und KIONOV_SUB im geschützten Administrationskontext setzen.

```sh
node -e "const {KIONOV_ISSUER:i,KIONOV_SUB:s}=process.env;if(!i||!s)throw Error('Eingaben fehlen');console.log(require('node:crypto').createHash('sha256').update(i).update(Buffer.from([0])).update(s).digest('hex'))"
```

Die konfigurierte Leitung erhält das erste Büro. Der Dienst legt beim ersten Start eine feste Zuordnung der bisher ungeteilten Projekte mit dem Vermerk „Bestand“ an. Vor dem Upgrade den bisherigen Schlüssel beziehungsweise die bisherige KIONOV-Kennung und die SQLite-Sicherung prüfen. Projekt-IDs und Direktlinks bleiben erhalten. Spätere Änderungen der Erstkennung sperren den Start. Für einen Leitungswechsel ist eine gesonderte Migration nötig. Ein Konfigurationswechsel überträgt keine Projekte.

5. **Geheimnisse getrennt bereitstellen.** CDE_OIDC_FILE ist der absolute Host-Pfad zur Datei mit dem Clientgeheimnis (mindestens 32 Zeichen). CDE_GATE_FILE ist der absolute Host-Pfad zu einem davon unabhängigen, zufälligen 256-Bit-Wert als 64 kleine Hexzeichen. Beide Dateien außerhalb des Repositorys verwahren. Die Compose-Dienste lesen sie als UID 10001. Der Rust-Dienst erhält nur das interne Geheimnis. Weder Werte noch Anmeldecodes, Token, Callback-Parameter oder Cookies protokollieren. Vorhandene Zugangsprotokolle des vorgeschalteten Routers entsprechend konfigurieren.
6. **Starten und abnehmen.** Die passende [Compose-Variante](Online.md) verwenden. /health prüft die Erreichbarkeit des Anwendungsdienstes. Den Anmeldeweg mit dem offiziellen Stufenkonto, einer zweiten Person ohne Rolle, einem bekannten Projekt und dem Entzug eines laufenden Ordnerabgleichs separat prüfen. Die lokale Prüfung ersetzt diesen Schritt nicht.

## Persönliche Rollen

Die Person öffnet den KIONOV Login auf der CDE-Seite. Ohne Zuordnung sieht sie ihre Kennung und die persönlich adressierten Einladungen. Mit Projekten findet sie die Kennung unter **Mein Zugang**. Die Projektleitung gleicht die Kennung über einen bestätigten zweiten Weg ab, wählt den vorhandenen Eintrag unter **Projektrechte** und wählt **Im KIONOV-Konto einladen** oder nach gesonderter Prüfung **Direkt verbinden**. Die Berechtigungen für Ordner und Zwecke bleiben gesonderte Entscheidungen. Nach der ersten Zuordnung erneut anmelden. Die gleiche Kennung kann in verschiedenen Projekten unterschiedliche Rollen haben. Pro Projekt darf sie nur einen Personeneintrag belegen.

Bei **Zugang und Rechte entziehen** entfernt CDE die Zuordnung, Ordnerrechte und Verteilerwahl und sperrt zugeordnete SITE-Übertragungen. Andere Rollen derselben Person in anderen Projekten bleiben bestehen. Die frühere Personenzuordnung bleibt in der Datenbank für die Rollenhistorie erhalten. Für einen Personalwechsel einen neuen Eintrag anlegen. Eine erneute Zuordnung derselben Person erzeugt einen neuen Berechtigungsstand. Die ursprüngliche Sitzung kann ihn nicht nutzen. Die Zugriffskontrolle prüft ihn innerhalb der jeweiligen Projekttransaktion. Geöffnete Browseransichten prüfen den Zugriff zusätzlich im Minutentakt, solange die Seite aktiv und verbunden ist.

Persönliche Bindungen und laufende Anmeldungen werden nicht aus einem JSON-Archiv wiederhergestellt. Das Archiv enthält die protokollierten Kennungen. Nach einer Wiederherstellung Rollen und Empfänger prüfen und ausdrücklich neu verbinden. Beim Wechsel vom Schlüsselbetrieb zum Online-Dienst werden bestehende Schlüssel nicht als KIONOV-Identität akzeptiert. Das gilt auch für die Leitung.

## Einladungen und Rollenwechsel

Die Einladung gilt für eine persönliche Kennung, eine Projektrolle und 1 bis 30 Tage. Der Dienst zeigt sie im persönlichen Postfach an. Er versendet keine E-Mail. Die Leitung kann sie ersetzen oder zurückziehen. Bei **Annehmen** prüft der Dienst Identität, Frist und Rollenbelegung in derselben Transaktion. Erst eine neue Anmeldung lädt die Zuordnung. **Ablehnen** beendet die Einladung. **Projekt verlassen** entzieht auch die eigenen Rechte. Im Projektverlauf bleiben die Entscheidungen erhalten.

## Büros und Projekte

Über **Mein Zugang** oder nach der ersten Anmeldung kann jede authentifizierte Person genau ein eigenes Büro eröffnen. Die KIONOV-Kennung bestimmt die Leitung. Der frei gewählte Name ist kein Identitätsnachweis. Die Nummer unterscheidet gleichnamige Büros. Lokal erstellt die Erstleitung unter **Mein Büro und Projekte** weitere Büros und erhält einmalig einen eigenen zufälligen Leitungsschlüssel für die Übergabe. Wer diesen Schlüssel besitzt, kann das betreffende Büro leiten.

Die Leitung sieht alle Projekte ihres Büros. In anderen Büros gilt nur die persönliche Projektrolle nach Einladung oder direkter Zuordnung. **Mein Büro und Projekte** legt Projekte und Archivkopien im eigenen Büro an, auch während der Arbeit in einem fremden Projekt. Kopien übernehmen weder Zugänge noch aktive SITE-Übertragungen. Projektverantwortung benennt einen internen Ansprechpartner und verleiht keine zusätzlichen Rechte. Bei Entzug übernimmt wieder die Leitung.

**Büroübersicht aktualisieren** zeigt und exportiert einen Datenstand mit Projektversionen und Herkunft. Je Soll-Lieferung zählt der aktuell gültige Stand pro Zweck einmal. Jeder Empfänger je Paket zählt einmal ab Paketanlage. Erst die ausdrückliche Bestätigung schließt den Vorgang ab. Ausstehende Bereitstellungen zählen damit zu den offenen Vorgängen.

Die Trennung erfolgt im Projektdienst innerhalb derselben Datenbank. Betreiber mit eigenständiger Infrastruktur oder getrennten Sicherungen benötigen eigene Installationen. Der [lokale Büroabgleich](Betrieb.md) verarbeitet ausdrücklich bestätigte CORE-Zuordnungen.

Innerhalb einer Installation je Person und Firma einen namentlichen Eintrag verwenden. Bei einem Rollenwechsel zuerst den alten Zugang entziehen und dann einen neuen Eintrag mit der neuen Rolle anlegen. So bleibt der frühere Eintrag mit allen Lieferungen und Prüfungen erhalten. Eine eigene unter derselben KIONOV-Kennung gelieferte Revision kann auch nach Rollenwechsel nicht freigegeben werden. Für den Entzug einzelner Ordnerrechte die Häkchen entfernen und speichern. Die alte Sitzung verliert den Projektzugriff, nach Neuanmeldung gelten die verbleibenden Rechte mit neuem Sync-Ordner.

## VIEW online

CDE_VIEW_ORIGIN am Gateway auf den exakten, vertrauenswürdigen HTTPS-Ursprung von VIEW ohne abschließenden Schrägstrich setzen. Bei leerem Wert bleibt die Kopplung aus. Für den vorgesehenen Produktionsbetrieb sind die Ursprünge https://cde.kionov.com und https://view.kionov.com. Erst aktivieren, wenn VIEW und die HTTPS-Routen eingerichtet sind.

Im CDE-Arbeitsplatz Projekt und Zweck wählen. **Mein Zugang → In VIEW öffnen** öffnet die konfigurierte Adresse mit dem Fragment #cde. Die Fenster müssen für die Übergabe miteinander kommunizieren dürfen. Der [Browser-Adapter](../Werkzeuge/view-client.mjs) ist zur lokalen Einbindung in VIEW vorgesehen. Für die Verwendung in VIEW die CDE-Adresse in der eigenen connect-src-Richtlinie erlauben und beide Origins aus der eigenen gesicherten Konfiguration lesen. Beim Sperren auch die Darstellung, temporäre Daten und Objekt-URLs entfernen.

```js
const session = await connectView({cdeOrigin, viewOrigin, onLock: clearViewer})
const register = await session.register()
const sheet = register.blaetter.find(b => b.id === selectedId)
if (sheet) {
  const rev = sheet.rev.find(v => v.id === sheet.gilt)
  const original = await session.original(rev.id, rev.hash)
  // original.bytes ist ein geprüftes Uint8Array
}
// Beim Abmelden oder Schließen session.lock() aufrufen.
```

VIEW meldet kionov.view.ready/1 über postMessage. Nur bei passendem Fenster und Ursprung erteilt CDE kionov.cde.read/1 mit id, z, until in Unix-Sekunden und dem persönlichen Kurzzeitzugang. Es gibt keine Zugangsdaten im Link. Der Zugriff endet nach höchstens 15 Minuten, bei **VIEW trennen**, neuer Erteilung, Abmeldung oder Entzug. VIEW verwendet POST /api mit Bearer, ohne Cookies. Zulässig sind liste, sicht und datei. Nur aktuell für den gewählten Zweck freigegebene, lesbare Originale mit PLAN-Bezug sind erreichbar. Für externe Rollen ist auch die Bereitstellung erforderlich. Das Öffnen bestätigt keinen Empfang. Der Adapter prüft nach 30 Sekunden erneut und sperrt bei fehlender Verbindung oder zurückgezogener Freigabe. Bereits separat gespeicherte Dateien kann CDE nicht zurückholen.

## Sync und Abmeldung

Unter **Mein Zugang** einen Sync-Code für das aktuelle Projekt erzeugen und im Windows-Starter eingeben. Der Code ist auf die Dateifunktionen dieses Projekts begrenzt. Er erlaubt keine Freigabe und keine Rollenverwaltung. Der Client bindet den lokalen Index an Server, Projekt, Person und Berechtigungsstand. Nach einer normalen Neuanmeldung ist derselbe Ordner mit einem neuen Code wieder nutzbar. Nach Entzug und späterer Wiedervergabe einen leeren Ordner verwenden. Lokale Änderungen aus dem bisherigen Ordner getrennt prüfen.

Jeder neue Code ersetzt den vorherigen für dieses Projekt in dieser Sitzung. **Sync beenden** sperrt diesen Code. Abmeldung beendet alle Codes dieser CDE-Sitzung und fordert beim Aussteller den Widerruf des Refresh-Tokens an. Andere KIONOV-Anwendungen werden dabei nicht abgemeldet. Die CDE-Sitzung dauert höchstens acht Stunden und endet spätestens bei fehlgeschlagener Bestätigung. Sie liegt ausschließlich im Arbeitsspeicher einer Gateway-Instanz. Ein Neustart beendet alle Sitzungen. Bei einem Verbindungsabbruch bleiben heruntergeladene Daten lokal verfügbar. Ein Entzug kann bereits kopierte Dateien nicht löschen.

## Lokale Prüfung

Für den isolierten Test im Verzeichnis anmeldung die fixierten Pakete mit `npm ci --ignore-scripts --no-audit --no-fund` installieren. `node test.mjs <Pfad-zur-gebauten-CDE>` benötigt Port 8971 auf Loopback. Der Test startet einen temporären Rust-Dienst, erzeugt flüchtige Signaturschlüssel und beantwortet die Ausstelleraufrufe ausschließlich im Testprozess. Es werden keine echten Konten angelegt oder externen Dienste geändert.
