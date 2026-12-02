"""Append public 37.2 preview definitions to a frozen, hashed 37.0.2 baseline.

No network or external content bundle is needed. `--check` is read-only. Pool
activation and rule overlays are separate reviewed inputs; incomplete preview
definitions must not silently enter a playable pool.
"""
import argparse
import gzip
import hashlib
import json
import re
from pathlib import Path

if __package__:
    from .gen_carddb import apply_overlay, render
else:
    from gen_carddb import apply_overlay, render

ROOT = Path(__file__).resolve().parents[1]
BASE_SHA256 = "7a02d10794cf80c56fa77b1dd235d49b892c8d3e31c2cf56887f696e2cf922a6"
PREVIEW = ROOT / "docs/patch_37_2/cards.preview.jsonl"
OUT = ROOT / "crates/taverngym/data/cards.json"
OVERLAY = ROOT / "tools/overlays/37.2.json"
POOL_REVIEW = ROOT / "docs/patch_37_2/pool.roots.jsonl"


def read_lines(path):
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]


def keywords(text):
    # keywordIds includes keywords merely mentioned in an effect (e.g. "gain
    # Divine Shield"). Only leading printed keywords are innate properties.
    result = []
    labels = {"Divine Shield": "DIVINE_SHIELD", "Taunt": "TAUNT", "Windfury": "WINDFURY",
              "Reborn": "REBORN", "Venomous": "VENOMOUS", "Resilient": "RESILIENT",
              "Magnetic": "MAGNETIC", "Stealth": "STEALTH"}
    rest = text.strip()
    while True:
        word = next((w for w in labels if re.match(re.escape(w) + r"(?:\W|$)", rest)), None)
        if word is None:
            break
        result.append(labels[word])
        rest = rest[len(word):].lstrip(" ,.\n")
    for label, name in [("Battlecry:", "BATTLECRY"), ("Deathrattle:", "DEATHRATTLE"),
                        ("Start of Combat:", "START_OF_COMBAT"), ("Rally:", "BACON_RALLY"),
                        ("Mission:", "MISSION"), ("Avenge (", "AVENGE"),
                        ("Activate (", "ACTIVATE")]:
        # Quoted granted effects are not hooks of the granting card.
        own = text.split('"', 1)[0]
        if label in own:
            result.append(name)
    if "Battlecry and Deathrattle:" in text:
        result.extend(["BATTLECRY", "DEATHRATTLE"])
    if "Battlecry and Rally:" in text:
        result.extend(["BATTLECRY", "BACON_RALLY"])
    if "Deathrattle and Rally:" in text:
        result.extend(["DEATHRATTLE", "BACON_RALLY"])
    # Combined trigger headers carry every listed hook, including Activate.
    if re.search(r"Battlecry and Activate \([^)]*\):", text):
        result.append("BATTLECRY")
    if "Battlecry, Deathrattle, and Rally:" in text:
        result.extend(["BATTLECRY", "DEATHRATTLE", "BACON_RALLY"])
    if "Discover" in text:
        result.append("DISCOVER")
    return sorted(set(result))


