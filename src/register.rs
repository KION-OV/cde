//! Projektlokale Lieferungen. Eine Revision wird ausschließlich angehängt.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
pub fn hash(b: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(b))
}
pub fn jetzt() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub const ZWECK: [&str; 2] = ["Ausführung", "Fachprüfung"];
pub const ROLLEN: [&str; 6] = [
    "Projektleitung",
    "Fachbüro",
    "Prüfung",
    "Freigabe",
    "Baustelle",
    "Extern",
];
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Firma {
    pub name: String,
    pub rolle: usize,
    pub ordner: Vec<(String, [bool; 2])>,
    pub empfang: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Blatt {
    pub nr: String,
    pub titel: String,
    pub ordner: String,
    pub von: String,
    pub termin: String,
    pub gilt: [Option<usize>; 2],
    pub dabei: bool,
    pub ersatz: bool,
}
impl Blatt {
    pub fn neu(nr: &str, titel: &str, ordner: &str, von: &str, termin: &str) -> Self {
        Self {
            nr: nr.trim().into(),
            titel: titel.into(),
            ordner: ordner.trim().into(),
            von: von.into(),
            termin: termin.into(),
            gilt: [None; 2],
            dabei: true,
            ersatz: false,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Inhalt(pub Arc<[u8]>);
impl Serialize for Inhalt {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use std::fmt::Write;
        let mut t = String::with_capacity(self.0.len() * 2);
        for b in self.0.iter() {
            write!(t, "{b:02x}").unwrap()
        }
        s.serialize_str(&t)
    }
}
impl<'de> Deserialize<'de> for Inhalt {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let t = String::deserialize(d)?;
        if !t.is_ascii() || t.len() % 2 != 0 {
            return Err(serde::de::Error::custom("Dateiformat"));
        }
        let b = (0..t.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&t[i..i + 2], 16))
            .collect::<Result<Vec<_>, _>>()
            .map_err(serde::de::Error::custom)?;
        Ok(Self(b.into()))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Revision {
    pub blatt: usize,
    pub label: String,
    pub digest: String,
    pub datei: Inhalt,
    pub autor: usize,
    pub zeit: u64,
    pub parent: Option<usize>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Kommentar {
    pub rev: usize,
    pub seite: u32,
    pub ort: [f32; 2],
    pub text: String,
    pub wer: usize,
    pub zeit: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Entscheidung {
    pub rev: usize,
    pub zweck: usize,
    pub wer: usize,
    pub zeit: u64,
    pub aktion: String,
    pub grund: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Vorschau {
    pub blaetter: Vec<usize>,
    pub ersatz: Vec<usize>,
    pub zweck: usize,
    pub firmen: Vec<usize>,
    pub erlaubt: Vec<(usize, String)>,
    pub offen: Vec<String>,
    pub text: String,
    pub version: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Paket {
    pub manifest: Vorschau,
    pub digest: String,
    pub zeit: u64,
    pub wer: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Ereignis {
    pub paket: usize,
    pub firma: usize,
    pub art: usize,
    pub zeit: u64,
}
pub const ART: [&str; 4] = ["Versuch", "Bereitgestellt", "Abgerufen", "Bestätigt"];
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Register {
    pub firmen: Vec<Firma>,
    pub plan: Vec<Blatt>,
    pub rev: Vec<Revision>,
    pub notizen: Vec<Kommentar>,
    pub log: Vec<Entscheidung>,
    pub pakete: Vec<Paket>,
    pub ereignisse: Vec<Ereignis>,
    pub rechte_version: usize,
}
impl Register {
    pub fn neu(demo: bool) -> Self {
        let mut r = Self::default();
        for (i, name) in [
            "Projektleitung",
            "Studio Nord",
            "Fachprüfung",
            "Bauleitung",
            "Bau Süd",
            "Holzbau West",
            "Externes Büro",
        ]
        .iter()
        .enumerate()
        {
            if !demo && i >= 4 {
                break;
            }
            r.firmen.push(Firma {
                name: name.to_string(),
                rolle: [0, 1, 2, 3, 4, 4, 5][i],
                ordner: if demo && i != 6 {
                    vec![("Tragwerk".into(), [true, i < 4])]
                } else {
                    vec![]
                },
                empfang: i == 4 || i == 5,
            });
        }
        if demo {
            for (i, (titel, label)) in [
                ("Fundamentplan", "B"),
                ("Schalplan EG", "B"),
                ("Decke EG", "B"),
                ("Stützenplan", "A"),
                ("Unterzüge EG", "C"),
                ("Treppenlauf", "B"),
            ]
            .iter()
            .enumerate()
            {
                let nr = format!("T-{}", 199 + i);
                r.plan
                    .push(Blatt::neu(&nr, titel, "Tragwerk", "Studio Nord", ""));
                let id = r
                    .eingang(1, i, label, format!("Testblatt {nr} {label}").into_bytes())
                    .unwrap();
                r.rev[id].zeit = 0;
                r.plan[i].gilt = [Some(id); 2];
            }
            let id = r
                .eingang(1, 2, "C", b"Testblatt T-201 C D-17".to_vec())
                .unwrap();
            r.rev[id].zeit = 0;
        }
        r
    }
    pub fn recht(&self, a: usize, i: usize, z: usize) -> bool {
        let Some(f) = self.firmen.get(a) else {
            return false;
        };
        self.plan.get(i).is_some_and(|p| {
            z < 2 && (f.rolle == 0 || f.ordner.iter().any(|(o, b)| o == &p.ordner && b[z]))
        })
    }
    pub fn neueste(&self, i: usize) -> Option<usize> {
        self.rev.iter().rposition(|r| r.blatt == i)
    }
    pub fn sichtbar(&self, a: usize, id: usize, z: usize) -> bool {
        self.rev.get(id).is_some_and(|r| {
            self.recht(a, r.blatt, z)
                && (self.firmen[a].rolle < 4 || self.plan[r.blatt].gilt[z] == Some(id))
        })
    }
    pub fn eingang(
        &mut self,
        a: usize,
        i: usize,
        label: &str,
        b: Vec<u8>,
    ) -> Result<usize, String> {
        if !self.recht(a, i, 1) || self.firmen[a].rolle > 1 {
            return Err("Kein Lieferrecht".into());
        }
        let label = label.trim().to_uppercase();
        if label.is_empty() || b.is_empty() {
            return Err("Revision oder Inhalt fehlt".into());
        }
        let digest = hash(&b);
        if let Some((id, r)) = self
            .rev
            .iter()
            .enumerate()
            .find(|(_, r)| r.blatt == i && r.label == label)
        {
            return if r.digest == digest {
                Ok(id)
            } else {
                Err("Konflikt · gleicher Revisionsstand mit anderem Dateihash. Original bleibt erhalten.".into())
            };
        }
        let id = self.rev.len();
        self.rev.push(Revision {
            blatt: i,
            label,
            digest,
            datei: Inhalt(b.into()),
            autor: a,
            zeit: jetzt(),
            parent: self.neueste(i),
        });
        self.plan[i].ersatz = false;
        Ok(id)
    }
    pub fn entscheiden(
        &mut self,
        a: usize,
        id: usize,
        z: usize,
        aktion: &str,
        grund: &str,
    ) -> Result<(), String> {
        if !self.sichtbar(a, id, z) || self.firmen[a].rolle != 3 {
            return Err("Freigaberecht fehlt".into());
        }
        let i = self.rev[id].blatt;
        let aktuell = self.plan[i].gilt[z];
        match aktion {
            "Freigeben" if self.neueste(i) == Some(id) && aktuell != Some(id) => {
                self.plan[i].gilt[z] = Some(id)
            }
            "Zurückziehen" if aktuell == Some(id) && !grund.trim().is_empty() => {
                self.plan[i].gilt[z] = None
            }
            "Zurückgeben" if aktuell != Some(id) && !grund.trim().is_empty() => {}
            _ => {
                return Err(
                    "Stand prüfen und bei Rückgabe oder Rückzug einen Grund angeben.".into(),
                )
            }
        }
        self.plan[i].ersatz = false;
        self.log.push(Entscheidung {
            rev: id,
            zweck: z,
            wer: a,
            zeit: jetzt(),
            aktion: aktion.into(),
            grund: grund.into(),
        });
        Ok(())
    }
    pub fn entwurf(&self, z: usize, text: &str) -> Vorschau {
        let mut v = Vorschau {
            blaetter: self
                .plan
                .iter()
                .enumerate()
                .filter_map(|(i, b)| b.dabei.then_some(i))
                .collect(),
            ersatz: self
                .plan
                .iter()
                .enumerate()
                .filter_map(|(i, b)| b.ersatz.then_some(i))
                .collect(),
            zweck: z,
            firmen: self
                .firmen
                .iter()
                .enumerate()
                .filter_map(|(i, f)| f.empfang.then_some(i))
                .collect(),
            erlaubt: vec![],
            offen: vec![],
            text: text.into(),
            version: self.rechte_version + self.log.len() + self.rev.len(),
        };
        if v.firmen.is_empty() {
            v.offen.push("Empfänger fehlen".into())
        }
        for (i, p) in self.plan.iter().enumerate().filter(|(_, p)| p.dabei) {
            let Some(id) = self.neueste(i) else {
                v.offen.push(format!("{} · Lieferung fehlt", p.nr));
                continue;
            };
            let Some(g) = p.gilt[z].filter(|g| *g == id || p.ersatz) else {
                v.offen
                    .push(format!("{} {} · Freigabe fehlt", p.nr, self.rev[id].label));
                continue;
            };
            let mut ok = true;
            for &a in &v.firmen {
                if !self.recht(a, i, z) {
                    ok = false;
                    v.offen
                        .push(format!("{} · {} ohne Recht", p.nr, self.firmen[a].name))
                }
            }
            if ok {
                v.erlaubt.push((g, self.rev[g].digest.clone()))
            }
        }
        v
    }
    pub fn ausgeben(&mut self, a: usize, v: &Vorschau) -> Result<usize, String> {
        if self.firmen[a].rolle != 0
            || v.erlaubt.is_empty()
            || !v.offen.is_empty()
            || self.entwurf(v.zweck, &v.text) != *v
        {
            return Err("Ausgabe gesperrt. Rechte, Auswahl und Freigaben neu prüfen.".into());
        }
        let digest = hash(&serde_json::to_vec(v).unwrap());
        if let Some(i) = self.pakete.iter().position(|p| p.digest == digest) {
            return Ok(i);
        }
        let i = self.pakete.len();
        self.pakete.push(Paket {
            manifest: v.clone(),
            digest,
            zeit: jetzt(),
            wer: a,
        });
        Ok(i)
    }
    pub fn status(&self, k: usize, f: usize) -> usize {
        self.ereignisse
            .iter()
            .filter(|e| e.paket == k && e.firma == f)
            .count()
    }
    pub fn buchen(&mut self, a: usize, k: usize, f: usize, art: usize) -> Result<(), String> {
        let v = &self.pakete[k].manifest;
        if art >= 4
            || !v.firmen.contains(&f)
            || self.status(k, f) != art
            || if art < 2 {
                self.firmen[a].rolle != 0
            } else {
                a != f
            }
            || !v
                .erlaubt
                .iter()
                .all(|(id, _)| self.sichtbar(f, *id, v.zweck))
        {
            return Err("Ereignis gesperrt. Reihenfolge, Stand oder Rechte prüfen.".into());
        }
        self.ereignisse.push(Ereignis {
            paket: k,
            firma: f,
            art,
            zeit: jetzt(),
        });
        Ok(())
    }
}

impl Register {
    pub fn pruefen(&self) -> bool {
        if self.firmen.first().map(|f| f.rolle) != Some(0)
            || self
                .firmen
                .iter()
                .skip(1)
                .any(|f| f.rolle == 0 || f.rolle >= ROLLEN.len())
        {
            return false;
        }
        let mut nummern = std::collections::HashSet::new();
        let mut labels = std::collections::HashSet::new();
        if !self.plan.iter().enumerate().all(|(i, p)| {
            !p.nr.is_empty()
                && nummern.insert(&p.nr)
                && p.gilt
                    .iter()
                    .flatten()
                    .all(|&id| self.rev.get(id).is_some_and(|r| r.blatt == i))
        }) {
            return false;
        }
        if !self.rev.iter().enumerate().all(|(i, r)| {
            r.blatt < self.plan.len()
                && r.autor < self.firmen.len()
                && r.parent
                    .is_none_or(|j| j < i && self.rev[j].blatt == r.blatt)
                && labels.insert((r.blatt, &r.label))
                && hash(&r.datei.0) == r.digest
        }) {
            return false;
        }
        if !self.notizen.iter().all(|n| {
            n.rev < self.rev.len()
                && n.wer < self.firmen.len()
                && n.seite > 0
                && n.ort.iter().all(|x| (0.0..=1.0).contains(x))
        }) || !self
            .log
            .iter()
            .all(|e| e.rev < self.rev.len() && e.wer < self.firmen.len() && e.zweck < 2)
        {
            return false;
        }
        if !self.pakete.iter().all(|p| {
            p.wer < self.firmen.len()
                && p.manifest.offen.is_empty()
                && self.valide(&p.manifest)
                && p.digest == hash(&serde_json::to_vec(&p.manifest).unwrap())
        }) {
            return false;
        }
        let mut counts = std::collections::HashMap::new();
        self.ereignisse.iter().all(|e| {
            let n = counts.entry((e.paket, e.firma)).or_insert(0);
            *n += 1;
            e.art < 4
                && *n == e.art + 1
                && self
                    .pakete
                    .get(e.paket)
                    .is_some_and(|p| p.manifest.firmen.contains(&e.firma))
        })
    }
    pub fn valide(&self, v: &Vorschau) -> bool {
        v.zweck < 2
            && v.firmen.iter().all(|&i| i < self.firmen.len())
            && v.erlaubt
                .iter()
                .all(|(i, h)| self.rev.get(*i).is_some_and(|r| &r.digest == h))
    }
}
