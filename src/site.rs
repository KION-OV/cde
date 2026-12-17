//! Explizite lokale SITE-Ausgabe. Keine Änderung der unabhängigen SITE-Rechteliste.
use crate::{
    plan::Plan,
    register::{hash, Register},
};
use serde::Deserialize;
use serde_json::json;
use std::{collections::HashSet, fs, io::Write, path::Path};
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Snapshot {
    snapshot_hash: String,
    project_id: String,
    model_id: String,
    revision_id: String,
    drawing: String,
    rooms: Vec<Room>,
    plan_hash: String,
    kplan_digest: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Room {
    id: String,
    name: String,
    level: String,
}
fn fehler(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub fn png(png: &[u8]) -> Result<image::DynamicImage, String> {
    let mut reader =
        image::ImageReader::with_format(std::io::Cursor::new(png), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(12000);
    limits.max_image_height = Some(12000);
    limits.max_alloc = Some(192 << 20);
    reader.limits(limits);
    reader
        .decode()
        .map_err(|_| "Geeignete PNG-Ansicht fehlt".into())
}
pub fn export(
    p: &Plan,
    r: &Register,
    id: Option<usize>,
    f: usize,
    path: &str,
    ziel: &str,
) -> Result<String, String> {
    if !Path::new(path)
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= 4 << 20)
    {
        return Err("PLAN-Snapshot mit Raumliste fehlt oder überschreitet 4 MiB".into());
    }
    let raw = fs::read(path).map_err(fehler)?;
    let id = id.ok_or("Blatt wählen")?;
    let manifest = manifest(&p.bezug, r, Some(id), f, &raw, false)?;
    let png = &r.rev[id].datei.0;
    let dir = Path::new(ziel);
    fs::create_dir(dir).map_err(fehler)?;
    for (name, bytes) in [
        ("plan.png", png.as_ref()),
        ("snapshot.json", &raw),
        ("manifest.json", &manifest),
    ] {
        let file = dir.join(name);
        let mut out = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&file)
            .map_err(fehler)?;
        out.write_all(bytes)
            .and_then(|_| out.sync_all())
            .map_err(fehler)?;
        if fs::read(file).map_err(fehler)? != bytes {
            return Err("Wiederlesen fehlgeschlagen".into());
        }
    }
    Ok(format!(
        "SITE · 7 Tage · unabhängige Rechteprüfung erforderlich · {}",
        hash(&manifest)
    ))
}

pub fn manifest(
    quelle: &crate::plan::Bezug,
    r: &Register,
    id: Option<usize>,
    f: usize,
    raw: &[u8],
    transfer: bool,
) -> Result<Vec<u8>, String> {
    if raw.len() > 4 << 20 {
        return Err("Snapshot größer als 4 MiB".into());
    }
    if quelle.beispiel {
        return Err("Echter PLAN-Bezug fehlt. Testdaten bleiben lokal.".into());
    }
    let id = id.ok_or("Blatt mit PNG-Ansicht auswählen")?;
    let rev = &r.rev[id];
    let b = &r.plan[rev.blatt];
    if !r.recht(f, rev.blatt, 0) {
        return Err("Leserecht zur Ausführung fehlt".into());
    }
    if b.gilt[0] != Some(id)
        || !r
            .log
            .iter()
            .any(|e| e.rev == id && e.zweck == 0 && e.aktion == "Freigeben")
    {
        return Err("Ausdrückliche Freigabe zur Ausführung fehlt".into());
    }
    let png = &rev.datei.0;
    self::png(png)?;
    let s: Snapshot = serde_json::from_slice(&raw)
        .map_err(|e| format!("PLAN-Referenz und Raumliste prüfen · {e}"))?;
    if !s.snapshot_hash.strip_prefix("sha256:").is_some_and(|h| {
        h.len() == 64
            && h.bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
    }) {
        return Err("PLAN-SnapshotHash fehlt oder ungültig".into());
    }
    if s.project_id != quelle.projekt_id
        || s.kplan_digest != quelle.digest
        || s.drawing != b.nr
        || s.plan_hash != hash(png)
        || s.model_id.trim().is_empty()
        || s.revision_id.trim().is_empty()
    {
        return Err("PLAN-Referenz, Blattnummer oder Bildprüfwert weicht ab".into());
    }
    let mut ids = HashSet::from([&s.drawing]);
    let mut focus = vec![&s.drawing];
    if s.rooms.is_empty() {
        return Err("Raumliste fehlt".into());
    }
    for room in &s.rooms {
        if !ids.insert(&room.id)
            || [&room.id, &room.name, &room.level]
                .iter()
                .any(|v| v.trim().is_empty())
        {
            return Err("Raumliste unvollständig oder mehrdeutig".into());
        }
        focus.push(&room.id);
    }
    let db = rusqlite::Connection::open_in_memory().map_err(fehler)?;
    let (start, end, op): (String, String, String) = db
        .query_row(
            "SELECT datetime('now'),datetime('now','+7 days'),lower(hex(randomblob(16)))",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(fehler)?;
    let q = json!({"schemaVersion":"kionov.plan-handoff/1","source":"KIONOV.plan","appId":"site","projectId":s.project_id,"modelId":s.model_id,"revisionId":s.revision_id,"snapshotHash":s.snapshot_hash,"focus":focus,"scope":"releasedPackage","tool":"draftQuestion","operationId":op,"release":{"use":"construction","issue":format!("{} {} · {}",b.nr,rev.label,r.firmen[f].name),"via":"KIONOV.cde"}});
    let manifest=serde_json::to_vec_pretty(&json!({"request":q,"fetchedAt":start,"expiresAt":end,"allowed":true,"transfer":transfer,"snapshotFileHash":hash(&raw)})).map_err(fehler)?;
    if manifest.len() > 1 << 20 {
        return Err("Manifest größer als 1 MiB".into());
    }
    Ok(manifest)
}
pub fn auftrag(
    p: &Plan,
    r: &Register,
    path: &str,
    bezug: &str,
) -> Result<serde_json::Value, String> {
    let read = |s: &str| -> Result<Vec<u8>, String> {
        if !Path::new(s)
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() <= 4 << 20)
        {
            return Err("Auftrag oder bestätigter PLAN-Snapshot fehlt".into());
        }
        fs::read(s).map_err(fehler)
    };
    let q: serde_json::Value = serde_json::from_slice(&read(path)?).map_err(fehler)?;
    let s: Snapshot = serde_json::from_slice(&read(bezug)?).map_err(fehler)?;
    let hex = |h: &str| {
        h.len() == 64
            && h.bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
    };
    if p.bezug.beispiel
        || s.project_id != p.bezug.projekt_id
        || s.kplan_digest != p.bezug.digest
        || !s.snapshot_hash.strip_prefix("sha256:").is_some_and(hex)
        || s.model_id.trim().is_empty()
        || s.revision_id.trim().is_empty()
        || q["projectId"] != s.project_id
        || q["revisionId"] != s.revision_id
        || q["modelId"] != s.model_id
        || q["snapshotHash"] != s.snapshot_hash
    {
        return Err("Veralteter oder unvollständiger PLAN-Bezug".into());
    }
    if !q.as_object().is_some_and(|o| o.len() == 11)
        || q["appId"] != "cde"
        || q["scope"] != "drawingRegister"
        || q["tool"] != "prepareIssue"
        || q["schemaVersion"] != "kionov.plan-handoff/1"
        || q["source"] != "KIONOV.plan"
        || q["operationId"]
            .as_str()
            .is_none_or(|t| t.trim().is_empty())
    {
        return Err("Kein CDE-Auftrag".into());
    }
    if !r.plan.iter().enumerate().any(|(i, b)| {
        b.nr == s.drawing && r.neueste(i).is_some_and(|j| r.rev[j].digest == s.plan_hash)
    }) {
        return Err("Blatt oder Dateistand weicht vom bestätigten Snapshot ab".into());
    }
    let mut ids = HashSet::new();
    for t in q["focus"].as_array().ok_or("Fokus fehlt")? {
        let id = t.as_str().ok_or("Objektkennung fehlt")?;
        if id.trim().is_empty()
            || !ids.insert(id)
            || p.teile.iter().filter(|o| o.token == id).count()
                + r.plan.iter().filter(|b| b.nr == id).count()
                != 1
        {
            return Err(format!("Objekt {id} fehlt oder ist mehrdeutig"));
        }
    }
    Ok(q)
}

#[test]
fn site_paket() {
    let mut p = Plan::beispiel();
    p.bezug.beispiel = false;
    p.bezug.digest = "c".repeat(64);
    let mut r = Register::neu(true);
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(5, 5)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let id = r.eingang(1, 2, "D", png.into_inner()).unwrap();
    let dir = std::env::temp_dir().join(format!(
        "cde-site-{}-{}",
        std::process::id(),
        crate::register::jetzt()
    ));
    fs::create_dir(&dir).unwrap();
    let source = dir.join("input.json");
    let out = dir.join("paket");
    let s = json!({"projectId":p.bezug.projekt_id,"modelId":"m","revisionId":"r","snapshotHash":hash(b"plan"),"drawing":"T-201","rooms":[{"id":"R1","level":"EG","name":"Flur"}],"planHash":r.rev[id].digest,"kplanDigest":p.bezug.digest});
    fs::write(&source, s.to_string()).unwrap();
    let run = |r: &Register, f| {
        export(
            &p,
            r,
            Some(id),
            f,
            source.to_str().unwrap(),
            out.to_str().unwrap(),
        )
    };
    assert!(run(&r, 4).is_err());
    r.entscheiden(3, id, 0, "Freigeben", "").unwrap();
    assert!(run(&r, 6).is_err());
    run(&r, 4).unwrap();
    let m: serde_json::Value =
        serde_json::from_slice(&fs::read(out.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(m["request"]["snapshotHash"], s["snapshotHash"]);
    assert_eq!(
        m["snapshotFileHash"],
        hash(&fs::read(out.join("snapshot.json")).unwrap())
    );
    assert_eq!(
        s["planHash"],
        hash(&fs::read(out.join("plan.png")).unwrap())
    );
    for file in ["manifest.json", "plan.png", "snapshot.json"] {
        fs::remove_file(out.join(file)).unwrap()
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(out).unwrap();
    fs::remove_dir(dir).unwrap();
}
