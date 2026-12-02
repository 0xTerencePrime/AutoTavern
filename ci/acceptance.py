"""One-command acceptance check for AutoTavern.

    python ci/acceptance.py            # everything (compiles; takes several minutes)
    python ci/acceptance.py --quick    # no compilation: sources, generated data, hygiene, benchmark pin
    python ci/acceptance.py --only hygiene --only benchmark-pin
    python ci/acceptance.py --strict   # a skipped stage counts as a failure

Exit status is 0 only when every selected stage passed (and, with --strict, none was skipped).
A JSON report is written to target/acceptance/report.json and a table is printed.
Passing means the engine builds, is deterministic and the public tree is clean. It does NOT
prove agreement with the live game server (see docs/patch_37_2/UNRESOLVED.md and TODO.md).
"""
from pathlib import Path
import argparse
import ast
import hashlib
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
REPORT = ROOT / "target" / "acceptance" / "report.json"
BENCH_PIN = ROOT / "ci" / "benchmark.sha256"
BENCH_DIRS = ["tavernbench/data", "tavernbench/results"]
SEED_ARGS = ["50", "151500", "--season-372"]
CI = ["--profile", "ci"]  # fast-to-build test profile (see Cargo.toml); parity with release is checked below


class Skip(Exception):
    pass


def sh(*args, capture=False, check=True):
    return subprocess.run(args, cwd=ROOT, check=check, text=True,
                          stdout=subprocess.PIPE if capture else None,
                          stderr=subprocess.STDOUT if capture else None)


def git_files():
    out = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, check=True, capture_output=True).stdout
    return [f for f in out.decode().split("\0") if f]


# ---------------------------------------------------------------- stages

def st_sources():
    for name in ["LICENSE", "NOTICE", "README.md", "TODO.md", "docs/START_HERE.md", "docs/CONTRACTS.md"]:
        if not (ROOT / name).is_file():
            raise AssertionError("missing public file: " + name)
    n = 0
    for prefix in ["python", "contract", "migration_tests", "tests", "tools", "ci"]:
        for p in (ROOT / prefix).rglob("*.py"):
            ast.parse(p.read_text(encoding="utf8"), filename=str(p.relative_to(ROOT)))
            n += 1
    return f"{n} python files parse"


def st_generated():
    sh(sys.executable, "tools/gen_carddb.py", "--check")
    sh(sys.executable, "tools/gen_season.py", "--check")
    return "cards.json and season table are current"


def st_fmt():
    sh("cargo", "fmt", "--all", "--", "--check")


def st_clippy():
    sh("cargo", "clippy", *CI, "--all-targets", "--locked", "--", "-D", "warnings")


def st_rust_tests():
    r = sh("cargo", "test", *CI, "--locked", "--workspace", capture=True, check=False)
    passed = sum(int(m) for m in re.findall(r"test result: ok\. (\d+) passed", r.stdout))
    failed = sum(int(m) for m in re.findall(r"(\d+) failed", r.stdout))
    if r.returncode or failed:
        raise AssertionError("cargo test failed:\n" + "\n".join(r.stdout.splitlines()[-25:]))
    return f"{passed} Rust tests passed"


def st_pytest():
    # The tests compare the compiled extension with this checkout (stale-binary guard), so make
    # sure the installed extension was built from these sources; rebuild it if it was not.
    rebuilt = ""
    current = sh(sys.executable, "-c",
                 "import sys, taverngym; sys.exit(0 if taverngym.build_is_current() else 1)", check=False)
    if current.returncode:
        if importlib.util.find_spec("pip"):
            sh(sys.executable, "-m", "pip", "install", "-q", "-e", ".[test]")
        elif shutil.which("uv"):  # environments created by `uv venv` have no pip module
            sh("uv", "pip", "install", "--python", sys.executable, "-q", "-e", ".[test]")
        else:
            raise AssertionError("the installed extension is stale and neither pip nor uv is available: "
                                 "run `pip install -e \".[test]\"` in this environment")
        rebuilt = " (extension rebuilt from this checkout)"
    r = sh(sys.executable, "-m", "pytest", "tests", "migration_tests", "-q", capture=True, check=False)
    if r.returncode:
        raise AssertionError("pytest failed:\n" + "\n".join(r.stdout.splitlines()[-25:]))
    return r.stdout.strip().splitlines()[-1] + rebuilt


