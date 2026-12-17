//! Synchronisierte Arbeitsdateien und getrennte, schreibgeschützte Planstände.
use crate::register::{hash, jetzt, Inhalt, Register};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};
type R<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn need(ok: bool, msg: &str) -> R<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn safe(s: &str) -> bool {
    let base = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    !s.is_empty()
        && s.len() <= 150
        && !s.starts_with(['.', ' ', '~'])
        && !s.ends_with(['.', ' '])
        && !s.contains(['/', ':', '\\', '*', '?', '"', '<', '>', '|'])
        && !s.chars().any(char::is_control)
        && !matches!(base.as_str(), "CON" | "PRN" | "NUL" | "AUX")
        && !(base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")))
        && !s.to_ascii_lowercase().ends_with(".kplan")
}
fn valid(path: &str) -> bool {
    path.len() <= 600 && path.contains('/') && path.split('/').all(safe)
}
#[derive(Serialize, Deserialize)]
pub struct Datei {
    pub name: String,
    pub bytes: Option<Inhalt>,
    digest: String,
    wer: usize,
    zeit: u64,
}
impl Datei {
    pub fn pruefen(&self, r: &Register) -> bool {
        valid(&self.name)
            && self.wer < r.firmen.len()
            && self.bytes.as_ref().map(|b| hash(&b.0)).unwrap_or_default() == self.digest
    }
    pub fn erlaubt(r: &Register, a: usize, name: &str, write: bool) -> bool {
        let o = name.split('/').next().unwrap_or("");
        let f = &r.firmen[a];
        valid(name)
            && (a == 0
                || (f.rolle < 4
                    && (!write || f.rolle == 1)
                    && f.ordner.iter().any(|(n, b)| n == o && b[1])))
    }
    pub fn liste(files: &[Self], r: &Register, a: usize) -> V {
        json!(files.iter().enumerate().filter(|(_,d)|Self::erlaubt(r,a,&d.name,false)).map(|(i,d)|json!({"n":i,"name":d.name,"hash":d.digest,"zeit":d.zeit,"wer":r.firmen[d.wer].name,"write":Self::erlaubt(r,a,&d.name,true)})).collect::<Vec<_>>())
    }
    pub fn speichern(files: &mut Vec<Self>, r: &Register, a: usize, q: &V) -> R<V> {
        let name = q["name"].as_str().ok_or("Dateipfad fehlt")?;
        need(
            Self::erlaubt(r, a, name, true),
            "Dateiname oder Schreibrecht für diesen Arbeitsordner fehlt",
        )?;
        let mut prev = V::Null;
        for (i, t) in files.iter().enumerate() {
            if t.name.to_lowercase() == name.to_lowercase() {
                need(t.name == name, "Schreibweise des Dateinamens weicht ab")?;
                prev = json!(i)
            }
        }
        need(
            q["basis"] == prev,
            "Dateikonflikt. Stand erneut abgleichen.",
        )?;
        let bytes = if q["archivieren"] == true {
            need(!prev.is_null(), "Datei fehlt")?;
            None
        } else {
            let data: Inhalt = serde_json::from_value(q["bytes"].clone()).map_err(err)?;
            need(data.0.len() <= 32 << 20, "Datei größer als 32 MiB")?;
            Some(data)
        };
        let digest = bytes.as_ref().map(|b| hash(&b.0)).unwrap_or_default();
        let n = files.len();
        files.push(Self {
            name: name.into(),
            bytes,
            digest,
            wer: a,
            zeit: jetzt(),
        });
        Ok(json!({"n":n}))
    }
}
struct Client {
    url: String,
    id: usize,
    root: PathBuf,
    db: rusqlite::Connection,
}
fn link(m: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    m.is_symlink()
}
fn ordner(path: &Path) -> R<()> {
    if !path.exists() {
        fs::create_dir(path).map_err(err)?
    }
    let m = fs::symlink_metadata(path).map_err(err)?;
    need(
        m.is_dir() && !link(&m),
        "Verknüpfte Ordner sind für den Abgleich gesperrt",
    )
}
fn lokal(path: &Path) -> R<Option<Vec<u8>>> {
    let meta = match fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        x => x.map_err(err)?,
    };
    need(
        meta.is_file() && !link(&meta) && meta.len() <= 32 << 20,
        "Nur reguläre Dateien bis 32 MiB",
    )?;
    Ok(Some(fs::read(path).map_err(err)?))
}
fn scan(root: &Path, rel: &str, paths: &mut BTreeSet<String>) -> R<()> {
    for e in fs::read_dir(root.join(rel)).map_err(err)? {
        let e = e.map_err(err)?;
        let Some(n) = e.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !safe(&n) || link(&fs::symlink_metadata(e.path()).map_err(err)?) {
            continue;
        }
        let path = if rel.is_empty() {
            n
        } else {
            format!("{rel}/{n}")
        };
        if e.path().is_dir() && path.len() < 600 {
            scan(root, &path, paths)?
        } else if valid(&path) && e.path().is_file() {
            paths.insert(path);
        }
    }
    Ok(())
}
impl Client {
    fn api(&self, op: &str, mut q: V) -> R<V> {
        q["op"] = json!(op);
        q["id"] = json!(self.id);
        if q["z"].is_null() {
            q["z"] = json!(1)
        }
        let mut c = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" })
            .args([
                "-q",
                "--globoff",
                "--silent",
                "--show-error",
                "--connect-timeout",
                "8",
                "--max-time",
                "120",
                "--variable",
                "%CDE_SYNC_KEY",
                "--expand-header",
                "Authorization: Bearer {{CDE_SYNC_KEY}}",
                "-H",
                "Content-Type: application/json",
                "--data-binary",
                "@-",
                "--url",
                &format!("{}/api", self.url),
            ])
            .env_remove("CDE_ADMIN_KEY")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(err)?;
        c.stdin
            .take()
            .unwrap()
            .write_all(q.to_string().as_bytes())
            .map_err(err)?;
        let out = c.wait_with_output().map_err(err)?;
        need(
            out.status.success(),
            "Offline · lokale Änderungen bleiben erhalten",
        )?;
        let v: V = serde_json::from_slice(&out.stdout).map_err(err)?;
        if v["denied"] == true || v["error"] == "Projektzugriff entzogen" {
            return Err("KIONOV-Zugriff beendet".into());
        }
        if let Some(e) = v["error"].as_str() {
            return Err(e.into());
        }
        Ok(v)
    }
    fn path(&self, rel: &str) -> R<PathBuf> {
        need(valid(rel), "Ungültiger Synchronisationspfad")?;
        let mut path = self.root.clone();
        let mut parts = rel.split('/').peekable();
        while let Some(n) = parts.next() {
            path.push(n);
            if parts.peek().is_some() {
                ordner(&path)?
            }
        }
        Ok(path)
    }
    fn save(&self, rel: &str, n: usize, h: &str) -> R<()> {
        self.db
            .execute(
                "INSERT OR REPLACE INTO stand VALUES(?1,?2,?3)",
                rusqlite::params![rel, n, h],
            )
            .map_err(err)?;
        Ok(())
    }
    fn copy(&self, rel: &str, bytes: &[u8]) -> R<()> {
        let path = self.path(rel)?;
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(path)
            .map_err(err)?;
        f.write_all(bytes).and_then(|_| f.sync_all()).map_err(err)
    }
    fn abgleich(&self, rel: &str, remote: Option<&V>, v: &mut usize, plan: bool) -> R<()> {
        use rusqlite::OptionalExtension;
        let path = self.path(rel)?;
        let prev: Option<(usize, String)> = self
            .db
            .query_row("SELECT n,digest FROM stand WHERE name=?", [rel], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()
            .map_err(err)?;
        let local = lokal(&path)?;
        let h = local.as_ref().map(|b| hash(b)).unwrap_or_default();
        let before = prev.as_ref().map(|p| p.1.as_str()).unwrap_or_default();
        let online = remote.and_then(|t| t["hash"].as_str()).unwrap_or_default();
        let n = remote.and_then(|t| t["n"].as_u64()).map(|n| n as usize);
        if h == online {
            if let Some(n) = n {
                self.save(rel, n, online)?
            }
            return Ok(());
        }
        if n.is_none() && prev.is_some() {
            return Err("Kein sichtbarer Stand. Lokale Kopie bleibt unangetastet.".into());
        }
        let changed = n != prev.as_ref().map(|x| x.0);
        if !plan && !changed && h != before {
            if h.is_empty() && env::var("CDE_SYNC_ARCHIVE").as_deref() != Ok("1") {
                return Err("Lokal entfernt. Online unverändert.".into());
            }
            let t=self.api("syncPut",json!({"version":*v,"basis":n,"name":&rel[7..],"bytes":local.map(|b|Inhalt(b.into())),"archivieren":h.is_empty()}))?;
            *v += 1;
            let idx = t["n"].as_u64().ok_or("Versionsbeleg fehlt")? as usize;
            self.save(rel, idx, &h)?;
            println!("Hochgeladen · {rel}");
            return Ok(());
        }
        let n = n.ok_or("Online-Datei fehlt")?;
        let data = if online.is_empty() {
            None
        } else {
            let file = if plan {
                self.api("datei", json!({"j":n,"z":0}))?
            } else {
                self.api("syncGet", json!({"n":n}))?
            };
            let b: Inhalt = serde_json::from_value(file["bytes"].clone()).map_err(err)?;
            need(hash(&b.0) == online, "Prüfwert weicht ab")?;
            Some(b)
        };
        if !h.is_empty() && h != before {
            if let Some(b) = data {
                let alt = format!("Konflikte/{n}/{rel}");
                if !self.path(&alt)?.exists() {
                    self.copy(&alt, &b.0)?
                }
            }
            return Err("Lokale Änderung erhalten. Online-Stand unter Konflikte prüfen.".into());
        }
        if h.is_empty() && !before.is_empty() && !plan && changed && !online.is_empty() {
            if let Some(b) = &data {
                let alt = format!("Konflikte/{n}/{rel}");
                if !self.path(&alt)?.exists() {
                    self.copy(&alt, &b.0)?
                }
            }
            return Err("Lokal gelöscht, online geändert. Kopie unter Konflikte prüfen.".into());
        }
        if !h.is_empty() {
            let backup = self.path(&format!("Verlauf/{}-{}/{rel}", jetzt(), n))?;
            need(!backup.exists(), "Sicherung existiert schon")?;
            fs::rename(&path, &backup).map_err(err)?;
            if hash(&fs::read(&backup).map_err(err)?) != h {
                if !path.exists() {
                    fs::rename(backup, &path).map_err(err)?
                }
                return Err("Zwischenzeitlich bearbeitet".into());
            }
        }
        if let Some(b) = data {
            self.copy(rel, &b.0)?
        }
        self.save(rel, n, online)?;
        println!("Heruntergeladen · {rel}");
        Ok(())
    }
    fn lauf(&self) -> R<()> {
        ordner(&self.root.join("Arbeit"))?;
        let status = self.api("syncStatus", json!({}))?;
        let mut version = status["version"]
            .as_u64()
            .ok_or("Dienst nicht kompatibel")? as usize;
        let mut paths = BTreeSet::new();
        let mut latest = BTreeMap::new();
        for d in status["docs"].as_array().ok_or("Arbeitsordner fehlt")? {
            let name = format!("Arbeit/{}", d["name"].as_str().ok_or("Pfad fehlt")?);
            paths.insert(name.clone());
            latest.insert(name, d);
        }
        scan(&self.root, "Arbeit", &mut paths)?;
        let mut errors = 0;
        for path in paths {
            if let Err(e) = self.abgleich(&path, latest.get(&path).copied(), &mut version, false) {
                if e == "KIONOV-Zugriff beendet" {
                    return Err(e);
                }
                eprintln!("{path} · {e}");
                errors += 1
            }
        }
        let mut published = BTreeSet::new();
        for t in status["plaene"].as_array().ok_or("Planliste fehlt")? {
            let name = t["datei"].as_str().ok_or("Name fehlt")?;
            if !safe(name) {
                errors += 1;
                continue;
            }
            let rel = format!("Ausgaben/{}/{}", t["blatt"], name);
            published.insert(rel.clone());
            if let Err(e) = self.abgleich(&rel, Some(t), &mut version, true) {
                if e == "KIONOV-Zugriff beendet" {
                    return Err(e);
                }
                eprintln!("{rel} · {e}");
                errors += 1
            }
        }
        let mut stmt = self
            .db
            .prepare("SELECT name FROM stand WHERE name LIKE 'Ausgaben/%'")
            .map_err(err)?;
        let old = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        for rel in old {
            if published.contains(&rel) {
                continue;
            }
            let src = self.path(&rel)?;
            if lokal(&src)?.is_some() {
                let dst = self.path(&format!("Nicht-aktuell/{}/{rel}", jetzt()))?;
                need(!dst.exists(), "Ziel existiert bereits")?;
                fs::rename(src, dst).map_err(err)?;
            }
            self.db
                .execute("DELETE FROM stand WHERE name=?", [rel])
                .map_err(err)?;
        }
        need(errors == 0, "Offene Synchronisationskonflikte")
    }
}
pub fn start(root: PathBuf, einmal: bool) -> R<()> {
    let url = env::var("CDE_SYNC_URL")
        .map_err(|_| "CDE_SYNC_URL fehlt")?
        .trim_end_matches('/')
        .to_string();
    need(
        (url.starts_with("https://") || url.starts_with("http://127.0.0.1:"))
            && !url.contains(['@', '?', '#', '{', '}', '\\'])
            && !url.chars().any(char::is_whitespace),
        "HTTPS-Adresse oder lokaler Dienst erforderlich",
    )?;
    let key = env::var("CDE_SYNC_KEY").map_err(|_| "CDE_SYNC_KEY fehlt")?;
    need(
        key.len() >= 32 && !key.chars().any(char::is_control),
        "Schlüssel ungültig",
    )?;
    let id = env::var("CDE_SYNC_PROJECT")
        .map_err(|_| "CDE_SYNC_PROJECT fehlt")?
        .parse::<usize>()
        .map_err(err)?;
    ordner(&root)?;
    let index = root.join(".kionov.sqlite");
    if !index.exists() {
        need(
            fs::read_dir(&root).map_err(err)?.next().is_none(),
            "Erstverbindung benötigt einen leeren Ordner",
        )?
    } else {
        need(
            !link(&fs::symlink_metadata(&index).map_err(err)?),
            "Verknüpfung nicht zulässig",
        )?
    }
    let db = rusqlite::Connection::open(index).map_err(err)?;
    db.execute_batch("PRAGMA locking_mode=EXCLUSIVE;CREATE TABLE IF NOT EXISTS profil(id INTEGER PRIMARY KEY,bezug TEXT);CREATE TABLE IF NOT EXISTS stand(name TEXT PRIMARY KEY,n INTEGER,digest TEXT);").map_err(err)?;
    let c = Client { url, id, root, db };
    let identity = if key.starts_with("cdesync_") {
        let info = c.api("profil", json!({}))?;
        info["profil"]
            .as_str()
            .filter(|s| s.starts_with("sha256:") && s.len() == 71)
            .ok_or("Keine bestätigte KIONOV-Identität")?
            .to_owned()
    } else {
        hash(key.as_bytes())
    };
    let bind = hash(format!("{}/{id}/{identity}", c.url).as_bytes());
    let db = &c.db;
    db.execute("INSERT OR IGNORE INTO profil VALUES(1,?)", [&bind])
        .map_err(err)?;
    let saved: String = db
        .query_row("SELECT bezug FROM profil WHERE id=1", [], |row| row.get(0))
        .map_err(err)?;
    need(
        bind == saved,
        "Anderer Zugang oder anderes Projekt. Neuen leeren Ordner wählen.",
    )?;
    ordner(&c.root.join("Arbeit"))?;
    loop {
        let result = c.lauf();
        if einmal || matches!(&result,Err(e) if e=="KIONOV-Zugriff beendet") {
            return result;
        }
        match result {
            Err(e) => eprintln!("{e}"),
            Ok(()) => println!("Aktuell · {}", jetzt()),
        }
        std::thread::sleep(Duration::from_secs(30));
    }
}
