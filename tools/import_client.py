"""Verify pinned HearthstoneJSON inputs and produce a small, offline client delta.

Identity is matched by DBF, never by position or translated name. All old indices
survive. Only reviewed season roots, their definition links and the explicit
dependencies below receive rule fields; other differences are reported, not
silently imported into historical scripts. Raw client pool flags do not enable
cards. Run with --en FILE --zh FILE [--check]; gen_season uses the committed delta.
"""
import argparse
import hashlib
import json
from pathlib import Path

if __package__:
    from .gen_carddb import clean, set_texts, RACES
else:
    from gen_carddb import clean, set_texts, RACES

ROOT = Path(__file__).resolve().parents[1]
DOC = ROOT / "docs/patch_37_2"
MANIFEST = DOC / "client_258741.sources.json"
DELTA = DOC / "client_258741.delta.jsonl"
AUDIT = DOC / "client_258741.audit.json"
# Explicitly referenced generated entities, plus the old Deity definitions.
DEPENDENCIES = {130613, 130614, 132156, 132510, 130610, 134633, 132532, 134634,
                120900, 130713}  # Executable candidates; Naga spell roster unresolved.
APPEND = (135991, 136842, 136843, 137203, 137204)
LINKS = ("golden", "normal", "hero_power", "grants_hero_power", "spellcraft", "buddy")


def digest(b):
    return hashlib.sha256(b).hexdigest()


def identities(cards):
    return digest("".join(c["id"] + "\0" for c in cards).encode())


def read_verified(path, source):
    b = Path(path).read_bytes()
    assert len(b) == source["bytes"] and digest(b) == source["sha256"], "client input hash mismatch"
    rows = json.loads(b)
    assert len(rows) == source["records"], "client record count changed"
    result = {r["dbfId"]: r for r in rows}
    assert len(result) == len(rows), "duplicate client DBF"
    return result


def fields(en, zh, ids):
    """Client-owned scalar/text fields; no engine behavior or pool metadata."""
    assert en["id"] == zh["id"] and en["dbfId"] == zh["dbfId"]
    d = dict(name=en["name"], name_zh=zh["name"],
             atk=en.get("attack", 0), hp=en.get("health", 0),
             tier=en.get("techLevel", 0), cost=en.get("cost", 0),
             armor=en.get("armor", 0),
             races=[r for r in en.get("races", []) if r in RACES],
             text=clean(en.get("text", "")), text_zh=clean(zh.get("text", "")))
    set_texts(d)
    for field, client in (("golden", "battlegroundsPremiumDbfId"),
                          ("normal", "battlegroundsNormalDbfId")):
        if en.get(client):
            assert en[client] in ids, (en["id"], "missing linked definition", en[client])
            d[field] = ids[en[client]]
        else:
            d[field] = ""
    return d


def generate(base, en, zh, manifest):
    cards = base["cards"]
    prefix = manifest["preserved_prefix"]
    assert len(cards) == prefix["count"] and identities(cards) == prefix["ids_sha256"]
    assert set(en) == set(zh), "locales have different DBF sets"
    ids = {c["dbf"]: c["id"] for c in cards}
    assert set(ids) <= set(en), "existing engine DBF missing from client"
    assert not set(APPEND) & set(ids)
    ids.update({n: en[n]["id"] for n in APPEND})
    audit_ids = {i: r["id"] for i, r in en.items()}
    for r in en.values():
        for k in ("battlegroundsPremiumDbfId", "battlegroundsNormalDbfId"):
            if r.get(k):
                audit_ids.setdefault(r[k], f"UNIMPORTED_DBF_{r[k]}")
    audit_ids.update(ids)
    by_id = {c["id"]: c for c in cards}
    roots = [json.loads(l) for l in (DOC / "pool.roots.jsonl").read_text().splitlines()]
    scope = set(DEPENDENCIES) | {r["dbf"] for r in roots}
    while True:
        before = len(scope)
        for c in cards:
            if c["dbf"] in scope:
                scope.update(by_id[c[k]]["dbf"] for k in LINKS if c.get(k) in by_id)
        if len(scope) == before:
            break
    rows, deferred = [], []
    for c in cards:
        n = c["dbf"]
        assert en[n]["id"] == zh[n]["id"], "locale identity mismatch"
        update = {}
        if c["id"] != en[n]["id"]:
            update["aliases"] = sorted(set(c.get("aliases", [])) | {en[n]["id"]})
        # Historical constructed cards can refer to BG forms intentionally not
        # imported here. Preserve those names in the audit, but reject any such
        # dangling link in the fields that will actually be applied.
        link_ids = ids if n in scope else audit_ids
        d = fields(en[n], zh[n], link_ids)
        # Races are a set; don't churn the reviewed presentation order.
        if set(c["races"]) == set(d["races"]):
            d["races"] = c["races"]
        diff = {k: v for k, v in d.items() if c.get(k) != v}
        remove = [k for k in ("text_alt", "text_alt_zh") if k in c and k not in d]
        if n in scope:
            update.update(diff)
            if n in {130613, 130614}:
                assert not en[n].get("mechanics"), "review changed Tentacle keywords"
                update["keywords"] = []
            if n == 132510:
                update["deity_threshold"] = 3
        elif diff or remove:
            deferred.append(dict(dbf=n, id=c["id"], reason="outside reviewed season/dependency scope",
                                 differences={k: {"engine": c.get(k), "client": v} for k, v in diff.items()},
                                 absent_client_variants=remove))
        if update or (n in scope and remove):
            rows.append(dict(op="update", dbf=n, id=c["id"], fields=update,
                             remove=remove if n in scope else []))
    for n in APPEND:
        c = dict(id=ids[n], dbf=n, kind="spell" if en[n]["type"] == "SPELL" else "minion",
                 **fields(en[n], zh[n], ids), assoc=[], keywords=[], pools=[],
                 pool_tag=0, reachable=False)
        if n == 135991:
            assert en[n]["battlegroundsNormalDbfId"] == 132510
            c.update(keywords=["TAUNT", "DEATHRATTLE"], deity_threshold=3)
        rows.append(dict(op="append", dbf=n, id=c["id"], fields=c))
    root_dbfs = {r["dbf"] for r in roots}
    extra_flags = [dict(dbf=n, id=c["id"], name=c["name"],
                        duos_exclusive=c.get("isBattlegroundsDuosExclusive", False),
                        reason="raw flag is not a reviewed 37.2 roster change")
                   for n, c in en.items() if n not in root_dbfs and c.get("set") == "BATTLEGROUNDS"
                   and (c.get("isBattlegroundsPoolMinion") or c.get("isBattlegroundsPoolSpell"))]
    missing = [dict(dbf=n, id=c["id"], type=c["type"], name=c["name"])
               for n, c in en.items() if n not in ids and c.get("set") == "BATTLEGROUNDS"
               and c.get("type") in {"MINION", "SPELL", "BATTLEGROUND_SPELL"}]
    audit = dict(client_build="37.2.0.258741", existing_dbfs_verified=len(cards),
                 aliases_verified=sum(c["id"] != en[c["dbf"]]["id"] for c in cards),
                 refreshed_existing_definitions=len(scope), appended_dbfs=list(APPEND),
                 deferred_fields=deferred, unreviewed_pool_flags=extra_flags,
                 other_missing_gameplay_definitions=missing)
    return rows, audit


