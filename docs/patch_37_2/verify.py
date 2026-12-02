"""Read-only checks for this planning evidence, not 37.2 engine validation.

Run from any cwd: python3 docs/patch_37_2/verify.py
Optional: --sources /path/to/downloaded/raw/responses (names are sources.json response IDs).
"""
import argparse
import collections
import hashlib
from html.parser import HTMLParser
import json
from pathlib import Path
import re
import gzip
import sys
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def rows(name):
    return [json.loads(line) for line in (HERE / name).read_text().splitlines()]


class Text(HTMLParser):
    def __init__(self, text):
        super().__init__(convert_charrefs=True)
        self.parts = []
        self.feed(text or "")

    def handle_data(self, data):
        if data.strip():
            self.parts.append(data.strip())


def verify_refresh(source_dir):
    """Verify the append-only Nov 29 evidence without replacing earlier snapshots."""
    info = json.loads((HERE / "refresh_20261129.sources.json").read_text())
    for name, expected in info["artifacts"].items():
        data = (HERE / name).read_bytes()
        assert hashlib.sha256(data).hexdigest() == expected["sha256"], name
        assert len(data.decode().splitlines()) == expected["rows"], name
    cards = rows("refresh_20261129.cards.jsonl")
    by_dbf = {r["dbf"]: r for r in cards}
    assert len(cards) == len(by_dbf) == 25
    for locale in ["en_US", "zh_CN"]:
        normal, gold = (by_dbf[n][locale]["card"] for n in [123644, 123645])
        assert normal["battlegrounds"]["upgradeId"] == gold["id"]
        assert (gold["attack"], gold["health"], gold["battlegrounds"]["tier"]) == (8, 2, 4)
        image = next(s for s in info["sources"] if s["local_file"] == f"sparkbot-gold-{locale}.png")
        assert image["url"] == gold["battlegrounds"]["imageGold"]
        assert image["url"].endswith("/" + image["sha256"] + ".png")
    # Verify this historical claim against its immutable manifest, not today's
    # mutable pool ledger (later evidence can release additional roots).
    assert info["findings"]["remaining_quarantined"] == 13
    assert info["findings"]["released_roots"] == [123644]
    checked = 0
    if source_dir:
        raw = {}
        for source in info["sources"]:
            data = (source_dir / source["local_file"]).read_bytes()
            assert len(data) == source["bytes"], source["response_id"]
            assert hashlib.sha256(data).hexdigest() == source["sha256"], source["response_id"]
            if source["local_file"] in ["en_US.raw", "zh_CN.raw"]:
                raw[source["response_id"]] = {c["id"]: c for c in json.loads(data)["cards"]}
            checked += 1
        for row in cards:
            for locale in ["en_US", "zh_CN"]:
                part = row[locale]
                assert part["card"] == raw[part["source"]][row["dbf"]]
    return checked


def verify_december_refresh(source_dir):
    """Distinguish a refreshed query from newly published or resolved rules."""
    info = json.loads((HERE / "refresh_20261201.sources.json").read_text())
    for name, expected in info["artifacts"].items():
        data = (HERE / name).read_bytes()
        assert hashlib.sha256(data).hexdigest() == expected["sha256"], name
        assert len(data.decode().splitlines()) == expected["rows"], name
    current = {r["dbf"]: r for r in rows("refresh_20261201.cards.jsonl")}
    community_rows = rows("refresh_20261201.community.jsonl")
    community = {r["dbf"]: r["newCard"] for r in community_rows}
    assert len(community) == len(community_rows) == info["findings"]["community_records"] == 14
    prior = {r["dbf"]: r for r in rows("refresh_20261129.cards.jsonl")}
    reused = {r["dbf"]: r for r in rows("reuse.bg.details.jsonl")}
    assert len(current) == 27 and len(prior) == 25
    assert current.keys() - prior.keys() == {61932, 127762}
    for dbf, row in current.items():
        before = prior.get(dbf, reused.get(dbf))
        for locale in ["en_US", "zh_CN"]:
            assert row[locale]["card"] == before[locale]["card"], (dbf, locale)
    assert info["findings"]["quarantined_root_dbfs"] == [
        58535, 61930, 127761, 131694, 133104, 134613, 135874, 135876,
        135962, 135985, 136268, 136272, 136344,
    ]
    assert not info["findings"]["released_roots"]
    old_sources = json.loads((HERE / "refresh_20261129.sources.json").read_text())["sources"]
    old_hashes = {s["local_file"]: s["sha256"] for s in old_sources}
    for s in info["sources"]:
        if s["local_file"] in ["hsjson-index.raw", "hsjson-en.raw", "hsjson-zh.raw", "hsdata-head.raw"]:
            assert s["sha256"] == old_hashes[s["local_file"]], s["local_file"]
    checked = 0
    if source_dir:
        for s in info["sources"]:
            data = (source_dir / s["local_file"]).read_bytes()
            assert len(data) == s["bytes"] and hashlib.sha256(data).hexdigest() == s["sha256"], s["local_file"]
            if s["local_file"] in ["en_US.raw", "zh_CN.raw"]:
                locale = s["local_file"].removesuffix(".raw")
                raw = {c["id"]: c for c in json.loads(data)["cards"]}
                assert raw.keys() == current.keys()
                for dbf, row in current.items():
                    assert row[locale]["card"] == raw[dbf], (dbf, locale)
            if s["local_file"] == "community.raw":
                chunks = [json.loads(m[1]) for m in re.finditer(
                    r'self\.__next_f\.push\((\[.*?\])\)</script>', data.decode())]
                payload = "".join(c[1] for c in chunks if len(c) > 1 and isinstance(c[1], str))
                for dbf, card in community.items():
                    start = payload.index('{"id":' + str(dbf) + ',')
                    record, _ = json.JSONDecoder().raw_decode(payload[start:])
                    assert record["newCard"] == card, dbf
            checked += 1
        # The no-mode query must not be mistaken for a successful identity lookup.
        assert not json.loads((source_dir / "missing-unfiltered.raw").read_bytes())["cards"]
    return checked