def build(*, include_client=True, reviewed_pools=True):
    baseline = gzip.decompress((ROOT / "tools/baselines/37.0.2.json.gz").read_bytes())
    assert hashlib.sha256(baseline).hexdigest() == BASE_SHA256, "frozen baseline changed"
    result = json.loads(baseline)
    original_ids = [c["id"] for c in result["cards"]]
    existing = {c["dbf"]: c["id"] for c in result["cards"]}
    rows = read_lines(PREVIEW)
    # Every DBF gets a stable internal identity. This is explicitly NOT a claim
    # that Blizzard has published its client string ID.
    ids = {**existing, **{r["dbf"]: f"PREVIEW_DBF_{r['dbf']}" for r in rows if r["status"] == "preview"}}
    races = json.loads((ROOT / "docs/patch_37_2/sources.json").read_text())["race_type_names"]
    additions = []
    for r in rows:
        if r["status"] != "preview":
            continue  # linked-only entities remain in the review/coverage denominator
        dbf = r["dbf"]
        assert dbf not in existing, f"duplicate baseline DBF {dbf}"
        typ = r["card_type_id"]
        kind = {3: "hero", 10: "hero_power", 4: "minion", 42: "tavern_spell"}.get(typ)
        if typ == 999:
            kind = "minion" if r["health"] is not None else "spell"
        assert kind, (dbf, typ)
        flags = list(r["evidence_flags"])
        if kind == "minion" and r["tier"] is None and r["form"] != "token":
            flags.append("tier_unpublished")
        if r["golden_dbf"] and r["golden_dbf"] not in ids:
            flags.append("golden_definition_unpublished")
        if re.search(r"\+\s*/\s*\+", r["text_en"]):
            flags.append("api_stat_placeholder")
        c = dict(id=ids[dbf], dbf=dbf, kind=kind, name=r["name_en"], name_zh=r["name_zh"],
                 tier=r["tier"] or 0, atk=r["attack"] or 0, hp=r["health"] or 0,
                 armor=r["armor"] or 0, cost=r["mana_cost"] or 0,
                 races=r["races"], assoc=[races[str(x)] for x in r["subset_tribe_ids"]],
                 keywords=keywords(r["text_en"]), golden=ids.get(r["golden_dbf"], ""),
                 normal=ids.get(r["normal_dbf"], ""), pools=[], text=r["text_en"],
                 text_zh=r["text_zh"], pool_tag=0, reachable=False,
                 aliases=[r["card_id"]] if r["card_id"] else [],
                 preview=dict(status="inactive_preview", evidence_flags=flags,
                              groups=r["groups"], sources=r["sources"],
                              solos_only=r["solos_only"], duos_only=r["duos_only"]))
        if r["hero_power_dbf"]:
            c["hero_power"] = ids[r["hero_power_dbf"]]
        if typ == 999 or (r["normal_dbf"] and any(
                p["dbf"] == r["normal_dbf"] and p.get("card_type_id") == 999 for p in rows)):
            c["timewarp_card"] = True
            c["tw_types"] = c["assoc"]
        additions.append(c)
    additions.sort(key=lambda c: c["dbf"])
    result["cards"].extend(additions)
    # Supplemental evidence is append-only: never re-sort older preview indices.
    supplement = ROOT / "docs/patch_37_2/supplemental.definitions.jsonl"
    if supplement.exists():
        provenance = json.loads((supplement.with_name("supplemental.sources.json")).read_text())
        prefix = provenance["preserved_prefix"]
        assert len(result["cards"]) == prefix["count"]
        identities = "".join(c["id"] + "\0" for c in result["cards"]).encode()
        assert hashlib.sha256(identities).hexdigest() == prefix["ids_sha256"], "preview indices changed"
        result["cards"].extend(read_lines(supplement))
    result["meta"].update(count=len(result["cards"]), preview_definitions="37.2 public preview, inactive until reviewed",
                          frozen_baseline_sha256=BASE_SHA256)
    if OVERLAY.exists():
        result = apply_overlay(result, json.loads(OVERLAY.read_text()))
    if include_client:
        if __package__:
            from .import_client import apply_client
        else:
            from import_client import apply_client
        apply_client(result)
    if reviewed_pools:
        apply_reviewed_pools(result)
        validate(result, original_ids)
    return result