def apply_client(result):
    manifest = json.loads(MANIFEST.read_text())
    b = DELTA.read_bytes()
    assert digest(b) == manifest["delta_sha256"], "client delta changed without provenance"
    cards = result["cards"]
    prefix = manifest["preserved_prefix"]
    assert len(cards) == prefix["count"] and identities(cards) == prefix["ids_sha256"]
    by_dbf = {c["dbf"]: c for c in cards}
    for row in map(json.loads, b.splitlines()):
        if row["op"] == "append":
            assert row["dbf"] not in by_dbf, "duplicate client append"
            c = row["fields"]
            assert c["id"] == row["id"] and c["dbf"] == row["dbf"]
            cards.append(c)
            by_dbf[row["dbf"]] = c
        else:
            assert row["op"] == "update"
            c = by_dbf[row["dbf"]]
            assert c["id"] == row["id"], "client update changed stable identity"
            assert not {"pools", "season_pools", "id", "dbf"} & row["fields"].keys()
            c.update(row["fields"])
            for k in row["remove"]:
                c.pop(k, None)
    result["meta"].update(count=len(cards), client_version=manifest["client_build"],
                          hsdata_commit=manifest["hsdata_commit"],
                          client_delta_sha256=manifest["delta_sha256"],
                          source="frozen baseline + reviewed 37.2 overlay + pinned client delta; see client_258741.sources.json",
                          preview_definitions="Client identities verified; seasonal membership and uncertain rules reviewed separately")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--en", type=Path, required=True)
    p.add_argument("--zh", type=Path, required=True)
    p.add_argument("--check", action="store_true")
    args = p.parse_args()
    manifest = json.loads(MANIFEST.read_text())
    en = read_verified(args.en, manifest["enUS"])
    zh = read_verified(args.zh, manifest["zhCN"])
    if __package__:
        from . import gen_season
    else:
        import gen_season
    rows, audit = generate(gen_season.build(include_client=False, reviewed_pools=False), en, zh, manifest)
    delta = "".join(json.dumps(r, ensure_ascii=False, separators=(",", ":")) + "\n" for r in rows)
    report = json.dumps(audit, ensure_ascii=False, indent=2) + "\n"
    if args.check:
        assert DELTA.read_text() == delta and digest(delta.encode()) == manifest["delta_sha256"], "stale client delta"
        assert AUDIT.read_text() == report and digest(report.encode()) == manifest["audit_sha256"], "stale audit"
    else:
        DELTA.write_text(delta)
        AUDIT.write_text(report)
        manifest.update(delta_sha256=digest(delta.encode()), audit_sha256=digest(report.encode()))
        MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
    print(f"Client 258741: {len(en)} records per locale; {len(rows)} delta rows; {len(APPEND)} appended definitions")


if __name__ == "__main__":
    main()
