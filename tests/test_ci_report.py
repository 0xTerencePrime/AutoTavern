"""The acceptance report renderer must be readable and must surface failures."""
import importlib.util
from pathlib import Path

spec = importlib.util.spec_from_file_location("post_report", Path(__file__).resolve().parents[1] / "ci" / "post_report.py")
post_report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(post_report)

SAMPLE = {
    "commit": "abcdef1234567", "passed": False, "server_rule_equivalence_verified": False,
    "stages": [
        {"stage": "fmt", "status": "PASS", "seconds": 1.2, "detail": ""},
        {"stage": "hygiene", "status": "FAIL", "seconds": 0.5, "detail": "private IPv4 in x | y\nsecond line"},
        {"stage": "secrets", "status": "SKIP", "seconds": 0.0, "detail": "gitleaks not installed"},
    ],
}


def test_render_marks_verdict_and_failure_details():
    md = post_report.render(SAMPLE, "abcdef1234567", "https://example.test/run/1")
    assert md.startswith(post_report.MARKER)
    assert "### Acceptance: FAIL" in md
    assert "`abcdef1`" in md and "[workflow run](https://example.test/run/1)" in md
    assert "| hygiene | FAIL |" in md and "x \\| y" in md  # pipes escaped, first line only
    assert "second line" in md  # full detail kept in the collapsible block
    assert "not** verified" in md


def test_render_pass():
    ok = dict(SAMPLE, passed=True, stages=[SAMPLE["stages"][0]])
    assert "### Acceptance: PASS" in post_report.render(ok)


def test_missing_report_is_rendered_as_a_failure():
    md = post_report.render(post_report.missing_report(), "abcdef1234567")
    assert "### Acceptance: FAIL" in md and "produced no report" in md
