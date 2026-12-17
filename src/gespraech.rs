//! Flüchtiger Verlauf. Nur der bestätigte Formularentwurf gehört zum Projekt.
use crate::{dienst, fach::Fach, register::ZWECK};
use eframe::egui;
use serde_json::{json, Value};
use std::sync::mpsc::{self, Receiver};

#[derive(Default)]
pub struct Dialog {
    text: String,
    verlauf: Vec<Value>,
    scope: Option<(usize, usize, usize)>,
    lauf: Option<Receiver<Result<Value, String>>>,
    vorschlag: Option<Value>,
    fehler: String,
    stand: Option<Fach>,
}
impl Dialog {
    pub fn zeigen(&mut self, ui: &mut egui::Ui, f: &mut Fach) -> bool {
        let scope = (f.a, f.z, f.r.rechte_version);
        if self.scope != Some(scope) {
            *self = Self {
                scope: Some(scope),
                ..Default::default()
            };
        }
        if f.ist_extern() {
            return false;
        }
        let Ok(model) = std::env::var("CDE_AI_MODEL") else {
            return false;
        };
        if model.trim().is_empty() {
            return false;
        }
        ui.separator();
        ui.label(format!("Lokale KI · {model}"));
        if let Some(result) = self.lauf.as_ref().and_then(|r| r.try_recv().ok()) {
            self.lauf = None;
            if self.stand.as_ref() != Some(f) {
                self.fehler = "Auswahl oder Register geändert. Bitte neu fragen.".into()
            } else {
                match result {
                    Err(e) => self.fehler = e,
                    Ok(v) => {
                        self.verlauf.push(json!({"frage":self.text,"antwort":v}));
                        if self.verlauf.len() > 4 {
                            self.verlauf.remove(0);
                        }
                        self.text.clear();
                        self.vorschlag = Some(v)
                    }
                }
            }
        }
        for item in &self.verlauf {
            ui.label(format!(
                "Du · {}",
                item["frage"].as_str().unwrap_or_default()
            ));
            ui.label(format!(
                "Astra · {}",
                item["antwort"]["text"].as_str().unwrap_or_default()
            ));
        }
        if !self.fehler.is_empty() {
            ui.label(&self.fehler);
        }
        let mut apply = false;
        if let Some(v) = &self.vorschlag {
            ui.label(v["begruendung"].as_str().unwrap_or_default());
            for k in ["plaene", "an", "offen", "felder"] {
                for field in v[k].as_array().into_iter().flatten() {
                    if let Some(t) = field.as_str().filter(|s| !s.is_empty()) {
                        ui.label(t);
                    }
                }
            }
            if matches!(
                v["aktion"].as_str(),
                Some("verteiler" | "lieferung" | "kommentar")
            ) {
                apply = ui
                    .add_enabled(
                        self.stand.as_ref() == Some(f),
                        egui::Button::new("In Eingabe übernehmen"),
                    )
                    .clicked();
            }
        }
        if apply {
            if let Some(v) = self.vorschlag.take() {
                return f.formular(&v);
            }
        }
        if self.lauf.is_some() {
            ui.spinner();
        } else {
            ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .desired_rows(2)
                    .hint_text("Frage, Antwort oder Korrektur"),
            );
            if ui
                .add_enabled(
                    !self.text.trim().is_empty(),
                    egui::Button::new("Astra fragen"),
                )
                .clicked()
            {
                self.vorschlag = None;
                self.fehler.clear();
                self.stand = Some(f.clone());
                let (tx, rx) = mpsc::channel();
                self.lauf = Some(rx);
                let f = f.clone();
                let text = self.text.clone();
                let dialog = json!(self.verlauf);
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let r = &f.r;
                    let a = f.a;
                    let z = f.z;
                    let i = f.i;
                    let j = f.id().unwrap_or(usize::MAX);
                    let blatt=f.suche("").into_iter().map(|(k,_)|{
                        let b=&r.plan[k];
                        json!({"id":k,"nr":b.nr,"titel":b.titel,"von":b.von,"termin":b.termin,"ordner":b.ordner,"gilt":b.gilt[z],
                        "rev":r.rev.iter().enumerate().filter(|(n,t)|t.blatt==k&&r.sichtbar(a,*n,z)).map(|(id,t)|json!({"id":id,"label":t.label})).collect::<Vec<_>>()})
                    }).collect::<Vec<_>>();
                    let mut sicht = json!({"rolle":r.firmen[a].rolle,"zweck":ZWECK[z],"blaetter":blatt,"auswahl":blatt.iter().find(|b|b["id"]==i),"revision":r.rev.get(j).map(|t|&t.label)});
                    if f.admin() {
                        sicht["firmen"] = json!(r.firmen)
                    }
                    let result = dienst::astra(sicht, &text, &dialog)
                        .and_then(|v| dienst::entwurf_pruefen(r, a, z, i, j, &v, |_| Ok(true)));
                    let _ = tx.send(result);
                    ctx.request_repaint();
                });
            }
        }
        if ui.button("Gespräch verwerfen").clicked() {
            *self = Default::default()
        }
        false
    }
}
