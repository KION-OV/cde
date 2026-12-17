# Arbeitspakete für KIONOV.cde

Die folgenden Pakete beschreiben den geplanten Ausbau. Ein Paket bleibt offen, bis sein Abnahmekriterium an der integrierten Anwendung geprüft wurde.

## Zuerst umsetzen

Das Register mit unveränderlichen Revisionen, getrennten Projektrollen und einer externen Prüfsicht verbinden. Einen Direktlink ohne Zugriffsrecht und zwei Dateien mit gleichem Revisionsbuchstaben testen.

## CDE-01 · Lieferliste und Projektrechte

Rollenmatrix für Firmen, Ordner und Zwecke anlegen. T-201 als Soll-Lieferung erfassen. Dateihash und Planrevision getrennt führen.

**Abnahme**

Ein externes Büro ohne Recht findet T-201 weder über Suche noch über einen direkten Dateilink. Zwei Dateien mit abweichendem Hash unter demselben Revisionsbuchstaben lösen einen Konflikt aus.

**Datenbezug**

PLAN · drawingRegister

## CDE-02 · Planprüfung und Freigabe

PDF-Seite und normierte Koordinate am Kommentar speichern. Die gültige Revision je Zweck in einer Transaktion umstellen.

**Abnahme**

Beim Eingang von C gilt B weiter. Nach Freigabe von C führt der QR-Code von B zur Warnung. Der alte Kommentar verweist weiterhin auf B.

**Datenbezug**

PLAN · drawingRegister

## CDE-03 · Astra und Verteiler

Sechs Pläne aus dem Register mit Empfängern, Ständen und Freigaben abgleichen. Eine Vorschau mit Sperrgründen speichern.

**Abnahme**

Fünf Revisionen sind verwendbar, T-201 C bleibt gesperrt. Kein Versandereignis entsteht. Eine während der Vorschau entzogene Berechtigung blockiert die Ausgabe.

**Datenbezug**

PLAN · drawingRegister

## CDE-04 · Nachvollziehbare Zustellung

Freigegebenes Manifest unveränderbar sichern. Versandversuche, Bereitstellung, Abruf und Bestätigung separat schreiben.

**Abnahme**

Doppeltes Bestätigen erzeugt nur ein Paket. Ein bereitgestelltes Paket ohne Abruf zeigt keinen Empfang. Ein Offline-Gerät zeigt den letzten Prüfzeitpunkt.

**Datenbezug**

PLAN · drawingRegister

## CDE-05 · Projektabschluss

Dateien, Planregister, Entscheidungen und Prüfsummen in ein Archiv exportieren. Wiederherstellung in getrennter Testumgebung durchführen.

**Abnahme**

Ein unabhängiger Import findet alle sechs Originale über ihre Prüfsummen und rekonstruiert den gültigen Stand für den gewählten Zweck.

**Datenbezug**

PLAN · drawingRegister