def verify_client(source_dir):
    info = json.loads((HERE / "client_258741.sources.json").read_text())
    for name, key in [("client_258741.delta.jsonl", "delta_sha256"),
                      ("client_258741.audit.json", "audit_sha256")]:
        assert hashlib.sha256((HERE / name).read_bytes()).hexdigest() == info[key], name
    xml_info = info["xml_projection"]
    assert hashlib.sha256((HERE / xml_info["file"]).read_bytes()).hexdigest() == xml_info["sha256"]
    projected = rows(xml_info["file"])
    assert len(projected) == xml_info["rows"]
    review = json.loads((HERE / "pool.review.json").read_text())
    counts = collections.defaultdict(collections.Counter)
    for row in rows("pool.roots.jsonl"):
        counts[row["pool"]][row["status"]] += 1
    assert dict(counts) == review["counts"], "current review counts differ from ledger"
    assert sum(c.get("quarantined", 0) for c in counts.values()) == 7
    if not source_dir:
        return 0
    subprocess.run([sys.executable, str(ROOT / "tools/import_client.py"),
                    "--en", str(source_dir / "cards-en.raw"),
                    "--zh", str(source_dir / "cards-zh.raw"), "--check"], check=True)
    b = (source_dir / "CardDefs.Bacon.xml").read_bytes()
    assert len(b) == info["xml"]["bytes"] and hashlib.sha256(b).hexdigest() == info["xml"]["sha256"]
    tree = {int(e.get("ID")): e for e in ET.fromstring(b)}
    for row in projected:
        el = tree[row["dbf"]]
        assert el.get("CardID") == row["card_id"]
        tags = [{"element": t.tag, **t.attrib,
                 **({"enUS": t.findtext("enUS"), "zhCN": t.findtext("zhCN")}
                    if t.get("type") == "LocString" else {})} for t in el]
        assert tags == row["tags"], row["dbf"]
    return 3


