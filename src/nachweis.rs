//! Fachprüfung der optionalen SITE-Leistungsbelege.
use super::*;
use std::collections::{BTreeMap, HashSet};

fn zeit(s: &str) -> R<i64> {
    let (h, m) = s.split_once(':').ok_or("UTC-Zeit fehlt")?;
    need(
        h.len() == 2 && m.len() == 2 && h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit()),
        "UTC-Zeit als HH:MM eingeben",
    )?;
    let h = h.parse::<i64>().map_err(err)?;
    let m = m.parse::<i64>().map_err(err)?;
    need(h < 24 && m < 60 || h == 24 && m == 0, "UTC-Zeit ungültig")?;
    Ok(h * 60 + m)
}
// Alle Minuten beziehen sich auf 00:00 UTC des ausdrücklich genannten Starttags.
fn unterbrechung(db: &Connection, t: &V, day: &str, at: &str) -> R<i64> {
    let next: Option<String> = db
        .query_row("SELECT date(?1,'+1 day')", [day], |r| r.get(0))
        .map_err(err)?;
    let offset = |d: &V| -> R<i64> {
        if d.as_str() == Some(day) {
            Ok(0)
        } else if next
            .as_ref()
            .is_some_and(|n| d.as_str() == Some(n.as_str()))
        {
            Ok(1440)
        } else {
            Err("UTC-Datum muss Starttag oder direkter Folgetag sein".into())
        }
    };
    let clock = |k: &str| zeit(t[k].as_str().ok_or("UTC-Uhrzeit fehlt")?);
    let start = clock("startUtc")?;
    let end = offset(t.get("endDate").unwrap_or(&t["date"]))? + clock("endUtc")?;
    let gross = end - start;
    need(start<1440&&(1..=1440).contains(&gross),"UTC-Zeitraum muss positiv und höchstens 24 Stunden lang sein. Bei Tageswechsel den Folgetag angeben.")?;
    let recorded: bool = db
        .query_row(
            "SELECT COALESCE(datetime(?1,printf('+%d minutes',?2))<=?3,0)",
            params![day, end, at],
            |r| r.get(0),
        )
        .map_err(err)?;
    need(recorded, "Ende liegt nach der Erfassung")?;
    let pause = t["breakMinutes"]
        .as_u64()
        .filter(|n| *n < gross as u64)
        .ok_or("Pausenminuten prüfen. Nettozeit muss positiv bleiben.")? as i64;
    match (t.get("breakDate"), t.get("breakStartUtc")) {
        (None, None) => {} // Ohne Lage ist nur die Dauer belegt.
        (Some(d), Some(_)) if pause > 0 => {
            let minute = clock("breakStartUtc")?;
            let from = offset(d)? + minute;
            need(
                minute < 1440 && from >= start && from + pause <= end,
                "Pause muss vollständig in der Unterbrechung liegen",
            )?;
        }
        _ => {
            return Err(
                "Pausentag und Pausenbeginn gemeinsam und nur bei positiver Pause angeben".into(),
            )
        }
    }
    Ok(gross - pause)
}

