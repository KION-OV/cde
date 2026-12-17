//! Lokaler Planlauf. Freigabestatus, Vorschlag und tatsächliche Zustellung bleiben getrennt.
use crate::{anzeige::*, design::*, plan::Plan};
use eframe::egui::*;
use serde::{Deserialize, Serialize};
const BLATT: [(&str, &str, &str, &str); 6] = [
    ("T-199", "Fundamentplan", "B", "B"),
    ("T-200", "Schalplan EG", "B", "B"),
    ("T-201", "Decke EG", "C", "B"),
    ("T-202", "Stützenplan", "A", "A"),
    ("T-203", "Unterzüge EG", "C", "C"),
    ("T-204", "Treppenlauf", "B", "B"),
];
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fach {
    wahl: usize,
    entwurf: bool,
    ausfuehrung: bool,
    kommentar: String,
}
impl Default for Fach {
    fn default() -> Self {
        Self {
            wahl: 2,
            entwurf: false,
            ausfuehrung: true,
            kommentar: String::new(),
        }
    }
}
impl Fach {
    pub fn gueltig(&self) -> bool {
        self.wahl < BLATT.len() && self.kommentar.chars().count() <= 1800
    }
    fn nutzung(&self) -> &'static str {
        if self.ausfuehrung {
            "Ausführung"
        } else {
            "Fachprüfung"
        }
    }
    fn revision(&self, i: usize) -> &'static str {
        if self.ausfuehrung {
            BLATT[i].3
        } else {
            BLATT[i].2
        }
    }
    pub fn fakten(&self) -> Vec<(&'static str, String)> {
        let (nr, titel, neu, gilt) = BLATT[self.wahl];
        vec![
            ("Plan", format!("{nr} · {titel}")),
            ("Eingang", neu.into()),
            ("Ausführung", gilt.into()),
            (
                "Vorschlag",
                if self.entwurf {
                    format!("{} · {}", self.nutzung(), self.revision(self.wahl))
                } else {
                    "Offen".into()
                },
            ),
        ]
    }
    pub fn vorschlag(&self) -> Self {
        Self {
            wahl: 2,
            entwurf: true,
            ..self.clone()
        }
    }
    pub fn empfehlung(&self) -> String {
        if self.ausfuehrung {
            "Bei T-201 ist C noch offen. Für die Baustelle nehme ich die gültige Revision B in den Entwurf auf. Alle sechs Blätter bleiben prüfbar.".into()
        } else {
            "T-201 C als Prüfexemplar für die Tragwerksplanung vorsehen. Der Ausführungsstand B bleibt unverändert.".into()
        }
    }
    pub fn zeigen(&mut self, ui: &mut Ui, _: &Plan) {
        werte(
            ui,
            &[
                ("Pläne", "6".to_owned()),
                ("Neuer Eingang", "1".into()),
                ("Zur Prüfung", "T-201 C".into()),
                ("Zustellung", "Offen".into()),
            ],
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("Zweck");
            let alt = self.ausfuehrung;
            ui.selectable_value(&mut self.ausfuehrung, true, "Ausführung");
            ui.selectable_value(&mut self.ausfuehrung, false, "Fachprüfung");
            if alt != self.ausfuehrung {
                self.entwurf = false;
            }
        });
        let rows: Vec<_> = BLATT
            .iter()
            .enumerate()
            .map(|(i, (nr, titel, neu, gilt))| {
                vec![
                    nr.to_string(),
                    titel.to_string(),
                    neu.to_string(),
                    gilt.to_string(),
                    if self.entwurf {
                        self.revision(i).into()
                    } else {
                        "–".into()
                    },
                ]
            })
            .collect();
        tafel(
            ui,
            &["Plan", "Blatt", "Eingang", "Freigabe", "Entwurf"],
            &rows,
            &mut self.wahl,
        );
        let (nr, titel, neu, gilt) = BLATT[self.wahl];
        ui.add_space(4.);
        ui.label(bold(format!("{nr}  ·  {titel}"), 16.));
        if neu != gilt {
            ui.colored_label(
                WARNUNG,
                "Eine neuere Revision wartet auf Prüfung. Die Freigabe zur Ausführung fehlt.",
            );
        } else {
            ui.colored_label(
                GUT,
                "Die eingegangene Revision stimmt mit dem Ausführungsstand überein.",
            );
        }
        if self.entwurf {
            ui.label(format!(
                "{} · Versandentwurf mit sechs Plänen · {}",
                self.nutzung(),
                if self.ausfuehrung {
                    "Bauleitung"
                } else {
                    "Tragwerksplanung"
                }
            ));
        }
        ui.add(
            TextEdit::singleline(&mut self.kommentar)
                .hint_text("Begleittext für das Paket")
                .desired_width(f32::INFINITY)
                .char_limit(1800),
        );
    }
}
pub fn pruefe(p: &Plan) -> String {
    format!("{} · {} mit {} Geschossen. Als neuen Eingang vormerken. Zweck, Rechte und Empfängerliste sind vor einer Freigabe zu prüfen.",p.name,p.bezug.revision,p.ebenen.len())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ausgabe_nur_nach_zweck() {
        let mut f = Fach::default();
        assert_eq!(f.vorschlag().revision(2), "B");
        f.ausfuehrung = false;
        assert_eq!(f.vorschlag().revision(2), "C");
        assert_eq!(BLATT[2].3, "B");
    }
}
