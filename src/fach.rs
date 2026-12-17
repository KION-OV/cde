//! Lokaler Planlauf. Das Rechteprofil simuliert die Projektrolle, keine Anmeldung.
use crate::{anzeige::*, design::*, plan::Plan, register::*};
use eframe::egui::*;
use serde::{Deserialize, Serialize};
use std::path::Path;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct Fach {
    pub r: Register,
    pub demo: bool,
    pub a: usize,
    pub z: usize,
    pub i: usize,
    pub tab: usize,
    pub v: Option<Vorschau>,
    auftrag: String,
    kplan: String,
    bindung: Option<serde_json::Value>,
    bezug: String,
    text: String,
    suche: String,
    link: String,
    info: String,
    neu: [String; 5],
    firma: String,
    rolle: usize,
    label: String,
    pfad: String,
    ziel: String,
    seite: u32,
    ort: [f32; 2],
    grund: String,
    rev: Option<usize>,
    zuletzt: Option<u64>,
    offline: bool,
}
fn schreiben(path: &str, b: &[u8]) -> Result<String, String> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(b)
        .and_then(|_| f.sync_all())
        .map_err(|e| e.to_string())?;
    drop(f);
    if std::fs::read(path).map_err(|e| e.to_string())? != b {
        return Err("Wiederlesen fehlgeschlagen".into());
    }
    Ok("Neue Datei geschrieben und geprüft.".into())
}
impl Fach {
    pub fn neu(demo: bool) -> Self {
        Self {
            r: Register::neu(demo),
            demo,
            i: if demo { 2 } else { 0 },
            seite: 1,
            ort: [0.5; 2],
            ..Default::default()
        }
    }
    pub fn gueltig(&self) -> bool {
        self.a < self.r.firmen.len()
            && self.i < self.r.plan.len().max(1)
            && self.z < 2
            && self.rolle < 6
            && self.r.pruefen()
            && self.v.as_ref().is_none_or(|v| self.r.valide(v))
    }
    pub fn fest(&self, alt: &Self) -> bool {
        self.r.rev.len() != alt.r.rev.len()
            || self.r.log.len() != alt.r.log.len()
            || self.r.pakete.len() != alt.r.pakete.len()
            || self.r.ereignisse.len() != alt.r.ereignisse.len()
            || self.r.rechte_version != alt.r.rechte_version
            || self.r.notizen.len() != alt.r.notizen.len()
            || self.a != alt.a
    }
    pub fn admin(&self) -> bool {
        self.a == 0
    }
    pub fn ist_extern(&self) -> bool {
        self.r.firmen[self.a].rolle >= 4
    }
    fn lesen(&self, i: usize) -> bool {
        self.r.recht(self.a, i, self.z)
            && (!self.ist_extern() || self.r.plan[i].gilt[self.z].is_some())
    }
    pub fn suche(&self, q: &str) -> Vec<(usize, String)> {
        self.r
            .plan
            .iter()
            .enumerate()
            .filter(|(i, _)| self.lesen(*i))
            .filter_map(|(i, p)| {
                let t = format!("{} · {}", p.nr, p.titel);
                t.to_lowercase()
                    .contains(&q.to_lowercase())
                    .then_some((i, t))
            })
            .collect()
    }
    pub fn waehlen(&mut self, i: usize) {
        if self.lesen(i) {
            self.i = i;
            self.rev = None;
            self.grund.clear();
            self.tab = 0;
            self.suche.clear()
        }
    }
    pub fn formular(&mut self, v: &serde_json::Value) -> bool {
        match v["aktion"].as_str() {
            Some("verteiler") if self.admin() => {
                for (i, b) in self.r.plan.iter_mut().enumerate() {
                    b.dabei = v["blaetter"]
                        .as_array()
                        .is_some_and(|x| x.iter().any(|id| id == i));
                    b.ersatz = false;
                }
                for (i, f) in self.r.firmen.iter_mut().enumerate() {
                    f.empfang = v["firmen"]
                        .as_array()
                        .is_some_and(|x| x.iter().any(|id| id == i));
                }
                self.text = v["text"].as_str().unwrap_or_default().into();
                self.tab = 3;
                self.v = None;
            }
            Some("lieferung") if self.admin() => {
                let Ok(felder) = serde_json::from_value(v["felder"].clone()) else {
                    return false;
                };
                self.neu = felder;
                self.tab = 0;
                self.info = "Soll-Lieferung anlegen öffnen und prüfen.".into();
            }
            Some("kommentar") if !self.ist_extern() && self.id().is_some_and(|j| v["j"] == j) => {
                self.grund = v["text"].as_str().unwrap_or_default().into();
                self.tab = 1;
            }
            _ => return false,
        }
        true
    }
    pub(crate) fn id(&self) -> Option<usize> {
        if !self.lesen(self.i) {
            return None;
        }
        self.rev
            .filter(|&j| self.r.sichtbar(self.a, j, self.z) && self.r.rev[j].blatt == self.i)
            .or_else(|| {
                if self.ist_extern() {
                    self.r.plan[self.i].gilt[self.z]
                } else {
                    self.r.neueste(self.i)
                }
            })
    }
    fn name(&self, id: Option<usize>) -> String {
        id.map(|j| self.r.rev[j].label.clone())
            .unwrap_or("Offen".into())
    }
    pub fn fakten(&self) -> Vec<(&'static str, String)> {
        let mut t = vec![("Zweck", ZWECK[self.z].into())];
        if self.lesen(self.i) {
            let p = &self.r.plan[self.i];
            t.extend([
                ("Plan", p.nr.clone()),
                ("Auswahl", self.name(self.id())),
                ("Gültig", self.name(p.gilt[self.z])),
            ])
        }
        t
    }
    pub fn vorschlag(&self) -> Self {
        let mut f = self.clone();
        if self.admin() {
            f.v = Some(self.r.entwurf(self.z, &self.text));
            f.tab = 3
        }
        f
    }
    pub fn empfehlung(&self) -> String {
        if !self.admin() {
            return "Nur die Projektleitung kann einen Verteiler erstellen. Sichtbar sind die für diese Rolle erlaubten Pläne.".into();
        }
        let v = self.r.entwurf(self.z, &self.text);
        format!(
            "{} · {} Pläne für {} Empfänger verwendbar. {} Keine automatische Ausgabe.",
            ZWECK[self.z],
            v.erlaubt.len(),
            v.firmen.len(),
            if v.offen.is_empty() {
                "Auswahl vor der Ausgabe prüfen.".into()
            } else {
                v.offen.join(" · ")
            }
        )
    }
    fn link_fuer(&self, p: &Plan, id: usize) -> String {
        let r = &self.r.rev[id];
        let h = hash(
            &serde_json::to_vec(&(&p.bezug, &self.r.plan[r.blatt].nr, &r.label, &r.digest))
                .unwrap(),
        );
        format!("cde:{}/{}", self.z, &h[7..39])
    }
    fn prueflink(&mut self, p: &Plan) -> Result<String, String> {
        if self.offline {
            return Err(format!(
                "Offline · letzte Prüfung (Unixzeit) {}. Gültigkeit offen.",
                self.zuletzt
                    .map(|t| t.to_string())
                    .unwrap_or("unbekannt".into())
            ));
        }
        let id = (0..self.r.rev.len())
            .find(|&j| {
                self.r.recht(self.a, self.r.rev[j].blatt, self.z)
                    && self.link_fuer(p, j) == self.link.trim()
            })
            .ok_or("Kein Zugriff oder unbekannter Link")?;
        let i = self.r.rev[id].blatt;
        self.zuletzt = Some(jetzt());
        if self.r.plan[i].gilt[self.z] != Some(id) {
            return Err(format!(
                "Nicht verwenden! Für {} gilt derzeit {}.",
                ZWECK[self.z],
                self.name(self.r.plan[i].gilt[self.z])
            ));
        }
        self.waehlen(i);
        self.rev = Some(id);
        Ok(format!(
            "{} {} · gültig für {}",
            self.r.plan[i].nr,
            self.name(Some(id)),
            ZWECK[self.z]
        ))
    }
    fn aktuell(&self, p: &Plan) -> Result<serde_json::Value, String> {
        let datei = Plan::oeffnen(
            Path::new(&self.kplan),
            &std::sync::atomic::AtomicBool::new(false),
        )?;
        if datei.bezug != p.bezug {
            return Err("PLAN-Quelle geändert. Stand neu öffnen.".into());
        }
        let b = &p.bezug;
        let q = crate::planauftrag::auftrag("cde", &b.projekt_id, &b.revision, &b.digest)?;
        for t in q["focus"].as_array().ok_or("Fokus fehlt")? {
            if p.teile.iter().filter(|o| t == o.token.as_str()).count()
                + self.r.plan.iter().filter(|o| t == o.nr.as_str()).count()
                != 1
            {
                return Err(format!("Fokus {t} fehlt oder ist mehrdeutig"));
            }
        }
        Ok(q)
    }
    fn uebergabe(&self, p: &Plan) -> Result<Vec<u8>, String> {
        if !self.admin() || p.bezug.beispiel != self.demo {
            return Err("PLAN-Modellkennung und bestätigter Snapshot fehlen.".into());
        }
        let v = self.v.as_ref().ok_or("Vorschau fehlt")?;
        if *v != self.r.entwurf(self.z, &self.text) {
            return Err("Vorschau veraltet".into());
        }
        let data: serde_json::Value =
            serde_json::from_str(include_str!("../beispiele/uebergabe.json")).unwrap();
        let q = if self.demo {
            let q = data["request"].clone();
            if q["revisionId"] != p.bezug.revision
                || q["projectId"] != p.bezug.projekt_id
                || q["snapshotHash"] != p.bezug.digest
            {
                return Err("PLAN-Stand weicht ab".into());
            }
            q
        } else if let Some(bound) = &self.bindung {
            let current = self.aktuell(p)?;
            if &current != bound {
                return Err("PLAN-Auftrag geändert".into());
            }
            current
        } else {
            crate::site::auftrag(p, &self.r, &self.auftrag, &self.bezug)?
        };
        let mut result = serde_json::json!({"type":"delivery.draft","baseRevision":q["revisionId"],"undoRef":q["operationId"],"automaticApproval":false,"automaticPublication":false});
        result["payload"] = serde_json::json!({"fixtureOnly":self.demo,"source":p.bezug,"draft":v,"drawings":self.r.plan,"comments":self.r.notizen,"revisions":self.r.rev.iter().enumerate().map(|(id,r)|serde_json::json!({"id":id,"drawing":self.r.plan[r.blatt].nr,"label":r.label,"fileHash":r.digest,"link":self.link_fuer(p,id)})).collect::<Vec<_>>(),"recipients":self.r.firmen.iter().map(|f|&f.name).collect::<Vec<_>>()});
        if !self.demo && self.bindung.is_some() {
            let exchange =
                crate::planauftrag::rueckgabe(&q, &p.bezug.digest, result["payload"].clone())?;
            return serde_json::to_vec_pretty(&exchange).map_err(|e| e.to_string());
        }
        serde_json::to_vec_pretty(&serde_json::json!({"request":q,"result":result}))
            .map_err(|e| e.to_string())
    }
    pub fn zeigen(&mut self, ui: &mut Ui, p: &Plan) {
        if !p.bezug.beispiel && self.admin() && self.tab == 5 {
            werte(
                ui,
                &[
                    ("Geschosse", p.ebenen.len().to_string()),
                    ("Zeichenobjekte", p.teile.len().to_string()),
                    ("Wände", p.anzahl("Wand").to_string()),
                    ("Fenster", p.anzahl("Fenster").to_string()),
                ],
            );
        }
        let alt = (self.a, self.z);
        ui.horizontal_wrapped(|ui| {
            ui.label("Lokale Sicht");
            ComboBox::from_id_salt("firma")
                .selected_text(&self.r.firmen[self.a].name)
                .show_ui(ui, |ui| {
                    for (j, f) in self.r.firmen.iter().enumerate() {
                        ui.selectable_value(
                            &mut self.a,
                            j,
                            format!("{} · {}", f.name, ROLLEN[f.rolle]),
                        );
                    }
                });
            for (j, z) in ZWECK.iter().enumerate() {
                ui.selectable_value(&mut self.z, j, *z);
            }
        });
        if alt != (self.a, self.z) {
            self.tab = 0;
            self.rev = None;
            self.suche.clear();
            self.info.clear();
            self.grund.clear();
            self.link.clear();
            self.pfad.clear();
            self.ziel.clear();
            self.zuletzt = None;
            self.offline = false
        }
        if !self.lesen(self.i) {
            self.i = self.suche("").first().map_or(0, |t| t.0)
        }
        ui.horizontal_wrapped(|ui| {
            for (j, t) in [
                "Register",
                "Prüfung",
                "Rechte",
                "Verteiler",
                "Nachweis",
                "Archiv",
            ]
            .iter()
            .enumerate()
            {
                if self.admin() || j == 0 || j == 4 || (j == 1 && !self.ist_extern()) {
                    ui.selectable_value(&mut self.tab, j, *t);
                }
            }
        });
        ui.separator();
        match self.tab {
            1 if !self.ist_extern() => self.pruefung(ui),
            2 if self.admin() => self.rechte(ui),
            3 if self.admin() => self.verteiler(ui, p),
            4 => self.nachweis(ui),
            5 if self.admin() => self.archiv(ui, p),
            _ => self.register(ui, p),
        }
        if !self.info.is_empty() {
            ui.colored_label(WARNUNG, &self.info);
        }
    }
    fn register(&mut self, ui: &mut Ui, p: &Plan) {
        ui.horizontal_wrapped(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.suche)
                    .hint_text("Plannummer oder Titel")
                    .desired_width(160.),
            );
            ui.add(
                TextEdit::singleline(&mut self.link)
                    .hint_text("Prüflink vom Papierplan")
                    .desired_width(180.),
            );
            if ui.button("Stand prüfen").clicked() {
                self.info = self.prueflink(p).unwrap_or_else(|e| e)
            }
            ui.checkbox(&mut self.offline, "Offline");
        });
        let liste = self.suche(&self.suche);
        let mut w = liste
            .iter()
            .position(|t| t.0 == self.i)
            .unwrap_or(liste.len());
        let rows = liste
            .iter()
            .map(|(i, _)| {
                let b = &self.r.plan[*i];
                vec![
                    b.nr.clone(),
                    b.titel.clone(),
                    if self.ist_extern() {
                        self.name(b.gilt[self.z])
                    } else {
                        self.name(self.r.neueste(*i))
                    },
                    self.name(b.gilt[self.z]),
                    if b.termin.is_empty() {
                        "Offen".into()
                    } else {
                        b.termin.clone()
                    },
                ]
            })
            .collect::<Vec<_>>();
        tafel(
            ui,
            &["Plan", "Blatt", "Stand", "Gültig", "Termin"],
            &rows,
            &mut w,
        );
        if let Some((i, _)) = liste.get(w) {
            if self.i != *i {
                self.waehlen(*i)
            }
            let selected = self.id();
            let b = &self.r.plan[*i];
            ui.label(bold(format!("{} · {} · {}", b.nr, b.ordner, b.von), 15.));
            if !self.ist_extern() {
                ui.horizontal_wrapped(|ui| {
                    for (j, r) in self.r.rev.iter().enumerate().filter(|(_, r)| r.blatt == *i) {
                        if ui.selectable_label(selected == Some(j), &r.label).clicked() {
                            self.rev = Some(j);
                            self.grund.clear()
                        }
                    }
                    if ui.button("Zur Prüfung").clicked() {
                        self.tab = 1
                    }
                });
            }
            if let Some(id) = self.id() {
                let r = &self.r.rev[id];
                if b.gilt[self.z] != Some(id) {
                    ui.colored_label(WARNUNG, "Für diesen Zweck nicht gültig.");
                }
                ui.label(txt(&r.digest));
                let link = self.link_fuer(p, id);
                ui.horizontal_wrapped(|ui| {
                    ui.label(&link);
                    if ui.button("Link kopieren").clicked() {
                        ui.ctx().copy_text(link.clone())
                    }
                });
                ui.collapsing("QR-Code für den Ausdruck", |ui| {
                    crate::qr::zeigen(ui, &link)
                });
                ui.collapsing("Original für VIEW speichern",|ui|{
ui.label("Neuer Dateipfad mit Originalendung und separater Revisionsbeleg");
ui.text_edit_singleline(&mut self.ziel);
if ui.button("Neue Datei schreiben").clicked(){let meta=serde_json::json!({"source":p.bezug,"drawing":b.nr,"revision":r.label,"fileHash":r.digest,"link":link});
self.info=schreiben(&self.ziel,&r.datei.0).and_then(|_|schreiben(&format!("{}.json",self.ziel),&serde_json::to_vec_pretty(&meta).unwrap()).map_err(|e|format!("Original gespeichert, Beleg fehlt · {e}"))).unwrap_or_else(|e|e)}
});
            }
            if self.r.firmen[self.a].rolle <= 1 && self.r.recht(self.a, *i, 1) {
                ui.collapsing("Datei als Revision einlesen", |ui| {
                    ui.add(TextEdit::singleline(&mut self.label).hint_text("Revision"));
                    ui.add(
                        TextEdit::singleline(&mut self.pfad).hint_text("Vollständiger Dateipfad"),
                    );
                    #[cfg(windows)]
                    if ui.button("Datei wählen …").clicked() {
                        if let Some(f) = rfd::FileDialog::new().pick_file() {
                            self.pfad = f.display().to_string()
                        }
                    }
                    if ui.button("Einlesen").clicked() {
                        self.info = self.import(*i).unwrap_or_else(|e| e)
                    }
                });
            }
        } else {
            ui.label("Keine sichtbaren Treffer.");
        }
        if self.admin() {
            ui.collapsing("Soll-Lieferung anlegen", |ui| {
                for (s, t) in
                    self.neu
                        .iter_mut()
                        .zip(["Nummer", "Titel", "Ordner", "Zuständig", "Termin"])
                {
                    ui.add(TextEdit::singleline(s).hint_text(t));
                }
                if ui.button("Anlegen").clicked() {
                    let [n, t, o, f, d] = &self.neu;
                    if n.trim().is_empty()
                        || o.trim().is_empty()
                        || self.r.plan.iter().any(|b| b.nr == n.trim())
                    {
                        self.info = "Eindeutige Nummer und Ordner erforderlich".into()
                    } else {
                        self.r.plan.push(Blatt::neu(n, t, o, f, d));
                        self.waehlen(self.r.plan.len() - 1);
                        self.neu = Default::default();
                        self.info.clear()
                    }
                }
            });
        }
    }
    fn import(&mut self, i: usize) -> Result<String, String> {
        let path = Path::new(&self.pfad);
        let m = path.metadata().map_err(|e| e.to_string())?;
        if !m.is_file() || m.len() > 16 * 1024 * 1024 {
            return Err("Reguläre Datei bis 16 MiB wählen".into());
        }
        let b = std::fs::read(path).map_err(|e| e.to_string())?;
        if self.r.rev.iter().map(|r| r.datei.0.len()).sum::<usize>() + b.len() > 48 * 1024 * 1024 {
            return Err("Lokales Archiv auf 48 MiB Nutzdaten begrenzt".into());
        }
        self.rev = Some(self.r.eingang(self.a, i, &self.label, b)?);
        Ok("Datei geprüft und zugeordnet".into())
    }

    fn pruefung(&mut self, ui: &mut Ui) {
        let Some(id) = self.id() else {
            ui.label("Zuerst ein geliefertes Blatt wählen.");
            return;
        };
        let r = &self.r.rev[id];
        band(
            ui,
            &format!(
                "{} · Revision {} · {}",
                self.r.plan[r.blatt].nr, r.label, ZWECK[self.z]
            ),
        );
        if let Some(j) = r.parent {
            ui.label(format!(
                "Vorgänger {} · {}",
                self.r.rev[j].label,
                if self.r.rev[j].digest == r.digest {
                    "Datei unverändert"
                } else {
                    "anderer Dateihash"
                }
            ));
        }
        if r.datei.0.starts_with(b"\x89PNG") {
            ui.label("Prüfpunkt im Plan anklicken");
            bild(ui, r, &mut self.ort);
            if let Some(j) = r.parent {
                ui.collapsing("Vorgänger vergleichen", |ui| {
                    let mut punkt = self.ort;
                    bild(ui, &self.r.rev[j], &mut punkt);
                });
            }
        }
        for n in self.r.notizen.iter().filter(|n| n.rev == id) {
            ui.label(format!(
                "{} · S. {} ({:.2}, {:.2}) · {}",
                self.r.firmen[n.wer].name, n.seite, n.ort[0], n.ort[1], n.text
            ));
        }
        for e in self
            .r
            .log
            .iter()
            .filter(|e| e.rev == id && e.zweck == self.z)
        {
            ui.label(format!(
                "{} · {} · {} · {}",
                e.zeit, self.r.firmen[e.wer].name, e.aktion, e.grund
            ));
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("PDF-Seite");
            ui.add(DragValue::new(&mut self.seite).range(1..=99999));
            for (x, t) in self.ort.iter_mut().zip(["X", "Y"]) {
                ui.label(t);
                ui.add(DragValue::new(x).range(0.0..=1.0).speed(0.01));
            }
        });
        ui.add(
            TextEdit::singleline(&mut self.grund)
                .hint_text("Prüfkommentar oder Entscheidungsgrund"),
        );
        if ui
            .add_enabled(
                !self.grund.trim().is_empty(),
                Button::new("Kommentar festhalten"),
            )
            .clicked()
        {
            self.r.notizen.push(Kommentar {
                rev: id,
                seite: self.seite,
                ort: self.ort,
                text: std::mem::take(&mut self.grund),
                wer: self.a,
                zeit: jetzt(),
            });
        }
        if self.r.firmen[self.a].rolle == 3 {
            ui.horizontal_wrapped(|ui| {
                for t in ["Freigeben", "Zurückgeben", "Zurückziehen"] {
                    if ui.button(t).clicked() {
                        self.info = self
                            .r
                            .entscheiden(self.a, id, self.z, t, &self.grund)
                            .map(|_| format!("{t} · lokal protokolliert"))
                            .unwrap_or_else(|e| e)
                    }
                }
            });
        } else {
            ui.label("Entscheidungen erfordern die Projektrolle Freigabe.");
        }
    }
    fn rechte(&mut self, ui: &mut Ui) {
        band(ui, "Firmen und Projektrollen");
        ui.horizontal_wrapped(|ui| {
            ui.add(TextEdit::singleline(&mut self.firma).hint_text("Neue Firma"));
            ComboBox::from_id_salt("rolle")
                .selected_text(ROLLEN[self.rolle])
                .show_ui(ui, |ui| {
                    for (j, t) in ROLLEN.iter().enumerate().skip(1) {
                        ui.selectable_value(&mut self.rolle, j, *t);
                    }
                });
            if ui
                .add_enabled(
                    self.rolle > 0
                        && !self.firma.trim().is_empty()
                        && !self.r.firmen.iter().any(|f| f.name == self.firma.trim()),
                    Button::new("Ohne Rechte hinzufügen"),
                )
                .clicked()
            {
                self.r.firmen.push(Firma {
                    name: self.firma.trim().into(),
                    rolle: self.rolle,
                    ordner: vec![],
                    empfang: false,
                });
                self.firma.clear();
            }
        });
        let ordner = self
            .r
            .plan
            .iter()
            .map(|b| b.ordner.clone())
            .collect::<std::collections::BTreeSet<_>>();
        for f in self.r.firmen.iter_mut().skip(1) {
            ui.label(bold(format!("{} · {}", f.name, ROLLEN[f.rolle]), 14.));
            for o in &ordner {
                ui.horizontal_wrapped(|ui| {
                    ui.label(o);
                    for (z, t) in ZWECK.iter().enumerate() {
                        let mut ja = f.ordner.iter().any(|(n, b)| n == o && b[z]);
                        if ui.checkbox(&mut ja, *t).changed() {
                            if let Some((_, b)) = f.ordner.iter_mut().find(|(n, _)| n == o) {
                                b[z] = ja
                            } else {
                                let mut b = [false; 2];
                                b[z] = ja;
                                f.ordner.push((o.clone(), b))
                            }
                            self.r.rechte_version += 1
                        }
                    }
                });
            }
        }
    }
    fn verteiler(&mut self, ui: &mut Ui, p: &Plan) {
        if !self.demo {
            ui.add(
                TextEdit::singleline(&mut self.kplan)
                    .hint_text("Aktuelle .kplan für persönlichen Auftrag"),
            );
            #[cfg(windows)]
            if ui.button("PLAN-Quelle auswählen").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("PLAN", &["kplan"])
                    .pick_file()
                {
                    self.kplan = path.display().to_string()
                }
            }
            if ui.button("Persönlichen PLAN-Auftrag verknüpfen").clicked() {
                match self.aktuell(p) {
                    Ok(q) => {
                        self.bindung = Some(q);
                        self.v = None;
                        self.info = "Auftrag verbunden. Vorschau erstellen.".into()
                    }
                    Err(e) => self.info = e,
                }
            }
            if let Some(q) = &self.bindung {
                ui.label(format!("{} · Fokus {}", q["operationId"], q["focus"]));
                if ui.button("Verknüpfung lösen").clicked() {
                    self.bindung = None;
                    self.v = None;
                }
            }
        }
        band(ui, "Empfänger");
        ui.horizontal_wrapped(|ui| {
            for f in self.r.firmen.iter_mut().skip(1) {
                ui.checkbox(&mut f.empfang, &f.name);
            }
        });
        for (i, b) in self.r.plan.iter_mut().enumerate() {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut b.dabei, &b.nr);
                if let Some(j) = b.gilt[self.z] {
                    if self.r.rev.iter().rposition(|r| r.blatt == i) != Some(j) {
                        ui.checkbox(
                            &mut b.ersatz,
                            format!("Ausdrücklich {} verwenden", self.r.rev[j].label),
                        );
                    }
                }
            });
        }
        ui.add(TextEdit::singleline(&mut self.text).hint_text("Begleittext"));
        ui.label("Nach Korrekturen mit Astra den Verteiler neu vorbereiten.");
        if let Some(v) = &self.v {
            let aktuell = *v == self.r.entwurf(self.z, &self.text);
            if !aktuell {
                ui.colored_label(WARNUNG, "Vorschau veraltet · Ausgabe gesperrt");
            }
            for (j, _) in &v.erlaubt {
                let r = &self.r.rev[*j];
                ui.label(format!(
                    "{} {} · verwendbar",
                    self.r.plan[r.blatt].nr, r.label
                ));
            }
            for t in &v.offen {
                ui.colored_label(WARNUNG, t);
            }
            if ui
                .add_enabled(
                    aktuell && v.offen.is_empty() && !v.erlaubt.is_empty(),
                    Button::new("Lokales Paket verbindlich festhalten"),
                )
                .clicked()
            {
                self.info = self
                    .r
                    .ausgeben(self.a, v)
                    .map(|k| format!("Paket {} · kein Versand", k + 1))
                    .unwrap_or_else(|e| e)
            }
            if !self.demo && self.bindung.is_none() {
                ui.label("Nur mit unabhängig bestätigtem PLAN-Bezug exportieren.");
                ui.add(
                    TextEdit::singleline(&mut self.auftrag)
                        .hint_text("Pfad zum CDE-Auftrag (request)"),
                );
                ui.add(
                    TextEdit::singleline(&mut self.bezug)
                        .hint_text("Pfad zum bestätigten snapshot.json"),
                );
            }
            ui.add(TextEdit::singleline(&mut self.ziel).hint_text("Neue JSON-Datei für PLAN"));
            if ui.button("delivery.draft exportieren").clicked() {
                self.info = self
                    .uebergabe(p)
                    .and_then(|b| schreiben(&self.ziel, &b))
                    .unwrap_or_else(|e| e)
            }
        }
    }
    fn nachweis(&mut self, ui: &mut Ui) {
        ui.label("Lokale Ereignisse · Zeit in Unixsekunden · keine externe Zustellung");
        for k in 0..self.r.pakete.len() {
            let v = self.r.pakete[k].manifest.clone();
            if !self.admin() && !v.firmen.contains(&self.a) {
                continue;
            }
            ui.label(bold(format!("Paket {} · {}", k + 1, ZWECK[v.zweck]), 15.));
            ui.label(txt(&self.r.pakete[k].digest));
            for f in v.firmen.iter().copied() {
                if !self.admin() && f != self.a {
                    continue;
                }
                let n = self.r.status(k, f);
                ui.label(&self.r.firmen[f].name);
                for e in self
                    .r
                    .ereignisse
                    .iter()
                    .filter(|e| e.paket == k && e.firma == f)
                {
                    ui.label(format!("{} · {}", ART[e.art], e.zeit));
                }
                if n < 4
                    && ((n < 2 && self.admin()) || (n >= 2 && self.a == f))
                    && ui
                        .button(format!("{} lokal dokumentieren", ART[n]))
                        .clicked()
                {
                    self.info = self
                        .r
                        .buchen(self.a, k, f, n)
                        .map(|_| "Ereignis erfasst".into())
                        .unwrap_or_else(|e| e)
                }
                if (self.admin() || n >= 3)
                    && v.erlaubt
                        .iter()
                        .all(|(id, _)| self.r.sichtbar(self.a, *id, v.zweck))
                {
                    ui.label(&v.text);
                    for (id, _) in &v.erlaubt {
                        let r = &self.r.rev[*id];
                        ui.label(format!(
                            "{} {} · {}",
                            self.r.plan[r.blatt].nr, r.label, r.digest
                        ));
                    }
                }
            }
        }
    }
    fn archiv(&mut self, ui: &mut Ui, p: &Plan) {
        band(ui, "Projektabschluss");
        ui.label(format!(
            "{} Pläne · {} Originale · {} Entscheidungen · {} Pakete",
            self.r.plan.len(),
            self.r.rev.len(),
            self.r.log.len(),
            self.r.pakete.len()
        ));
        ui.label("Strg+S sichert das vollständige lokale Register mit Originalen. Zum Wiederherstellen denselben PLAN-Stand öffnen und den Fachentwurf laden.");
        if ui.button("Dateien und Manifeste prüfen").clicked() {
            self.info = if self.r.pruefen() {
                "Prüfwerte stimmen überein"
            } else {
                "Archiv beschädigt"
            }
            .into()
        }
        ui.separator();
        band(ui, "SITE · Offline-Paket zur Ausführung");
        ui.label("Im Register einen freigegebenen PNG-Stand auswählen. PLAN-Snapshot mit Raumliste und passenden Projektkennungen bereitstellen.");
        ui.add(TextEdit::singleline(&mut self.pfad).hint_text("Pfad zur snapshot.json"));
        ui.add(TextEdit::singleline(&mut self.ziel).hint_text("Neuer Zielordner"));
        for (f, firma) in self.r.firmen.iter().enumerate().skip(1) {
            if ui
                .button(format!("SITE für {} exportieren", firma.name))
                .clicked()
            {
                self.info = crate::site::export(p, &self.r, self.id(), f, &self.pfad, &self.ziel)
                    .unwrap_or_else(|e| e)
            }
        }
    }
}
pub fn pruefe(p: &Plan) -> String {
    format!(
        "{} · {} mit {} Geschossen. Zeichnungsregister, Rechte und Zweck vor Ausgabe prüfen.",
        p.name,
        p.bezug.revision,
        p.ebenen.len()
    )
}