def st_content_report():
    r = subprocess.run(["cargo", "run", *CI, "--locked", "--example", "content_report"],
                       cwd=ROOT, capture_output=True, text=True, check=True)
    if r.stdout != (ROOT / "docs" / "CONTENT.md").read_text(encoding="utf8"):
        raise AssertionError("docs/CONTENT.md is stale: regenerate with the content_report example")
    return "docs/CONTENT.md is current"


def _stress_once(profile=CI):
    r = sh("cargo", "run", *profile, "--locked", "--example", "stress", "--", *SEED_ARGS, capture=True)
    lines = [re.sub(r" in [0-9.]+s,", ",", ln) for ln in r.stdout.splitlines() if "state checksum" in ln]
    if not lines:
        raise AssertionError("stress printed no checksum line")
    if any(not re.search(r"panics 0, unfinished 0, abnormal 0", ln) for ln in lines):
        raise AssertionError("stress reported panics/unfinished/abnormal games:\n" + "\n".join(lines))
    return lines


def st_stress_determinism():
    a, b = _stress_once(), _stress_once()
    if a != b:
        raise AssertionError("same seed gave different results:\n" + "\n".join(a + b))
    return "identical state checksums across two runs"


def st_profile_parity():
    """The fast `ci` profile must play exactly the same games as the production `release` profile."""
    fast, prod = _stress_once(CI), _stress_once(["--release"])
    if fast != prod:
        raise AssertionError("ci and release profiles disagree:\n" + "\n".join(["ci:"] + fast + ["release:"] + prod))
    return "identical state checksums under ci and release"


def st_fuzz():
    r = sh("cargo", "run", *CI, "--locked", "--example", "fuzz", "--", *SEED_ARGS, "--details", capture=True)
    rows = [ln for ln in r.stdout.splitlines() if " games," in ln]
    bad = [ln for ln in rows if not re.search(r"\b0 panics, 0 problems\b", ln)]
    if not rows or bad:
        raise AssertionError("fuzz found problems:\n" + "\n".join(bad or ["no result rows"]))
    return f"{len(rows)} fuzz configurations clean"


FORBIDDEN_FILES = re.compile(r"(^|/)(AGENTS\.md|content_pack/|.*\.xml\.jsonl|\.env[^/]*|.*\.pem|.*\.key|.*\.(pt|pth|ckpt|safetensors|onnx|npz|pkl))$")
PATTERNS = {
    "private IPv4": re.compile(r"\b(192\.168\.\d+\.\d+|10\.\d{1,3}\.\d{1,3}\.\d{1,3}|172\.(1[6-9]|2\d|3[01])\.\d+\.\d+)\b"),
    "absolute user path": re.compile(r"(/Users/[A-Za-z]|/home/[a-z][a-z0-9_-]+/|C:\\Users\\)"),
    "internal host": re.compile(r"\b[a-z0-9-]+\.(internal|lan|corp)\b|gitea"),
    "credential": re.compile(r"(ghp_[A-Za-z0-9]{20}|github_pat_|AKIA[0-9A-Z]{16}|sk-[A-Za-z0-9]{20}|xox[bp]-|BEGIN [A-Z ]*PRIVATE KEY)"),
}
SELF = {"ci/acceptance.py"}


def st_hygiene():
    problems = []
    for f in git_files():
        if f in SELF:
            continue
        if FORBIDDEN_FILES.search(f):
            problems.append(f"forbidden file tracked: {f}")
            continue
        if f.endswith((".png", ".gz", ".lock")):
            continue
        text = (ROOT / f).read_text(encoding="utf8", errors="ignore")
        for name, rx in PATTERNS.items():
            m = rx.search(text)
            if m:
                problems.append(f"{name} in {f}: {m.group(0)!r}")
    if problems:
        raise AssertionError("\n".join(problems[:30]))
    return f"{len(git_files())} tracked files clean"


def st_secrets():
    if not shutil.which("gitleaks"):
        raise Skip("gitleaks not installed; install it and rerun for full-history scanning")
    sh("gitleaks", "git", ".", "--redact=100", "--no-banner")
    return "gitleaks: no leaks in reachable history"


