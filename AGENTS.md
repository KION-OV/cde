# Arbeiten an KIONOV.cde

Dieses Repository enthält die eigenständige Rust-Anwendung für Gemeinsamer Projektraum. Schreibe in natürlicher, moderner Sprache. Berücksichtige den [App-Standard](KIONOV-Design/Standard.md) und die [Produktanforderungen](docs/Produkt.md). Prüfe vor dem Ändern den aktuellen Branch und die lokalen Änderungen. Erhalte fremde Arbeit.

## Fachlicher Rahmen

- KIONOV.plan liefert die Modellgrundlage. Öffne .kplan nur lesend. Binde den lokalen Entwurf an Modul, Projekt, Revision und Prüfwert. Gib Änderungen als nachvollziehbaren Vorschlag zurück.
- Trenne echte Quelldaten, Testdaten und Prognosen. Stelle eine fehlende Fachangabe als offen dar. Verwende dafür keinen stillen Beispielwert.
- Der KI-Agent zeigt den betroffenen Bereich, die Annahmen und die geplante Änderung. Die Person kann den Vorschlag ändern, übernehmen und zurücknehmen. Eine Freigabe, Publikation oder Nachricht erfordert immer eine eigene autorisierte Handlung.
- Die gezeigte Oberfläche läuft lokal. Ein Mehrbenutzerdienst, Freigaben, Zustellprotokoll und externe Zugänge gehören zum Ausbau.

## Entwicklung und Prüfung

- Baue aus diesem Verzeichnis mit dem eingecheckten Cargo.lock. Halte den Stand ohne benachbarte Repositories startfähig. Vermeide lokale Pfade und private Laufzeitabhängigkeiten.
- Teste die Fachlogik und den tatsächlichen Einstieg. Prüfe mindestens `cargo fmt --all -- --check`, `cargo test --locked` und `cargo build --locked`. Die Anleitung enthält eine Sichtprobe für KIONOV.cde.
- Bei Änderungen an der Oberfläche auch 1440 × 900, 1280 × 720, 720 × 620, Suche, Tastatur, Abbruch, Auswahl und den Umgang mit ungesicherten Änderungen prüfen. Getestete Plattformen und offene Punkte im Ergebnis unterscheiden.
- Halte Code, Tests und Dokumentation zusammen. Prüfe vor dem Commit die vorgemerkten Dateien. Entwickle auf Basis von `KION-OV/cde`. Prüfe vor dem Push die Lese- und Schreibziele. Gleiche freigegebene Änderungen nach dem Push mit dem öffentlichen Zweig auf GitHub ab. Keine Zugangsdaten, echten Projektdateien, Datenbankkopien, lokalen Builds oder Sicherungen einchecken.