fn bild(ui: &mut Ui, r: &Revision, ort: &mut [f32; 2]) {
    let key = ui.make_persistent_id("planbild");
    let cached = ui
        .ctx()
        .data(|d| d.get_temp::<(String, TextureHandle)>(key));
    let tex = if let Some((_, tex)) = cached.filter(|(h, _)| h == &r.digest) {
        tex
    } else {
        let Ok(img) = crate::site::png(&r.datei.0) else {
            ui.label("Keine geeignete PNG-Ansicht.");
            return;
        };
        let img = img.thumbnail(1600, 1200).to_rgba8();
        let buf = ColorImage::from_rgba_unmultiplied(
            [img.width() as usize, img.height() as usize],
            img.as_raw(),
        );
        let tex = ui
            .ctx()
            .load_texture(&r.digest, buf, TextureOptions::LINEAR);
        ui.ctx()
            .data_mut(|d| d.insert_temp(key, (r.digest.clone(), tex.clone())));
        tex
    };
    let size = tex.size_vec2();
    let resp = ui.add(
        Image::new(&tex)
            .fit_to_exact_size(size * (ui.available_width() / size.x).min(380. / size.y))
            .sense(Sense::click()),
    );
    if let Some(pt) = resp.interact_pointer_pos() {
        let xy = (pt - resp.rect.min) / resp.rect.size();
        *ort = [xy.x.clamp(0., 1.), xy.y.clamp(0., 1.)]
    }
    ui.painter().circle_stroke(
        resp.rect.min + resp.rect.size() * vec2(ort[0], ort[1]),
        7.,
        Stroke::new(2_f32, WARNUNG),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rollen_konflikt_und_papierplan() {
        let p = Plan::beispiel();
        let mut f = Fach::neu(true);
        f.link = f.link_fuer(&p, 2);
        f.a = 6;
        assert!(f.suche("T-201").is_empty());
        assert!(f.prueflink(&p).is_err());
        f.a = 4;
        assert!(f.prueflink(&p).is_ok());
        assert!(f
            .r
            .eingang(1, 2, "C", vec![42])
            .unwrap_err()
            .contains("Konflikt"));
        assert_eq!(
            f.r.eingang(1, 2, "C", b"Testblatt T-201 C D-17".to_vec())
                .unwrap(),
            6
        );
        f.r.notizen.push(Kommentar {
            rev: 2,
            seite: 2,
            ort: [0.2, 0.3],
            text: "Öffnung".into(),
            wer: 2,
            zeit: jetzt(),
        });
        assert!(f.r.entscheiden(2, 6, 0, "Freigeben", "").is_err());
        f.r.entscheiden(3, 6, 0, "Freigeben", "").unwrap();
        assert!(f.prueflink(&p).unwrap_err().contains("Nicht verwenden"));
        assert_eq!(f.r.notizen[0].rev, 2);
        assert_eq!(f.r.plan[2].gilt, [Some(6), Some(2)]);
        f.r.entscheiden(3, 6, 0, "Zurückziehen", "Korrektur")
            .unwrap();
        assert_eq!(f.r.plan[2].gilt[0], None);
    }
    #[test]
    fn paket_mit_zwei_empfaengern() {
        let p = Plan::beispiel();
        let mut f = Fach::neu(true).vorschlag();
        let q: serde_json::Value = serde_json::from_slice(&f.uebergabe(&p).unwrap()).unwrap();
        assert_eq!(q["result"]["undoRef"], q["request"]["operationId"]);
        let v = f.v.as_ref().unwrap();
        assert_eq!(v.erlaubt.len(), 5);
        assert!(f.r.ausgeben(0, v).is_err());
        assert!(f.r.ereignisse.is_empty());
        f.r.plan[2].ersatz = true;
        let v = f.r.entwurf(0, "");
        f.r.firmen[4].ordner[0].1[0] = false;
        assert!(f.r.ausgeben(0, &v).is_err());
        f.r.firmen[4].ordner[0].1[0] = true;
        for _ in 0..2 {
            assert_eq!(f.r.ausgeben(0, &v).unwrap(), 0)
        }
        assert_eq!(f.r.pakete.len(), 1);
        for a in [4, 5] {
            f.r.buchen(0, 0, a, 0).unwrap();
            f.r.buchen(0, 0, a, 1).unwrap();
            assert!(f.r.buchen(a, 0, a, 3).is_err());
            f.r.buchen(a, 0, a, 2).unwrap();
            f.r.buchen(a, 0, a, 3).unwrap();
            assert!(f.r.buchen(a, 0, a, 3).is_err());
        }
        let mut restored: Register =
            serde_json::from_slice(&serde_json::to_vec(&f.r).unwrap()).unwrap();
        assert!(restored.pruefen());
        assert_eq!(restored.plan.len(), 6);
        assert_eq!(restored.ereignisse.len(), 8);
        restored.rev[0].datei = Inhalt(vec![0].into());
        assert!(!restored.pruefen());
    }
}
