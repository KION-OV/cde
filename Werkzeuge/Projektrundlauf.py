"""Lokaler Integrationstest mit rein synthetischem Format-2-Projekt. Keine Übertragung."""
import datetime
import hashlib
import json
import os
import re
import secrets
import socket
import sqlite3
import struct
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXE = Path(sys.argv[1]).resolve()
OUTPUT = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else None


def digest(b):
    return hashlib.sha256(b).hexdigest()


def feed(b):
    return struct.pack("<Q", len(b)) + b


def fixture(path):
    # Die eingecheckte Leseprobe definiert den Minimalumfang.
    code = (ROOT / "src/kplan.rs").read_text(encoding="utf-8")
    project, obj = [re.search('let ' + k + '=br#"(.*?)"#', code)[1].encode() for k in ("project", "obj")]
    project = project.replace(b"LOCAL-1", b"SYNTHETISCH-CDE-SITE").replace(b"Leseprobe", b"Testbau CDE SITE")
    row = feed(b"item/1") + struct.pack("<II", 0, 1) + feed(b"WALL") + feed(b"") + feed(obj)
    content = digest(b"KIONOV.plan/2/content\0" + feed(project) + struct.pack("<Q", 1) + row)
    rev = digest(b"KIONOV.plan/2/revision\0" + struct.pack("<Q", 1) + content.encode() + struct.pack("<QQQ", 1, 1, 0))
    db = sqlite3.connect(path)
    db.execute("PRAGMA application_id=0x4b504c4e")
    db.execute("PRAGMA user_version=2")
    for ddl in re.findall(r'"(CREATE TABLE [^"]+)"', code)[:3]:
        db.execute(ddl)
    db.execute("INSERT INTO project VALUES(1,?)", [project])
    db.execute("INSERT INTO objects VALUES('item/1',0,1,'WALL',NULL,?)", [obj])
    db.execute("INSERT INTO revisions VALUES(1,'',?,?,1,1,0)", [content, rev])
    db.commit()
    db.close()
    return rev


def drawing():
    def chunk(t, b):
        return struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b))
    width, height = 600, 360
    pixels = bytearray()
    for y in range(height):
        pixels.append(0)
        for x in range(width):
            wall = 40 <= x <= 560 and 40 <= y <= 320 and (
                min(x - 40, 560 - x, y - 40, 320 - y) < 9 or (296 <= x <= 304 and not 210 < y < 266))
            pixels.extend((16, 27, 44) if wall else (223, 244, 246) if x < 296 and 50 < x and 50 < y < 310 else (247, 248, 250))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)) +
            chunk(b"IDAT", zlib.compress(pixels)) + chunk(b"IEND", b""))