def apply_reviewed_pools(result):
    """An explicit opt-in subset; baseline pool flags and definition order stay intact."""
    rows = read_lines(POOL_REVIEW)
    by_id = {c["id"]: c for c in result["cards"]}
    pools = {id: [] for id in by_id}
    seen = set()
    kinds = {"minion": {"minion"}, "tier7": {"minion"}, "hero": {"hero"},
             "spell": {"tavern_spell"}, "trinket": {"trinket_lesser", "trinket_greater"},
             "timewarp": {"minion", "tavern_spell", "spell"}}
    for row in rows:
        id, pool = row["card_id"], row["pool"]
        assert (id, pool) not in seen, ("duplicate seasonal root", id, pool)
        seen.add((id, pool))
        c = by_id[id]
        assert row["dbf"] == c["dbf"] and c["kind"] in kinds[pool], row
        assert not c["normal"], ("golden form is not a separate offer", id)
        assert row["status"] in {"available_preview", "quarantined"}, row
        if row["status"] == "quarantined":
            assert row["issues"], ("quarantine needs a reason", id)
            continue
        assert not row["issues"], ("unresolved seasonal root", id)
        assert not c.get("preview", {}).get("evidence_flags"), ("unresolved rules", id)
        if c["kind"] == "minion":
            assert 1 <= c["tier"] <= 7 and c["golden"], ("incomplete minion", id)
        pools[id].append(pool)
    for id, c in by_id.items():
        desired = sorted(pools[id])
        c.pop("season_pools", None)  # the reviewed ledger is authoritative, not an overlay shortcut
        if desired != sorted(c["pools"]):
            c["season_pools"] = desired
        if desired and "preview" in c:
            c["preview"]["season_pool_status"] = "reviewed_preview"
    result["meta"]["season_pool_review_sha256"] = hashlib.sha256(POOL_REVIEW.read_bytes()).hexdigest()
    result["meta"]["season_pool_profile"] = "Season372Preview (explicit reviewed subset; not complete official season)"


def validate(db, original_ids):
    cards = db["cards"]
    assert [c["id"] for c in cards[:len(original_ids)]] == original_ids, "old indices changed"
    ids = [c["id"] for c in cards]
    assert len(ids) == len(set(ids)), "duplicate definition identity"
    assert len(cards) <= 65536, "definition encoding exhausted"
    by_id = {c["id"]: c for c in cards}
    all_names = set(ids)
    for c in cards:
        granted = c.get("grants_hero_power")
        assert not granted or (granted in by_id and by_id[granted]["kind"] == "hero_power"), (c["id"], granted)
        if c.get("season_pools") and c["id"].startswith("PREVIEW_DBF_"):
            assert c["preview"].get("season_pool_status") == "reviewed_preview", c["id"]
            assert not c["preview"]["evidence_flags"], ("unresolved rules", c["id"])
        for alias in c.get("aliases", []):
            assert alias not in all_names, f"duplicate alias {alias}"
            all_names.add(alias)
        if not c["id"].startswith("PREVIEW_DBF_"):
            continue
        for relation in ["golden", "normal", "hero_power"]:
            target = c.get(relation)
            assert not target or target in by_id, (c["id"], relation, target)
        if c["golden"]:
            assert by_id[c["golden"]]["normal"] == c["id"], c["id"]
        if c["normal"]:
            assert by_id[c["normal"]]["golden"] == c["id"], c["id"]
        if c["pools"]:
            assert c["preview"]["status"] == "reviewed", f"unreviewed pool member {c['id']}"
            assert not c["preview"]["evidence_flags"], f"unresolved rules {c['id']}"
    expected = {id: set() for id in ids}
    for row in read_lines(POOL_REVIEW):
        if row["status"] == "available_preview":
            expected[row["card_id"]].add(row["pool"])
    for c in cards:
        assert set(c.get("season_pools", c["pools"])) == expected[c["id"]], ("seasonal membership differs from review", c["id"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    result = build()
    text = render(result)
    if args.check:
        if OUT.read_text() != text:
            parser.exit(1, "cards.json is stale; run python3 tools/gen_season.py\n")
    else:
        OUT.write_text(text)
    print(f"37.2 definitions: {len(result['cards'])}; original indices preserved; linked-only gaps retained in review")


if __name__ == "__main__":
    main()
