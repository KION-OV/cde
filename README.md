# KIONOV.cde

[PLAN-Modell in 3D öffnen, schneiden und messen](docs/Ansicht3D.md)

**Gemeinsamer Projektraum** · Entwicklungsstand 0.1.0

[Online-Zugriff für VIEW](docs/Anmeldung.md#view-online) · [KIONOV-Anmeldung](docs/Anmeldung.md) · [Online bereitstellen und lokale Ordner synchronisieren](docs/Online.md) · [SITE-Übertragung und Entzug](docs/SITE.md)

Der [Projektdienst](docs/Projektdienst.md) verwaltet mehrere Projekte mit persönlichen Zugängen, unveränderlichen Revisionen, Freigaben je Zweck und Empfängerpostfächern. Er enthält einen Browser-Arbeitsplatz und einen optionalen Anschluss an ein lokales Sprachmodell. Online über das KIONOV-Anmelde-Gateway betreiben. Der lokale Start über `--serve` ohne CDE_HOSTED verwendet einen Leitungsschlüssel.

Der [Einzelplatz](docs/Planlauf.md) öffnet sich ohne Server. Er verwendet eigene JSON-Archive und eine lokale Rollenansicht. Die beiden Speicher sind getrennt.

[Arbeitsablauf](#ausprobieren) · [Produktziel](docs/Produkt.md) · [Websitetext](docs/Website.md) · [Arbeitspakete](docs/Arbeitspakete.md) · [Design](docs/Design.md) · [PLAN und Astra](docs/Anbindung.md)

![Laufende Windows-Anwendung KIONOV.cde mit dem synthetischen Teststand](docs/Arbeitsplatz.png)

## Starten

Benötigt werden ein aktuelles stabiles Rust mit Cargo, ein C-Compiler für das mitgelieferte SQLite und eine grafische Umgebung mit OpenGL. Unter Windows ist eine vollständige MSVC- oder GNU-Werkzeugkette möglich. Unter Linux sind die Entwicklungsdateien der verwendeten X11- oder Wayland-Umgebung nötig.

```sh
git clone https://github.com/KION-OV/cde.git
cd cde
cargo run --locked
```

Der erste Build kann Pakete von crates.io laden. Mit vorhandenem Cargo-Cache lässt sich `--offline` ergänzen. Das Programm startet direkt mit Beispieldaten. Ein weiterer Checkout, ein Server und ein API-Schlüssel sind für diesen Stand entbehrlich.

## Ausprobieren

Im Beispiel T-201 wählen und mit Astra den Verteiler vorbereiten. Fünf Blätter sind verwendbar. Für das sechste Blatt fehlt die Freigabe von C. B gilt weiter. Wer B bewusst aufnehmen möchte, wählt es im Verteiler aus und lässt Astra erneut prüfen.

**Entwicklungsgrenze**

Der Einzelplatz simuliert Projektrollen auf einem vertrauenswürdigen Rechner. Lokale Entscheidungen und manuell erfasste Empfangsschritte sind keine rechtswirksame Freigabe oder unabhängige Zustellbelege. Für getrennte Zugänge, Paketabruf und eine optionale KI-Anbindung den Projektdienst verwenden. Keine automatische Publikation und kein E-Mail-Versand. Das Arbeitsplatzbild zeigt die vorherige Version.

## Mit einem PLAN-Projekt arbeiten

Ziehe eine .kplan-Datei im Format 2 ins Fenster oder öffne sie über **Strg+O**. Beim Projektwechsel wird der gespeicherte Modellstand geprüft. In der Objektliste kannst du nach Art oder Kennung filtern, im Grundriss das Geschoss wechseln, zoomen und Bauteile auswählen. Unter **Projektstand** findest du „Register des eingelesenen Stands“. Ein Klick auf den Geschossnamen öffnet die entsprechende Ebene.

- **Strg+K** sucht Bereiche und Bauteile. Pfeiltasten wechseln den Treffer. Eingabe öffnet ihn, Esc führt zurück.
- **Strg+S** schreibt den Entwurf in eine neue JSON-Datei. Ein bestehender Dateiname wird abgewiesen. Zum Wiederöffnen zuerst denselben PLAN-Stand laden.
- **Strg+Z** und **Strg+Y** nehmen Änderungen zurück oder wiederholen sie. Im Textfeld gilt die lokale Textbearbeitung.
- **F1** öffnet die Hilfe. Bei schmalem Fenster liegen Auswahl und Astra unter **Details**.

Beispieldaten und reale Projekte bleiben getrennt. Der Import erschließt die gespeicherten Zeichenobjekte. Er liefert noch keine vollständige semantische Übergabe zwischen den Programmen.

## Entwickeln und prüfen

```sh
cargo fmt --all -- --check
cargo test --locked
cargo build --locked
cargo run --locked -- --check
cargo run --locked -- --check "Projekt.kplan"
cargo run --locked -- --capture Sichtprobe.png --size 1440x900
cargo run --locked -- --grat
```

`--check` gibt lokal eine JSON-Zusammenfassung aus. Bei echten Projekten kann sie Projektangaben enthalten. Für Screenshots einen freien Dateinamen wählen. `--grat` zeigt den App-Rahmen ohne zweite Wortmarke. Eine Integration in die Systemleiste wird dadurch nicht simuliert.

[Koordination](docs/Koordination.md) · [Übergabeformat](docs/plan-handoff-v1.schema.json) · [Lokaler Planlauf](docs/Planlauf.md)

Die [Entwicklungsanleitung](docs/Entwicklung.md) beschreibt die Codebereiche, den optionalen Windows-Build und die Testdaten. [Design.html](docs/Design.html) nach dem Klonen direkt im Browser öffnen. Die Galerie enthält den laufenden Arbeitsplatz und 6 Entwurfsansichten. Die Anzeige auf GitHub funktioniert über [Design.md](docs/Design.md).

## Lizenz

Für den [Quellcode von KIONOV.cde](https://github.com/KION-OV/cde) gilt die [GNU Affero General Public License](LICENSE) ausschließlich in Version 3 (`AGPL-3.0-only`). Die [gemeinsame 3D-Engine](https://github.com/KION-OV/ansicht3d) verwendet [dieselbe Lizenz](module/ansicht3d/LICENSE).

Für die mitgelieferten Schriften [Inter](assets/Inter-Lizenz.txt) und [Montserrat](assets/Montserrat-Lizenz.txt) sowie die [Lucide-Symbole](assets/Lucide-Lizenz.txt) gelten die jeweils verlinkten Lizenzen. Weitere Abhängigkeiten behalten ihre eigenen Lizenzen.