def verify_live(source_dir):
    info = json.loads((HERE / "live_20261202.sources.json").read_text())
    assert info["banned_dbfs"] == [127401, 136304]
    assert info["unbanned_dbfs"] == [64062, 127109]
    ledger = {r["dbf"]: r for r in rows("pool.roots.jsonl")}
    for n in info["banned_dbfs"]:
        assert ledger[n]["status"] == "quarantined"
        assert ledger[n]["issues"] == ["official_ban_2026_12_01:E48"]
    for n in info["unbanned_dbfs"]:
        assert ledger[n]["status"] == "available_preview"
    if not source_dir:
        return 0
    for s in info["sources"]:
        b = (source_dir / s["local_file"]).read_bytes()
        assert len(b) == s["bytes"] and hashlib.sha256(b).hexdigest() == s["sha256"]
        post = json.loads(b)["post_stream"]["posts"][0]
        assert (post["id"], post["version"], post["updated_at"]) == (s["post_id"], s["post_version"], s["post_updated_at"])
        assert hashlib.sha256(post["cooked"].encode()).hexdigest() == s["cooked_sha256"]
        if s["response_id"] == "bans":
            line = next(l for l in post["cooked"].splitlines() if "December 1" in l)
            banned, unbanned = line.split("have been banned.")
            assert set(map(int, re.findall(r"/battlegrounds/(\d+)-", banned))) == {127401, 136304}
            assert set(map(int, re.findall(r"/battlegrounds/(\d+)-", unbanned))) == {64062, 127109}
            assert "have been unbanned" in unbanned
        else:
            assert "resummon multiple" in post["cooked"]
            assert "triggers off incorrect cards" in post["cooked"]
    return len(info["sources"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sources", type=Path)
    parser.add_argument("--images", type=Path, help="Optional official card images named <dbf>_en.png")
    parser.add_argument("--changed-images", type=Path, help="Optional corrected BG rework images")
    parser.add_argument("--reuse-images", type=Path, help="Optional returning-card images")
    parser.add_argument("--refresh-sources", type=Path, help="Optional Nov 29 raw responses and golden images")
    parser.add_argument("--december-sources", type=Path, help="Optional Dec 1 public-source responses")
    parser.add_argument("--client-sources", type=Path, help="Optional pinned 258741 en/zh JSON and CardDefs.Bacon.xml")
    parser.add_argument("--live-sources", type=Path, help="Optional Dec 2 official forum JSON responses")
    args = parser.parse_args()
    refresh_checked = verify_refresh(args.refresh_sources)
    december_checked = verify_december_refresh(args.december_sources)
    client_checked = verify_client(args.client_sources)
    live_checked = verify_live(args.live_sources)
    info = json.loads((HERE / "sources.json").read_text())
    raw_base = gzip.decompress((ROOT / info["baseline_file"]).read_bytes())
    assert hashlib.sha256(raw_base).hexdigest() == info["baseline_card_table_sha256"]
    old = json.loads(raw_base)["cards"]
    by_id = {c["id"]: c for c in old}
    assert len(old) == info["baseline_definitions"] == 3983
    for name, expected in info["artifacts"].items():
        data = (HERE / name).read_bytes()
        assert hashlib.sha256(data).hexdigest() == expected["sha256"], name
        assert len(data.decode().splitlines()) == expected["rows"], name
    cards, changes = rows("cards.preview.jsonl"), rows("changes.preview.jsonl")
    ids = {c["dbf"] for c in cards}
    assert len(ids) == len(cards) == info["counts"]["catalog_rows"] == 300
    assert not ids.intersection(c["dbf"] for c in old)
    assert len(changes) == info["counts"]["announcement_rows"] == 525
    assert len({r["ref"] for r in changes}) == len(changes)
    assert dict(collections.Counter(r["section"] for r in changes)) == info["counts"]["by_section"]
    assert sum(c["status"] == "preview" for c in cards) == 299
    assert [c["dbf"] for c in cards if c["status"] == "linked_id_only"] == [134534]
    assert sum(c["card_id"] is not None for c in cards) == 12
    manifest = json.loads((HERE / "preview_ids.json").read_text())
    original = {r["dbf"] for group in manifest["groups"].values() for r in group}
    assert len(original) == 158
    for group in manifest["groups"].values():
        for row in group:
            original.update(row[k] for k in ["golden_dbf", "hero_power_dbf"] if k in row)
    assert len(original) == 296
    assert ids - original == {105523, 105529, 136216, 136217}
    by_dbf = {c["dbf"]: c for c in cards}
    image_rows = rows("image_fields.jsonl")
    changed_rows = rows("changed.bg.details.jsonl")
    changed_images = rows("changed.bg.images.jsonl")
    reuse_rows = rows("reuse.bg.details.jsonl")
    reuse_images = rows("reuse.bg.images.jsonl")
    assert len({r["dbf"] for r in reuse_rows}) == len(reuse_rows) == 220
    assert len(rows("reuse.audit.jsonl")) == 222
    for r in reuse_images:
        assert r["url"].endswith("/" + r["sha256"] + ".png")
        if args.reuse_images:
            assert hashlib.sha256((args.reuse_images / f'{r["dbf"]}_en.png').read_bytes()).hexdigest() == r["sha256"]
    assert len({r["dbf"] for r in changed_rows}) == len(changed_rows) == 128
    for r in changed_images:
        assert r["url"].endswith("/" + r["sha256"] + ".png")
        if args.changed_images:
            data = (args.changed_images / f'{r["dbf"]}_en.png').read_bytes()
            assert hashlib.sha256(data).hexdigest() == r["sha256"]
    for image in image_rows:
        assert image["dbf"] in by_dbf
        assert image["locale"] == "en_US"
        assert re.fullmatch(r"[0-9a-f]{64}", image["sha256"])
        assert image["url"].endswith("/" + image["sha256"] + ".png")
        if args.images:
            blob = (args.images / f'{image["dbf"]}_en.png').read_bytes()
            assert hashlib.sha256(blob).hexdigest() == image["sha256"]
    assert by_dbf[136067]["golden_dbf"] == 136069
    assert by_dbf[136429]["races"] == ["BEAST", "UNDEAD"]
    for row in changes:
        # Same-name Heroes are not valid replacements for Deity entities.
        if len(row["baseline"]) == 1 and row["gallery_dbfs"]:
            assert row["gallery_dbfs"] == [row["baseline"][0]["dbf"]], row["ref"]
        for prior in row["baseline"]:
            c = by_id[prior["card_id"]]
            for key in ["dbf", "kind", "tier", "cost", "races", "pools", "reachable"]:
                assert prior[key] == c[key], (row["ref"], key)
            assert prior["attack"] == c["atk"] and prior["health"] == c["hp"]
            assert prior["golden_card_id"] == (c["golden"] or None)
            for ref in prior["code_refs"]:
                path, line = ref.rsplit(":", 1)
                assert path.startswith("crates/taverngym/src/") and int(line) > 0, ref
                # Historical source revisions are intentionally not distributed.
                # Only reference syntax is checked; do not claim historical line verification.
    source_count = 0
    if args.sources:
        raw = {}
        for source in info["sources"]:
            data = (args.sources / (source["response_id"] + ".raw")).read_bytes()
            assert hashlib.sha256(data).hexdigest() == source["sha256"], source["response_id"]
            if source["response_id"].startswith(("gallery_", "details_", "supplement_", "changed_bg_", "reuse_bg_")):
                raw[source["response_id"]] = {c["id"]: c for c in json.loads(data)["cards"]}
            source_count += 1
        for r in changed_rows + reuse_rows:
            for locale in ["en_US", "zh_CN"]:
                part = r[locale]
                assert part["card"] == raw[part["source"]][r["dbf"]]
                assert "battlegrounds" in part["card"]
        for r in changed_images + reuse_images:
            bg = raw[r["source"]][r["dbf"]]["battlegrounds"]
            assert r["url"] in [bg.get("image"), bg.get("imageGold")]
        for row in cards:
            if row["status"] == "linked_id_only":
                continue
            for locale, lang in [("en_US", "en"), ("zh_CN", "zh")]:
                c = raw[row["sources"][locale]][row["dbf"]]
                assert row["name_" + lang] == c["name"]
                assert row["text_" + lang] == " ".join(Text(c.get("text")).parts)
            c = raw[row["sources"]["en_US"]][row["dbf"]]
            for field in ["attack", "health", "armor"]:
                assert row[field] == c.get(field)
            bg = c.get("battlegrounds", {})
            assert row["tier"] == bg.get("tier")
            assert row["mana_cost"] == c.get("manaCost")
            assert row["golden_dbf"] == bg.get("upgradeId")
            assert row["hero_power_dbf"] == bg.get("heroPowerId")
            assert row["child_dbfs"] == c.get("childIds", [])
            race_ids = ([c["minionTypeId"]] if c.get("minionTypeId") else []) + c.get("multiTypeIds", [])
            assert row["minion_type_ids"] == race_ids
            assert row["races"] == [info["race_type_names"][str(i)] for i in race_ids]
            if row["card_id"]:
                evidence = row["card_id_evidence"]
                assert evidence["card_id"] == row["card_id"]
                assert f'_{row["card_id"]}_enUS_' in evidence["locator"]
                assert evidence["locator"] in (args.sources / "notes_en.raw").read_text()
        for image in image_rows:
            row = by_dbf[image["dbf"]]
            bg = raw[row["sources"]["en_US"]][image["dbf"]]["battlegrounds"]
            assert image["url"] in [bg.get("image"), bg.get("imageGold")]
    for doc in HERE.glob("*.md"):
        text = doc.read_text()
        text = re.sub(r"```.*?```", "", text, flags=re.S)
        defined = set(re.findall(r"^\[([^\]]+)\]:", text, re.M))
        used = set(re.findall(r"\[[^\]\n]+\]\[([^\]]+)\]", text))
        assert used <= defined, (doc.name, used - defined)
    print(json.dumps(dict(passed=True, scope="planning_evidence_only", definitions=300,
                         historical_source_lines_verified=False,
                         client_build="37.2.0.258741", client_sources_checked=client_checked,
                         live_sources_checked=live_checked,
                         december_records=27, december_sources_checked=december_checked,
                         refresh_records=25, refresh_sources_checked=refresh_checked,
                         full_preview_records=299, announcement_rows=525,
                         capacity_lower_bound=4283, raw_sources_checked=source_count,
                         image_records=len(image_rows),
                         corrected_rework_records=len(changed_rows),
                         corrected_rework_images=len(changed_images),
                         reuse_records=len(reuse_rows), reuse_images=len(reuse_images),
                         reuse_image_hashes_checked=len(reuse_images) if args.reuse_images else 0,
                         corrected_image_hashes_checked=len(changed_images) if args.changed_images else 0,
                         image_hashes_checked=len(image_rows) if args.images else 0)))


if __name__ == "__main__":
    main()