fn menge(s: &str) -> R<i128> {
    let mut n = 1i128;
    let mut div = 1;
    for (i, t) in s.split(['*', 'x', '×']).enumerate() {
        let v = t.trim().replace(',', ".");
        let (a, b) = v.split_once('.').unwrap_or((&v, ""));
        need(
            i < 3
                && !a.is_empty()
                && a.len() <= 7
                && b.len() <= 3
                && !v.ends_with('.')
                && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()),
            "Aufmaß mit ein bis drei Faktoren prüfen",
        )?;
        n *= format!("{a}{b:0<3}").parse::<i128>().map_err(err)?;
        if i > 0 {
            div *= 1000
        }
    }
    Ok((n + div / 2) / div)
}
fn nur(v: &V, keys: &[&str]) -> R<()> {
    need(
        v.as_object()
            .is_some_and(|o| o.keys().all(|k| keys.contains(&k.as_str()))),
        "Unerwartete Daten im SITE-Beleg. Nur freigegebene Felder verwenden.",
    )
}
fn zeilen(x: &V) -> &[V] {
    x["result"]["payload"]["schedule"]["entries"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
}
fn pruefen(db: &Connection, x: &V) -> R<V> {
    let data = &x["result"]["payload"];
    let Some(s) = data.get("schedule") else {
        return Ok(V::Null);
    };
    let ob = &data["observation"];
    nur(s, &["schemaVersion", "entries"])?;
    need(
        s["schemaVersion"] == "kionov.site-schedule/1" && !zeilen(x).is_empty(),
        "Unbekannter oder leerer SCHEDULE-Beleg",
    )?;
    for k in ["id", "at", "author", "room", "question"] {
        feld(ob, k)?;
    }
    need(
        feld(ob, "photo")?
            .strip_prefix("sha256:")
            .is_some_and(kennung),
        "Foto-Prüfwert fehlt",
    )?;
    let mut ids = HashSet::new();
    let mut tasks = BTreeMap::<String, V>::new();
    for t in zeilen(x) {
        nur(
            t,
            &[
                "entryId",
                "versionId",
                "taskId",
                "observationId",
                "date",
                "kind",
                "description",
                "quantity",
                "unit",
                "startUtc",
                "endUtc",
                "endDate",
                "breakDate",
                "breakStartUtc",
                "breakMinutes",
                "measurement",
                "photoHash",
                "recordedAt",
            ],
        )?;
        for k in ["entryId", "versionId"] {
            let v = feld(t, k)?;
            need(
                t[k] == v
                    && v.len() == 32
                    && v.bytes()
                        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                    && ids.insert(v),
                "Doppelte oder ungültige Eintrags- oder Versionskennung",
            )?;
        }
        need(
            t["observationId"] == ob["id"] && t["photoHash"] == ob["photo"],
            "Aufnahme oder Fotobezug weicht ab",
        )?;
        let day = feld(t, "date")?;
        let at = feld(t, "recordedAt")?;
        need(day.len()==10&&at.len()==19&&day==t["date"]&&at==t["recordedAt"]&&db.query_row("SELECT COALESCE(date(?1,'+0 days')=?1 AND datetime(?2,'+0 seconds')=?2 AND ?1<=date(?2) AND ?2<=datetime('now'),0)",params![day,at],|r|r.get(0)).map_err(err)?,"Ungültiges Arbeits- oder Erfassungsdatum")?;
        let task = feld(t, "taskId")?;
        let unit = feld(t, "unit")?;
        feld(t, "description")?;
        need(
            task == t["taskId"] && unit == t["unit"],
            "Vorgang und Einheit auf Leerzeichen prüfen",
        )?;
        let amount = t["quantity"]
            .as_f64()
            .filter(|n| *n > 0.0 && *n < 10000000.0)
            .ok_or("Menge außerhalb des zulässigen Bereichs")?;
        let total = tasks
            .entry(task.to_owned())
            .or_insert_with(|| json!({"milli":0,"unit":"","min":0,"nacharbeit":0}));
        let kind = feld(t, "kind")?;
        need(
            t["kind"] == kind
                && (kind == "interruption"
                    || ["endDate", "breakDate", "breakStartUtc"]
                        .iter()
                        .all(|k| t.get(*k).is_none())),
            "Endtag und Pausenlage gehören nur zu Unterbrechungen",
        )?;
        match kind {
            "work" => {
                let n = menge(feld(t, "measurement")?)?;
                need(
                    amount == n as f64 / 1000.0,
                    "Aufmaß und Leistungsmenge widersprechen sich",
                )?;
                need(
                    total["unit"] == "" || total["unit"] == unit,
                    "Unterschiedliche Leistungseinheiten am selben Vorgang",
                )?;
                total["unit"] = json!(unit);
                total["milli"] = json!(total["milli"].as_i64().unwrap() + n as i64);
            }
            "interruption" if unit == "min" => {
                let minutes = unterbrechung(db, t, day, at)?;
                need(
                    amount == minutes as f64,
                    "Unterbrechung widerspricht UTC-Zeiten und Pause",
                )?;
                total["min"] = json!(total["min"].as_i64().unwrap() + minutes);
            }
            "rework" if unit == "count" && amount == 1.0 => {
                total["nacharbeit"] = json!(total["nacharbeit"].as_i64().unwrap() + 1)
            }
            _ => return Err("Belegart, Menge oder Einheit unzulässig".into()),
        }
    }
    Ok(json!(tasks))
}

fn eingang(all: &mut Vec<V>, x: &V, q: &V, totals: V, source: &V) -> R<()> {
    nur(x, &["request", "result"])?;
    nur(
        &x["result"],
        &[
            "type",
            "baseRevision",
            "undoRef",
            "automaticApproval",
            "automaticPublication",
            "payload",
        ],
    )?;
    nur(
        &x["result"]["payload"],
        &[
            "fixtureOnly",
            "planHash",
            "drawing",
            "observation",
            "schedule",
        ],
    )?;
    let o = &x["result"]["payload"]["observation"];
    nur(
        o,
        &[
            "trail",
            "task",
            "due",
            "origin",
            "id",
            "at",
            "author",
            "room",
            "photo",
            "photo_name",
            "anchor",
            "mark",
            "audio",
            "transcript",
            "note",
            "target",
            "question",
            "answer",
            "comparison",
            "inspector",
            "proof",
            "closed",
        ],
    )?;
    let linked = |y: &V| {
        y["request"] == x["request"]
            || zeilen(y)
                .iter()
                .any(|e| zeilen(x).iter().any(|t| t["entryId"] == e["entryId"]))
    };
    let last = all.iter().rposition(linked);
    let mut reason = "";
    if let Some(i) = last {
        let prev = &all[i];
        if prev["request"] == x["request"] {
            need(
                !prev["cde"]["verlauf"].as_array().is_some_and(|events| {
                    events
                        .iter()
                        .any(|e| e["aktion"] == "terminbeleg" || e["aktion"] == "antwortdatei")
                }),
                "Nach Export ist eine neue SITE-Ausgabe erforderlich",
            )?;
        } else {
            need(
                prev["cde"]["firma"] == source["f"]
                    && prev["request"]["modelId"] == x["request"]["modelId"]
                    && prev["result"]["payload"]["drawing"] == x["result"]["payload"]["drawing"],
                "Korrektur gehört zu anderer Firma, anderem Modell oder Plan",
            )?;
        }
        let old = &prev["result"]["payload"]["observation"];
        need(
            !totals.is_null()
                && !zeilen(prev).is_empty()
                && ["id", "room", "photo"].iter().all(|k| o[*k] == old[*k]),
            "Auftrag bereits erfasst oder Aufnahme geändert",
        )?;
        need(
            zeilen(x).iter().any(|t| !zeilen(prev).contains(t)),
            "Doppelter SITE-Beleg",
        )?;
        reason = feld(q, "grund")?;
    }
    for t in zeilen(x) {
        for (i, y) in all.iter().enumerate() {
            for old in zeilen(y) {
                if old["entryId"] == t["entryId"] || old["versionId"] == t["versionId"] {
                    need(
                        (y["request"] == x["request"] || y["cde"]["firma"] == source["f"])
                            && old["entryId"] == t["entryId"]
                            && old["taskId"] == t["taskId"]
                            && old["kind"] == t["kind"]
                            && old["unit"] == t["unit"],
                        "Nachweis bereits anders zugeordnet",
                    )?;
                    if old["versionId"] == t["versionId"] {
                        need(
                            old == t && last.is_some_and(|n| zeilen(&all[n]).contains(t)),
                            "Version bereits verwendet oder verändert",
                        )?;
                    } else if Some(i) == last {
                        need(
                            t["recordedAt"].as_str() >= old["recordedAt"].as_str(),
                            "Ältere Belegversion",
                        )?;
                    }
                }
            }
        }
    }
    let mut item = x.clone();
    item["cde"] = json!({"firma":source["f"],"manifest":source["hash"],"zeit":jetzt(),"grund":reason,"vorgaenger":last,"summen":totals,"verlauf":[],"hash":hash(&serde_json::to_vec(x).map_err(err)?)});
    all.push(item);
    Ok(())
}

pub(super) fn bearbeiten(db: &Connection, all: &mut Vec<V>, q: &V, source: &V) -> R<V> {
    let op = feld(q, "op")?;
    if op == "frage" {
        let x = &q["antwort"];
        let totals = pruefen(db, x)?;
        eingang(all, x, q, totals, source)?;
        return Ok(json!({}));
    }
    let i = val(q, "i")?;
    let x = all.get(i).ok_or("Rückfrage fehlt")?;
    need(
        !all[i + 1..]
            .iter()
            .any(|e| e["request"] == x["request"] || e["cde"]["vorgaenger"] == i),
        "Neuere Belegrevision vorhanden",
    )?;
    let totals = pruefen(db, x)?;
    let x = &mut all[i];
    let original = json!({"request":x["request"],"result":x["result"]});
    let digest = hash(&serde_json::to_vec(&original).map_err(err)?);
    if x["cde"].is_null() {
        x["cde"] = json!({"hash":digest,"verlauf":[],"summen":totals});
    }
    need(x["cde"]["hash"] == digest, "Quelle des Belegs geändert")?;
    let mut event =
        json!({"zeit":jetzt(),"aktion":op,"manifest":source["hash"],"firma":source["f"]});
    let mut out = json!({});
    match op {
        "antwort" => {
            let text = feld(q, "text")?;
            x["antwort"] = json!({"text":text,"zeit":jetzt(),"wer":0});
            event["text"] = json!(text);
            if !totals.is_null() {
                let entscheid = feld(q, "entscheidung")?;
                need(
                    matches!(entscheid, "geprüft" | "zurückgegeben" | "offen"),
                    "Prüfergebnis fehlt",
                )?;
                if entscheid == "geprüft" {
                    need(
                        q["zuordnung"] == totals,
                        "Vorgänge, Mengen und Einheiten einzeln bestätigen",
                    )?;
                }
                x["cde"]["status"] = json!(entscheid);
                event["entscheidung"] = json!(entscheid);
            }
        }
        "antwortdatei" | "terminbeleg" => {
            feld(&x["antwort"], "text")?;
            need(
                totals.is_null() || matches!(txt(&x["cde"], "status"), "geprüft" | "zurückgegeben"),
                "Beleg noch offen",
            )?;
            out = original;
            if op == "antwortdatei" {
                out["antwort"] = x["antwort"].clone();
            } else {
                need(
                    !totals.is_null() && x["cde"]["status"] == "geprüft",
                    "Keine geprüften Leistungsbelege",
                )?;
                let o = &mut out["result"]["payload"]["observation"];
                o.as_object_mut().ok_or("Aufnahme fehlt")?.retain(|k, _| {
                    matches!(
                        k.as_str(),
                        "room" | "id" | "at" | "author" | "photo" | "question"
                    )
                });
                // Nur der fachliche Entwurf. Keine privaten Notizen, Aufgaben oder CDE-Historie.
                for t in out["result"]["payload"]["schedule"]["entries"]
                    .as_array_mut()
                    .ok_or("Belege fehlen")?
                {
                    if t["kind"] != "interruption" {
                        for k in ["startUtc", "endUtc", "breakMinutes"] {
                            t.as_object_mut().unwrap().remove(k);
                        }
                    }
                    if t["kind"] != "work" {
                        t.as_object_mut().unwrap().remove("measurement");
                    }
                }
                need(
                    serde_json::to_vec(&out).map_err(err)?.len() <= 8 * 1024 * 1024,
                    "SCHEDULE-Beleg über 8 MiB",
                )?;
            }
            event["hash"] = json!(hash(&serde_json::to_vec(&out).map_err(err)?));
        }
        _ => return Err("Prüfschritt fehlt".into()),
    }
    x["cde"]["verlauf"]
        .as_array_mut()
        .ok_or("Prüfverlauf fehlt")?
        .push(event);
    Ok(out)
}

#[cfg(test)]
#[test]
fn utc_nachtpause() -> R<()> {
    let db = Connection::open_in_memory().map_err(err)?;
    let t = json!({"date":"2026-12-16","startUtc":"23:30","endDate":"2026-12-17","endUtc":"01:15","breakDate":"2026-12-17","breakStartUtc":"00:15","breakMinutes":15});
    let check = |v: &V| unterbrechung(&db, v, "2026-12-16", "2026-12-17 01:15:00");
    assert_eq!(check(&t)?, 90);
    assert!(unterbrechung(&db, &t, "2026-12-16", "2026-12-17 01:14:59").is_err());
    let mut bad = t.clone();
    bad["breakStartUtc"] = json!("01:01");
    assert!(check(&bad).is_err());
    bad.as_object_mut().unwrap().remove("breakStartUtc");
    assert!(check(&bad).is_err());
    bad.as_object_mut().unwrap().remove("breakDate");
    assert_eq!(check(&bad)?, 90);
    bad["endDate"] = V::Null;
    assert!(check(&bad).is_err());
    bad.as_object_mut().unwrap().remove("endDate");
    assert!(check(&bad).is_err());
    Ok(())
}
