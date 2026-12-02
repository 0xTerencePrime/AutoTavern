import json
from pathlib import Path

import taverngym


def test_versions_match_card_data():
    # Client build is pinned; the server-rule layer remains an explicit candidate.
    # An installed wheel has no checkout beside site-packages. The test owns
    # this source location; the package must not depend on the original tree.
    root = Path(__file__).resolve().parents[1]
    meta = json.loads((root / "tools" / "overlays" / "37.2.json").read_text())["meta"]
    assert taverngym.game_version() == meta["client_version"] == "37.2.0.258741"
    assert taverngym.server_rules_version() == meta["server_patch"]
    assert taverngym.version()


def test_the_extension_records_the_sources_it_was_built_from():
    # The card data does not change when the engine's code does: the source hash tells a
    # stale binary from a current one.
    info = taverngym.build_info()
    assert info["file"] and info["profile"] in ("release", "debug")
    assert len(info["source_hash"]) == 16
    # Built from this checkout before the tests run.
    root = Path(__file__).resolve().parents[1]
    assert info["source_hash"] == taverngym.source_hash(root)
    assert taverngym.build_is_current(root) is True
    # A copied python/ tree has no sources to compare with.
    assert taverngym.source_hash("/nonexistent") is None
    assert taverngym.build_is_current("/nonexistent") is None
