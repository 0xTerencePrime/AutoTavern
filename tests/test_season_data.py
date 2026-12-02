"""Published input is not equivalent to enabled or verified content."""
import gzip
import hashlib
import json
from pathlib import Path

import pytest

from tools import gen_season, import_client

ROOT = Path(__file__).resolve().parents[1]


def test_public_preview_keeps_old_indices_and_exact_verified_links():
    current = gen_season.build()
    base = json.loads(gzip.decompress((ROOT / "tools/baselines/37.0.2.json.gz").read_bytes()))
    assert [c["id"] for c in current["cards"][:3983]] == [c["id"] for c in base["cards"]]
    assert len(current["cards"]) == 4290
    by_dbf = {c["dbf"]: c for c in current["cards"]}
    assert by_dbf[136067]["golden"] == by_dbf[136069]["id"]  # NOT 136068
    assert by_dbf[134533]["golden"] == by_dbf[134534]["id"]
    assert (by_dbf[134534]["atk"], by_dbf[134534]["hp"], by_dbf[134534]["tier"]) == (10, 14, 6)
    assert [c["dbf"] for c in current["cards"][4282:4285]] == [134534, 132156, 132510]
    assert [c["dbf"] for c in current["cards"][4285:]] == [135991, 136842, 136843, 137203, 137204]
    assert by_dbf[134521]["aliases"] == ["BG37_005"]
    assert "RESILIENT" in by_dbf[134521]["keywords"]
    assert gen_season.render(current) == (ROOT / "crates/taverngym/data/cards.json").read_text()


def test_client_refresh_preserves_every_prior_index_and_verifies_both_locale_pins():
    current = gen_season.build()
    manifest = json.loads(import_client.MANIFEST.read_text())
    assert import_client.identities(current["cards"][:4285]) == manifest["preserved_prefix"]["ids_sha256"]
    assert current["meta"]["client_version"] == "37.2.0.258741"
    assert hashlib.sha256(import_client.DELTA.read_bytes()).hexdigest() == manifest["delta_sha256"]
    assert hashlib.sha256(import_client.AUDIT.read_bytes()).hexdigest() == manifest["audit_sha256"]
    assert manifest["enUS"]["records"] == manifest["zhCN"]["records"] == 36802
    assert manifest["enUS"]["sha256"] != manifest["zhCN"]["sha256"]
    by_dbf = {c["dbf"]: c for c in current["cards"]}
    assert by_dbf[132156]["aliases"] == ["BG36_305"]
    assert by_dbf[132510]["aliases"] == ["BGFYM_009"]
    assert by_dbf[135991]["normal"] == by_dbf[132510]["id"]
    assert by_dbf[132510]["golden"] == "BGFYM_009_G"
    assert by_dbf[135991]["deity_threshold"] == 3
    for n, size in [(130613, 1), (130614, 2)]:
        assert (by_dbf[n]["atk"], by_dbf[n]["hp"], by_dbf[n]["keywords"]) == (size, size, [])
    # Raw client flags must not silently re-enable banned or unreviewed roots.
    for n in [127401, 136304, 120900, 130713, 132156, 132510, 135991, 136842, 136843, 137203, 137204]:
        c = by_dbf[n]
        assert not c.get("season_pools", c["pools"])


def test_client_loader_rejects_a_changed_input_instead_of_importing_latest(tmp_path):
    p = tmp_path / "cards.json"
    p.write_text('[]')
    manifest = json.loads(import_client.MANIFEST.read_text())
    with pytest.raises(AssertionError, match="hash mismatch"):
        import_client.read_verified(p, manifest["enUS"])


def test_references_to_keywords_do_not_grant_them_to_the_card():
    assert "DIVINE_SHIELD" not in gen_season.keywords("After a minion loses Divine Shield, gain +1/+1.")
    assert "TAUNT" not in gen_season.keywords("Battlecry: Give a minion Taunt.")
    assert gen_season.keywords("Taunt , Resilient Mission: Once this is attacked 5 times, get a Demon.") == ["MISSION", "RESILIENT", "TAUNT"]


def test_unresolved_definition_cannot_be_enabled_by_an_overlay():
    current = gen_season.build()
    c = next(c for c in current["cards"] if c["dbf"] == 132156)
    c["pools"] = ["minion"]
    c["preview"]["status"] = "reviewed"
    with pytest.raises(AssertionError, match="unresolved rules"):
        gen_season.validate(current, [c["id"] for c in current["cards"][:3983]])


def test_seasonal_membership_cannot_bypass_the_reviewed_ledger():
    current = gen_season.build()
    c = next(c for c in current["cards"] if c["id"] == "BG36_181")
    c["season_pools"] = ["minion"]  # a rotated card's definition still exists
    with pytest.raises(AssertionError, match="seasonal membership differs from review"):
        gen_season.validate(current, [c["id"] for c in current["cards"][:3983]])


