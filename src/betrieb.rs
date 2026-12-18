use super::*;

pub(super) fn schema(db: &Connection) -> R<()> {
    db.execute_batch("
 CREATE TABLE IF NOT EXISTS abgleich(n INTEGER PRIMARY KEY,buero INTEGER NOT NULL,eintrag TEXT NOT NULL);
 CREATE INDEX IF NOT EXISTS historie ON abgleich(buero,n);
 CREATE TABLE IF NOT EXISTS abschluss(projekt INTEGER PRIMARY KEY,digest TEXT NOT NULL);
 CREATE TRIGGER IF NOT EXISTS fest BEFORE UPDATE ON projekt WHEN EXISTS(SELECT 1 FROM abschluss WHERE projekt=OLD.id) BEGIN SELECT RAISE(ABORT,'Projekt abgeschlossen'); END;
 CREATE TRIGGER IF NOT EXISTS behalten BEFORE DELETE ON projekt WHEN EXISTS(SELECT 1 FROM abschluss WHERE projekt=OLD.id) BEGIN SELECT RAISE(ABORT,'Projekt abgeschlossen'); END;
 ").map_err(err)?;
    for table in ["abgleich", "abschluss"] {
        for action in ["UPDATE", "DELETE"] {
            db.execute_batch(&format!("CREATE TRIGGER IF NOT EXISTS {table}_{action} BEFORE {action} ON {table} BEGIN SELECT RAISE(ABORT,'Unveränderliche Ablage'); END;")).map_err(err)?;
        }
    }
    Ok(())
}

fn stand(db: &Connection, b: usize) -> R<V> {
    let raw: Option<String> = db
        .query_row(
            "SELECT eintrag FROM abgleich WHERE buero=? ORDER BY n DESC LIMIT 1",
            [b],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    match raw {
        Some(t) => serde_json::from_str(&t).map_err(err),
        None => Ok(json!({"stand":0,"firma":"","zuordnung":{}})),
    }
}
pub(super) fn erlaubt(db: &Connection, id: usize, wer: &str) -> R<()> {
    let b = db
        .query_row("SELECT buero FROM zuordnung WHERE projekt=?", [id], |r| {
            r.get(0)
        })
        .map_err(err)?;
    let v = stand(db, b)?;
    need(
        !v["zuordnung"]
            .as_object()
            .unwrap()
            .values()
            .any(|e| e["wer"] == wer && e["status"] != "active"),
        "CORE-Sperre im Büro. Zuerst Mitgliedschaft prüfen.",
    )
}

pub(super) fn core(db: &mut Connection, b: usize, actor: &str, q: &V) -> R<V> {
    let tx = db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(err)?;
    let old = stand(&tx, b)?;
    let mut rows=tx.prepare("SELECT p.id,p.version,json_extract(CAST(p.data AS TEXT),'$.name'),a.wer,json_extract(CAST(p.data AS TEXT),'$.r.firmen['||a.wer||'].name'),a.person FROM (SELECT projekt,wer,person FROM bindung UNION ALL SELECT projekt,wer,person FROM einladung UNION ALL SELECT projekt,wer,'lokal/'||projekt||'/'||wer FROM zugang) a JOIN projekt p ON p.id=a.projekt JOIN zuordnung z ON z.projekt=p.id WHERE z.buero=? ORDER BY p.id,a.wer,a.person").map_err(err)?;
    let access=rows.query_map([b],|r|Ok(json!({"id":r.get::<_,usize>(0)?,"version":r.get::<_,usize>(1)?,"projekt":r.get::<_,String>(2)?,"f":r.get::<_,usize>(3)?,"name":r.get::<_,String>(4)?,"wer":r.get::<_,String>(5)?}))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;
    drop(rows);
    let op = feld(q, "op")?;
    if op == "coreStand" {
        let mut stmt = tx
            .prepare("SELECT eintrag FROM abgleich WHERE buero=? ORDER BY n DESC")
            .map_err(err)?;
        let mut audit = vec![];
        let mut iter = stmt.query([b]).map_err(err)?;
        while let Some(r) = iter.next().map_err(err)? {
            let mut e: V =
                serde_json::from_str(&r.get::<_, String>(0).map_err(err)?).map_err(err)?;
            e.as_object_mut().unwrap().remove("zuordnung");
            audit.push(e);
        }
        return Ok(json!({"aktuell":old,"zugang":access,"verlauf":audit}));
    }
    need(
        q["stand"] == old["stand"] && q["buero"] == b,
        "Bürostand geändert. Neu laden.",
    )?;
    let mut map = old["zuordnung"].clone();
    let mut firma = old["firma"].clone();
    let mut changes = vec![];
    if op == "coreZurueck" {
        need(
            old["aktion"] == "coreAnwenden",
            "Kein rücknehmbarer Abgleich",
        )?;
        let raw: Option<String> = tx
            .query_row(
                "SELECT eintrag FROM abgleich WHERE buero=? ORDER BY n DESC LIMIT 1 OFFSET 1",
                [b],
                |r| r.get(0),
            )
            .optional()
            .map_err(err)?;
        let before = if let Some(t) = raw {
            serde_json::from_str::<V>(&t).map_err(err)?
        } else {
            json!({"firma":"","zuordnung":{}})
        };
        map = before["zuordnung"].clone();
        firma = before["firma"].clone();
        changes.push(json!({"zurueck":old["stand"]}));
    } else {
        let company = feld(q, "firma")?;
        need(
            company.len() <= 128 && (firma == "" || firma == company),
            "Abweichendes CORE-Büro",
        )?;
        firma = json!(company);
        let mut ids = std::collections::HashSet::new();
        for user in q["users"].as_array().ok_or("CORE-Liste fehlt")? {
            let id = feld(user, "id")?.to_ascii_lowercase();
            need(
                id.len() == 36
                    && id.bytes().enumerate().all(|(i, c)| {
                        if [8, 13, 18, 23].contains(&i) {
                            c == b'-'
                        } else {
                            c.is_ascii_hexdigit()
                        }
                    })
                    && ids.insert(id.clone()),
                "Ungültige oder doppelte CORE-ID",
            )?;
            let status = feld(user, "status")?;
            need(
                matches!(status, "active" | "inactive" | "pending"),
                "Unbekannter CORE-Status",
            )?;
            let wer = feld(user, "wer")?;
            let prev = map[&id].clone();
            need(
                if prev.is_null() {
                    access.iter().any(|a| a["wer"] == wer)
                        && !map.as_object().unwrap().values().any(|m| m["wer"] == wer)
                } else {
                    prev["wer"] == wer
                },
                "Identitätskonflikt oder Zugang geändert",
            )?;
            map[&id] = json!({"wer":wer,"status":status,"rolle":feld(user,"role")?});
            changes.push(json!({"id":id,"vorher":prev,"nachher":map[&id]}));
        }
        need(!changes.is_empty(), "Keine Zuordnung gewählt")?;
    }
    let locks: Vec<_> = access
        .iter()
        .filter(|a| {
            map.as_object()
                .unwrap()
                .values()
                .any(|m| m["wer"] == a["wer"] && m["status"] != "active")
        })
        .collect();
    let mut event = json!({"stand":val(&old,"stand")?+1,"aktion":op,"firma":firma,"zuordnung":map,"aenderungen":changes,"entzug":locks,"leitung":actor,"grund":feld(q,"grund")?,"buero":b,"quelle":q["quelle"]});
    let check = hash(&serde_json::to_vec(&(&event, &access)).map_err(err)?);
    if q["pruefung"].is_null() {
        return Ok(json!({"pruefung":check,"vorschau":event}));
    }
    need(q["pruefung"] == check, "Vorschau veraltet. Erneut prüfen.")?;
    event["zeit"] = json!(jetzt());
    for a in locks {
        let id = val(a, "id")?;
        let (v, mut p) = lesen(&tx, id)?;
        p.aktion(&tx, id, 0, 0, &json!({"op":"sperren","f":a["f"]}), true)?;
        p.journal.push(json!({"wer":0,"op":"CORE-Entzug","firma":a["f"],"zeit":jetzt(),"abgleich":event["stand"]}));
        speichern(&tx, id, v, &p)?;
    }
    tx.execute(
        "INSERT INTO abgleich(buero,eintrag) VALUES(?,?)",
        params![b, event.to_string()],
    )
    .map_err(err)?;
    tx.commit().map_err(err)?;
    Ok(event)
}

fn index(p: &Projekt) -> R<V> {
    need(p.gueltig(), "Archiv oder Original beschädigt")?;
    let r = &p.r;
    let mut gilt = vec![[None; 2]; r.plan.len()];
    for e in &r.log {
        let slot = &mut gilt[r.rev[e.rev].blatt][e.zweck];
        match e.aktion.as_str() {
            "Freigeben" if *slot != Some(e.rev) => *slot = Some(e.rev),
            "Zurückziehen" if *slot == Some(e.rev) && !e.grund.trim().is_empty() => *slot = None,
            "Zurückgeben" if *slot != Some(e.rev) && !e.grund.trim().is_empty() => {}
            _ => return Err("Entscheidungsfolge widersprüchlich".into()),
        }
    }
    need(
        r.plan.iter().zip(&gilt).all(|(b, g)| b.gilt == *g),
        "Gültigkeit widerspricht den Entscheidungen",
    )?;
    let originals=r.rev.iter().enumerate().map(|(i,t)|json!({"nr":r.plan[t.blatt].nr,"revision":t.label,"datei":p.dateien[i],"hash":t.digest,"bytes":t.datei.0.len(),"ausfuehrung":gilt[t.blatt][0]==Some(i),"fachpruefung":gilt[t.blatt][1]==Some(i)})).collect::<Vec<_>>();
    let mut open = 0;
    for (k, t) in r.pakete.iter().enumerate() {
        for f in &t.manifest.firmen {
            if r.status(k, *f) != 4 {
                open += 1;
            }
        }
    }
    Ok(
        json!({"originale":originals,"pakete":r.pakete.len(),"offen":open,"entscheidungen":r.log.len(),"arbeitsversionen":p.docs.len()}),
    )
}
pub(super) fn export(p: &Projekt) -> R<V> {
    let data = serde_json::to_string(p).map_err(err)?;
    Ok(json!({"format":"cde.archive/2","hash":hash(data.as_bytes()),"data":data,"index":index(p)?}))
}
pub(super) fn import(v: &V) -> R<Projekt> {
    let data = v["data"].as_str().ok_or("Archiv fehlt")?;
    need(
        hash(data.as_bytes()) == v["hash"],
        "Archivprüfwert weicht ab",
    )?;
    let p: Projekt = serde_json::from_str(data).map_err(err)?;
    let idx = index(&p)?;
    need(
        v["format"] == "cde.archive/1" || (v["format"] == "cde.archive/2" && idx == v["index"]),
        "Format oder Originalverzeichnis weicht ab",
    )?;
    Ok(p)
}
pub(super) fn schliessen(
    db: &Connection,
    id: usize,
    v: usize,
    p: &mut Projekt,
    q: &V,
    actor: &str,
) -> R<V> {
    let idx = index(p)?;
    need(idx["offen"] == 0, "Noch offene Empfangsbestätigungen")?;
    need(
        q["version"] == v && q["hash"] == export(p)?["hash"],
        "Stand geändert. Abschluss neu prüfen.",
    )?;
    for e in &mut p.site {
        sperre(e, "Projektabschluss");
    }
    for table in ["einladung", "bindung", "zugang"] {
        db.execute(&format!("DELETE FROM {table} WHERE projekt=?"), [id])
            .map_err(err)?;
    }
    p.verantwortung = 0;
    p.journal.push(json!({"op":"Abschluss","wer":0,"leitung":actor,"projekt":id,"version":v+1,"zeit":jetzt(),"grund":feld(q,"grund")?,"vorher":q["hash"]}));
    let out = export(p)?;
    speichern(db, id, v, p)?;
    db.execute(
        "INSERT INTO abschluss VALUES(?,?)",
        params![id, feld(&out, "hash")?],
    )
    .map_err(err)?;
    Ok(out)
}
