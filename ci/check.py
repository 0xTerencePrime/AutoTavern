"""Repository checks for the public Season 15 preview."""
from pathlib import Path
import argparse
import ast
import json
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def run(*args):
    subprocess.run(args, cwd=ROOT, check=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--source-only", action="store_true", help="Skip compiled-engine tests")
    args = parser.parse_args()
    for name in ["LICENSE", "NOTICE", "README.md", "docs/START_HERE.md", "docs/ROADMAP.md", "docs/CONTRACTS.md"]:
        if not (ROOT / name).is_file():
            raise RuntimeError("Missing public documentation: " + name)
    for prefix in ["python", "contract", "migration_tests", "tests", "tools", "ci"]:
        for path in (ROOT / prefix).rglob("*.py"):
            ast.parse(path.read_text(), filename=str(path.relative_to(ROOT)))
    run(sys.executable, "tools/gen_carddb.py", "--check")
    run(sys.executable, "tools/gen_season.py", "--check")
    if not args.source_only:
        run("cargo", "test", "--release", "--locked", "--workspace")
        run(sys.executable, "-m", "pytest", "tests", "migration_tests", "-q")
    print(json.dumps({
        "package": "taverngym", "scope": "source-only" if args.source_only else "engine-and-bindings",
        "passed": True, "server_rule_equivalence_verified": False,
    }))


if __name__ == "__main__":
    main()
