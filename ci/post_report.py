"""Publish the acceptance report where a reviewer (human or Claude) can read it without Actions access.

Used by the `acceptance` job in .github/workflows/ci.yml. It reads target/acceptance/report.json,
writes a markdown summary to the job summary and posts it as a commit comment (marker
`<!-- acceptance-report -->`). Posting is best effort: on fork pull requests the token is read-only.

    python ci/post_report.py --dry-run     # print the markdown, post nothing
Environment: GITHUB_REPOSITORY, REPORT_SHA (commit to comment on), GITHUB_STEP_SUMMARY, GH_TOKEN,
GITHUB_SERVER_URL / GITHUB_RUN_ID (link back to the run).
"""
from pathlib import Path
import argparse
import json
import os
import sys
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
REPORT = ROOT / "target" / "acceptance" / "report.json"
MARKER = "<!-- acceptance-report -->"
ICON = {"PASS": "PASS", "FAIL": "FAIL", "SKIP": "SKIP"}


def render(report, sha="", run_url=""):
    verdict = "PASS" if report["passed"] else "FAIL"
    lines = [MARKER, f"### Acceptance: {verdict}", ""]
    if sha:
        lines.append(f"Commit `{sha[:7]}`" + (f" · [workflow run]({run_url})" if run_url else ""))
        lines.append("")
    lines += ["| Stage | Result | Seconds | Detail |", "| --- | --- | ---: | --- |"]
    for s in report["stages"]:
        detail = (s["detail"].splitlines() or [""])[0].replace("|", "\\|")[:140]
        lines.append(f"| {s['stage']} | {ICON.get(s['status'], s['status'])} | {s['seconds']} | {detail} |")
    failed = [s for s in report["stages"] if s["status"] == "FAIL"]
    for s in failed:
        lines += ["", f"<details><summary>{s['stage']} failure</summary>", "", "```", s["detail"][:3000], "```", "</details>"]
    lines += ["", "Server-rule equivalence is **not** verified by this check (see TODO.md)."]
    return "\n".join(lines) + "\n"


def missing_report():
    """Report used when acceptance never produced one (the job failed before or while starting)."""
    return {"commit": "", "passed": False, "stages": [{
        "stage": "setup", "status": "FAIL", "seconds": 0,
        "detail": "acceptance produced no report; open the workflow run log for the failing step"}]}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dry-run", action="store_true")
    a = ap.parse_args()
    if REPORT.is_file():
        report = json.loads(REPORT.read_text(encoding="utf8"))
    else:
        report = missing_report()
    sha = os.environ.get("REPORT_SHA") or report.get("commit", "")
    run = ""
    if os.environ.get("GITHUB_RUN_ID"):
        run = f"{os.environ.get('GITHUB_SERVER_URL', 'https://github.com')}/{os.environ.get('GITHUB_REPOSITORY', '')}/actions/runs/{os.environ['GITHUB_RUN_ID']}"
    body = render(report, sha, run)
    if a.dry_run:
        print(body)
        return 0
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf8") as f:
            f.write(body)
    repo = os.environ.get("GITHUB_REPOSITORY")
    if not (repo and sha):
        print("GITHUB_REPOSITORY/REPORT_SHA missing; summary only")
        return 0
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    if not token:
        print("no GH_TOKEN; summary only")
        return 0
    # Plain HTTPS instead of the `gh` CLI, so a runner needs nothing installed for reporting.
    req = urllib.request.Request(
        f"{os.environ.get('GITHUB_API_URL', 'https://api.github.com')}/repos/{repo}/commits/{sha}/comments",
        data=json.dumps({"body": body}).encode(),
        headers={"Authorization": f"Bearer {token}", "Accept": "application/vnd.github+json",
                 "Content-Type": "application/json", "User-Agent": "tavern-acceptance-report"},
        method="POST")
    try:
        urllib.request.urlopen(req, timeout=30).read()
    except (urllib.error.URLError, OSError) as e:  # read-only token, offline...
        print("could not post commit comment:", str(e)[:300], file=sys.stderr)
    return 0  # never fail the job because of reporting


if __name__ == "__main__":
    sys.exit(main())