def test_announcements_and_golden_images_restore_misplaced_api_parameters():
    """Expected values come from official card art, not the broken API substitution."""
    by_dbf = {c["dbf"]: c for c in gen_season.build()["cards"]}
    for dbf, reward in [(135242, 2), (135243, 4)]:
        assert "Activate (0)" in by_dbf[dbf]["text"]
        assert f"gain {reward} Gold" in by_dbf[dbf]["text"]
    for dbf, number in [(136053, 2), (136054, 4)]:
        assert "Activate (0)" in by_dbf[dbf]["text"]
        assert f"minion {number} random" in by_dbf[dbf]["text"]
    assert "Activate (0)" in by_dbf[136444]["text"]
    assert "Activate (3)" in by_dbf[136408]["text"]
    for dbf in [134587, 134588, 135904, 135905]:
        assert "spend 5 Gold" in by_dbf[dbf]["text"]


def test_combined_trigger_headers_and_timewarp_identity_survive_inactive_pools():
    by_dbf = {c["dbf"]: c for c in gen_season.build()["cards"]}
    for dbf in [136135, 136136]:
        assert {"BATTLECRY", "ACTIVATE"} <= set(by_dbf[dbf]["keywords"])
    for dbf in [136405, 136406]:
        assert {"BATTLECRY", "DEATHRATTLE", "BACON_RALLY"} <= set(by_dbf[dbf]["keywords"])
        assert by_dbf[dbf]["timewarp_card"] and not by_dbf[dbf]["pools"]
    assert "BATTLECRY" not in gen_season.keywords("Whenever you play a Battlecry minion, gain +1/+1.")
    assert not by_dbf[136123].get("timewarp_card", False)


def test_returning_spell_dependencies_use_the_new_season_values():
    by_dbf = {c["dbf"]: c for c in gen_season.build()["cards"]}
    roar = by_dbf[104440]
    assert (roar["cost"], roar["tier"]) == (2, 3)
    assert "+3/+3" in roar["text"] and "+3/+3" in roar["text_zh"]
    sanctify = by_dbf[122899]
    assert (sanctify["cost"], sanctify["tier"]) == (1, 4)
    assert "+4 Attack" in sanctify["text"]
    assert "+4" in sanctify["text_alt_zh"]


def test_deferred_client_differences_never_touch_the_available_season_pool():
    """60 client/engine field differences were deliberately not imported (outside the audited
    scope). That is only safe while none of the gameplay-affecting ones (atk, hp, tier, cost)
    can be drawn this season. If a card with such a difference is ever made available, this
    fails: import its client values (and review its script) before enabling it."""
    audit = json.loads((ROOT / "docs/patch_37_2/client_258741.audit.json").read_text(encoding="utf8"))
    roots = [json.loads(line) for line in (ROOT / "docs/patch_37_2/pool.roots.jsonl").read_text(encoding="utf8").splitlines()]
    available = set()
    for r in roots:
        if r["status"] == "available_preview":
            available |= {r["card_id"], r["card_id"] + "_G"}
    assert len(audit["deferred_fields"]) == 60
    numeric = [d["id"] for d in audit["deferred_fields"] if {"atk", "hp", "tier", "cost"} & set(d["differences"])]
    assert numeric, "audit no longer lists numeric differences; update this guard"
    assert not [i for i in numeric if i in available], "deferred numeric difference is in the season pool"


def test_every_new_or_returned_card_is_a_pool_root_or_a_documented_quarantine():
    """Nothing the season change list adds or brings back may be missing from the pool."""
    cards, by_dbf = {}, {}
    for line in (ROOT / "crates/taverngym/data/cards.json").read_text(encoding="utf8").splitlines():
        line = line.strip().rstrip(",")
        if line.startswith('{"id"'):
            c = json.loads(line)
            cards[c["id"]] = c
            by_dbf[c["dbf"]] = c
    rows = [json.loads(l) for l in (ROOT / "docs/patch_37_2/changes.preview.jsonl").read_text(encoding="utf8").splitlines()]
    roots = [json.loads(l) for l in (ROOT / "docs/patch_37_2/pool.roots.jsonl").read_text(encoding="utf8").splitlines()]
    known = {r["card_id"] for r in roots}  # available_preview or quarantined (with a reason)

    def normal(c):
        return c["normal"] if c.get("normal") in cards else c["id"]

    missing, checked = [], 0
    for r in rows:
        if r["change"] not in ("new", "returned", "returned_changed"):
            continue
        ids = {b["card_id"] for b in (r.get("baseline") or []) if b.get("card_id")}
        ids |= {normal(by_dbf[d]) for d in (r.get("gallery_dbfs") or []) if d in by_dbf}
        ids = {normal(cards[i]) if i in cards else i for i in ids}
        checked += 1
        if not ids & known:
            missing.append((r["change"], r["name_en"]))
    assert checked > 300, f"only {checked} rows checked: the input changed"
    assert not missing, f"added or returned cards missing from the pool: {missing}"