def _bench_digest():
    out = {}
    for d in BENCH_DIRS:
        for p in sorted((ROOT / d).rglob("*")):
            if p.is_file():
                out[str(p.relative_to(ROOT))] = hashlib.sha256(p.read_bytes()).hexdigest()
    return out


def st_benchmark_pin():
    cur = _bench_digest()
    if os.environ.get("ACCEPTANCE_REPIN") == "1":
        BENCH_PIN.write_text("".join(f"{h}  {p}\n" for p, h in cur.items()), encoding="utf8")
        return f"re-pinned {len(cur)} files"
    pinned = dict((ln.split("  ", 1)[1], ln.split("  ", 1)[0]) for ln in BENCH_PIN.read_text(encoding="utf8").splitlines())
    changed = sorted(k for k in set(cur) | set(pinned) if cur.get(k) != pinned.get(k))
    if changed:
        raise AssertionError("historical TavernBench files changed (re-pin deliberately with ACCEPTANCE_REPIN=1):\n" + "\n".join(changed[:20]))
    return f"{len(cur)} historical benchmark files unchanged"


def st_todo_format():
    text = (ROOT / "TODO.md").read_text(encoding="utf8")
    items = re.findall(r"^\| (T\d+) \| (\w+) \|", text, re.M)
    if not items:
        raise AssertionError("TODO.md has no table rows 'T<n> | <status> |'")
    bad = [i for i in items if i[1] not in {"OPEN", "BLOCKED", "DONE"}]
    if bad:
        raise AssertionError(f"unknown TODO status: {bad}")
    open_n = sum(1 for i in items if i[1] != "DONE")
    return f"{len(items)} tracked items, {open_n} not done"


QUICK = ["sources", "generated", "hygiene", "secrets", "benchmark-pin", "todo"]
STAGES = [
    ("sources", st_sources), ("generated", st_generated), ("hygiene", st_hygiene),
    ("secrets", st_secrets), ("benchmark-pin", st_benchmark_pin), ("todo", st_todo_format),
    ("fmt", st_fmt), ("clippy", st_clippy), ("rust-tests", st_rust_tests), ("pytest", st_pytest),
    ("content-report", st_content_report), ("stress-determinism", st_stress_determinism),
    ("profile-parity", st_profile_parity), ("fuzz", st_fuzz),
]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--quick", action="store_true", help="skip stages that compile Rust")
    ap.add_argument("--only", action="append", help="run only this stage (repeatable)")
    ap.add_argument("--strict", action="store_true", help="treat skipped stages as failures")
    ap.add_argument("--list", action="store_true", help="list stage names")
    a = ap.parse_args()
    names = [n for n, _ in STAGES]
    if a.list:
        print("\n".join(names))
        return 0
    selected = a.only or (QUICK if a.quick else names)
    unknown = [n for n in selected if n not in names]
    if unknown:
        ap.error("unknown stage: " + ", ".join(unknown))
    results = []
    for name, fn in STAGES:
        if name not in selected:
            continue
        t0 = time.time()
        try:
            detail, status = fn() or "", "PASS"
        except Skip as e:
            detail, status = str(e), "SKIP"
        except subprocess.CalledProcessError as e:
            detail, status = f"command failed: {' '.join(map(str, e.cmd))} (exit {e.returncode})", "FAIL"
        except Exception as e:  # noqa: BLE001 - report every failure uniformly
            detail, status = str(e), "FAIL"
        results.append({"stage": name, "status": status, "seconds": round(time.time() - t0, 1), "detail": detail})
        print(f"[{status:4}] {name:20} {results[-1]['seconds']:7.1f}s  {detail.splitlines()[0] if detail else ''}", flush=True)
    failed = [r for r in results if r["status"] == "FAIL"]
    skipped = [r for r in results if r["status"] == "SKIP"]
    ok = not failed and not (a.strict and skipped)
    REPORT.parent.mkdir(parents=True, exist_ok=True)
    head = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    REPORT.write_text(json.dumps({
        "commit": head, "passed": ok, "server_rule_equivalence_verified": False, "stages": results,
    }, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
    for r in failed:
        print(f"\n--- {r['stage']} ---\n{r['detail']}")
    print(f"\nACCEPTANCE: {'PASS' if ok else 'FAIL'} ({len(results)} stages, {len(failed)} failed, {len(skipped)} skipped)"
          "  [server-rule equivalence NOT verified; see TODO.md]")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