def run(root):
    plan = root / "Testbau.kplan"
    rev = fixture(plan)
    img = drawing()
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    url = f"http://127.0.0.1:{port}"
    admin = secrets.token_hex(32)
    rights = root / "isoliert.txt"
    env = dict(os.environ, CDE_PORT=str(port), CDE_ADMIN_KEY=admin, KIONOV_SITE_RIGHTS=str(rights))
    env.pop("CDE_ADMIN_FILE", None)
    client = urllib.request.build_opener(urllib.request.ProxyHandler({}))

    def api(op, key=admin, deny=False, **kw):
        if "version" not in kw and op not in ("neu", "sicht", "liste"):
            kw["version"] = api("sicht", key)["version"]
        body = json.dumps(dict(id=1, z=0, op=op, **kw)).encode()
        req = urllib.request.Request(url + "/api", body, {"Authorization": "Bearer " + key, "Content-Type": "application/json"})
        try:
            with client.open(req, timeout=30) as resp:
                data = json.load(resp)
        except urllib.error.HTTPError as ex:
            if deny:
                return
            raise RuntimeError(json.load(ex)["error"]) from ex
        assert not deny, "Sperre fehlt bei " + op
        return data

    def sync(folder, fail=False, **options):
        result = subprocess.run([EXE, "--sync-once", root / folder], env=dict(env, CDE_SYNC_PROJECT="1", CDE_SYNC_URL=url, CDE_SYNC_KEY=admin, **options))
        assert result.returncode == (1 if fail else 0)

    proc = subprocess.Popen([EXE, "--serve", root / "test.sqlite"], env=env)
    try:
        for _ in range(150):
            try:
                client.open(url + "/health", timeout=1).close()
                break
            except OSError:
                time.sleep(.1)
        api("neu", name="Synthetischer Testbau")
        api("plan", bytes=plan.read_bytes().hex())
        api("blatt", nr="T-201", ordner="Statik", titel="Testgeschoss")
        keys = []
        for i, role in enumerate([3, 4], 1):
            api("person", name="Testperson " + str(i), rolle=role)
            keys.append(api("key", f=i)["key"])
            api("recht", f=i, ordner="Statik", bau=True)
        api("upload", i=0, label="A", datei="plan.png", bytes=img.hex())
        api("entscheid", keys[0], j=0, aktion="Freigeben")
        src = api("sicht")["quelle"]
        assert rev == src["digest"]
        fields = [src["projekt_id"], "testmodell", src["revision"], rev]
        snapshot = dict(projectId=fields[0], modelId=fields[1], revisionId=fields[2],
                        snapshotHash="sha256:" + digest(b"KIONOV.plan/2/handoff/1\0" + b"".join(feed(v.encode()) for v in fields)),
                        drawing="T-201", rooms=[dict(id="R1", name="Testraum links", level="EG"),
                                                dict(id="R2", name="Testraum rechts", level="EG")],
                        planHash="sha256:" + digest(img), kplanDigest=rev)
        raw = json.dumps(snapshot, ensure_ascii=False, indent=2) + "\n"

        def issue(**options):
            result = api("site", j=0, f=2, snapshot=raw, **options)
            m = json.loads(result["manifest"])
            assert m["snapshotFileHash"] == "sha256:" + digest(raw.encode())
            assert result["snapshot"] == raw and bytes.fromhex(result["png"]) == img
            assert m["request"]["snapshotHash"] == snapshot["snapshotHash"]
            assert result["hash"] == "sha256:" + digest(result["manifest"].encode())
            rights.write_text(result["hash"], encoding="utf-8")
            return result, m["request"]

        def reply(q):
            # Vertragsgegenstück zu SITE Book::exchange, ohne externen Versand.
            ob = dict(id="test1", target="Bauleitung", room="R1", anchor=[.2, .5], question="Wandanschluss prüfen?")
            return dict(request=q, result=dict(type="site.draft", baseRevision=fields[2],
                        undoRef=q["operationId"], automaticApproval=False, automaticPublication=False,
                        payload=dict(fixtureOnly=False, drawing="T-201", planHash=snapshot["planHash"], observation=ob)))

        first, q = issue()
        assert not json.loads(first["manifest"])["transfer"]
        api("frage", antwort=reply(q), deny=True)
        time.sleep(1.05)
        _, old = issue(transfer=True)
        api("siteEntzug", j=0, f=2, operationId=old["operationId"])
        api("frage", antwort=reply(old), deny=True)
        time.sleep(1.05)
        _, old = issue(transfer=True)
        api("recht", f=2, ordner="Statik", bau=False)
        api("site", j=0, f=2, snapshot=raw, transfer=True, deny=True)
        api("recht", f=2, ordner="Statik", bau=True)
        api("frage", antwort=reply(old), deny=True)
        time.sleep(1.05)
        final, q = issue(transfer=True)
        rights.write_text("", encoding="utf-8")
        api("frage", antwort=reply(q), deny=True)
        rights.write_text(final["hash"], encoding="utf-8")
        api("frage", antwort=reply(q))
        api("frage", antwort=reply(q), deny=True)
        if OUTPUT:
            OUTPUT.mkdir(exist_ok=True)
            for name, data in [("Testbau.kplan", plan.read_bytes()), ("plan.png", img),
                               ("snapshot.json", raw.encode()), ("manifest.json", final["manifest"].encode())]:
                with (OUTPUT / name).open("xb") as f:
                    f.write(data)
        print("SITE", final["hash"], q["operationId"], flush=True)
        api("antwort", i=0, text="Bestand prüfen")
        assert api("antwortdatei", i=0)["result"] == reply(q)["result"]
        time.sleep(1.05)
        source, order = issue(transfer=True)
        doc = reply(order)
        payload = doc["result"]["payload"]
        at = json.loads(source["manifest"])["fetchedAt"]
        ob = payload["observation"]
        ob.update(author="Team", at=at, photo="sha256:" + digest(img), note="Intern")
        # Vor 09:30 UTC liegt die letzte vollständig erfasste Tagschicht am Vortag.
        day = datetime.date.fromisoformat(at[:10])
        if at[11:16] < "09:30":
            day -= datetime.timedelta(days=1)
        def line(n, kind, amount, unit):
            return dict(entryId=str(n)*32, versionId=str(n+3)*32, taskId="V1",
                        observationId=ob["id"], date=day.isoformat(), kind=kind, description="Wand",
                        quantity=amount, unit=unit, photoHash=ob["photo"], recordedAt=at,
                        startUtc="08:00", endUtc="09:30", breakMinutes=10, measurement="2 x 3,25")
        work = line(1, "work", 6.5, "m²")
        stop = line(2, "interruption", 81, "min")
        payload["schedule"] = dict(schemaVersion="kionov.site-schedule/1", entries=[work, stop])
        api("frage", antwort=doc, deny=True)
        stop["quantity"] = 80
        api("frage", antwort=doc)
        api("frage", antwort=doc, grund="Doppelt", deny=True)
        api("terminbeleg", i=1, deny=True)
        totals = api("sicht")["fragen"][1]["cde"]["summen"]
        assert totals == {"V1": dict(milli=6500, min=80, unit="m²", nacharbeit=0)}
        api("antwort", i=1, text="Geprüft", entscheidung="geprüft", zuordnung=totals)
        assert api("antwortdatei", i=1)["result"] == doc["result"]
        evidence = api("terminbeleg", i=1)["result"]["payload"]
        assert "note" not in evidence["observation"] and "startUtc" not in evidence["schedule"]["entries"][0]
        api("terminbeleg", keys[1], i=1, deny=True)
        work.update(versionId="a"*32, measurement="2 x 3", quantity=6)
        api("frage", antwort=doc, grund="Aufmaß korrigiert", deny=True)
        time.sleep(1.05)
        source, order = issue(transfer=True)
        doc["request"] = order
        doc["result"]["undoRef"] = order["operationId"]
        api("frage", antwort=doc, grund="Aufmaß korrigiert")
        api("terminbeleg", i=1, deny=True)
        api("terminbeleg", i=2, deny=True)
        totals = api("sicht")["fragen"][2]["cde"]["summen"]
        assert totals["V1"]["milli"] == 6000
        api("antwort", i=2, text="Neu geprüft", entscheidung="geprüft", zuordnung=totals)
        api("siteEntzug", j=0, f=2, operationId=order["operationId"])
        api("antwortdatei", i=2, deny=True)
        api("terminbeleg", i=2, deny=True)
        print("SITE · 6,5 m² und 80 Minuten, Korrektur, Entzug OK")
        assert not {"endDate", "breakDate", "breakStartUtc"}.intersection(evidence["schedule"]["entries"][1])
        time.sleep(1.05)
        _, night_order = issue(transfer=True)
        night = reply(night_order)
        night_payload = night["result"]["payload"]
        night_payload["observation"].update(ob, id="Nacht-1")
        shift = line(3, "interruption", 90, "min")
        shift.update(observationId="Nacht-1", date="2026-12-16", startUtc="23:30",
                     endDate="2026-12-17", endUtc="01:15", breakMinutes=15,
                     breakDate="2026-12-17", breakStartUtc="00:15",
                     recordedAt="2026-12-17 01:15:00", measurement="")
        night_payload["schedule"] = dict(schemaVersion="kionov.site-schedule/1", entries=[shift])
        api("frage", antwort=night)
        totals = api("sicht")["fragen"][3]["cde"]["summen"]
        assert totals["V1"]["min"] == 90
        api("antwort", i=3, text="Nachtpause geprüft", entscheidung="geprüft", zuordnung=totals)
        assert api("antwortdatei", i=3)["result"] == night["result"]
        exported = api("terminbeleg", i=3)["result"]["payload"]["schedule"]["entries"][0]
        assert exported == {k: v for k, v in shift.items() if k != "measurement"}
        print("Nachtbeleg · 105 − 15 = 90 min, Pausenbeginn und Endtag erhalten")
        sync("A")
        local = root / "A/Arbeit/Statik/Tagebuch.txt"
        local.parent.mkdir(exist_ok=True)
        local.write_bytes(b"eins")
        sync("A")
        sync("B")
        remote = root / "B/Arbeit/Statik/Tagebuch.txt"
        assert remote.read_bytes() == b"eins"
        local.write_bytes(b"zwei")
        remote.write_bytes(b"drei")
        sync("A")
        sync("B", True)
        assert remote.read_bytes() == b"drei"
        assert next((root / "B/Konflikte").rglob("Tagebuch.txt")).read_bytes() == b"zwei"
        sync("B", CDE_SYNC_PATH="Arbeit/Statik/Tagebuch.txt", CDE_SYNC_CHOICE="online")
        assert remote.read_bytes() == b"zwei"
        moved = remote.rename(remote.with_name("Bericht.txt"))
        moved.write_bytes(b"vier")
        sync("B")
        sync("A")
        local_new = local.with_name("Bericht.txt")
        assert not local.exists() and local_new.read_bytes() == b"vier"
        local_new.unlink()
        moved.write_bytes(b"fuenf")
        sync("B")
        sync("A", True, CDE_SYNC_ARCHIVE="1")
        assert not local_new.exists()
        sync("A", CDE_SYNC_PATH="Arbeit/Statik/Bericht.txt", CDE_SYNC_CHOICE="lokal")
        sync("B")
        assert not moved.exists() and next((root / "B/Verlauf").rglob("Bericht.txt")).read_bytes() == b"fuenf"
        print("Zwei Ordner, Offlineänderung, Umbenennung und Löschkonflikt OK")
    finally:
        proc.terminate()
        proc.wait(timeout=10)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        run(Path(folder))
