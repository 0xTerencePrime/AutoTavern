"""Compare pinned announcement/API numeric sequences; discrepancies are review inputs, not verdicts."""
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
cards = {x["dbf"]: x for x in map(json.loads, (HERE / "cards.preview.jsonl").read_text().splitlines())}
for change in map(json.loads, (HERE / "changes.preview.jsonl").read_text().splitlines()):
    ids = change.get("gallery_dbfs", [])
    if change["change"] != "new" or len(ids) != 1 or ids[0] not in cards:
        continue
    card = cards[ids[0]]
    body = change.get("announcement_en", "")
    if not body:
        continue
    body = (re.sub(r"^.*?\b\d+/\d+\.\s*", "", body, count=1)
            if card.get("health") else re.sub(r"^\[[^]]+\]\s*", "", body, count=1))
    expected = re.findall(r"\d+", body)
    api = re.findall(r"\d+", card["text_en"])
    if expected != api:
        print(json.dumps({"dbf": card["dbf"], "ref": change["ref"],
                          "announcement_numbers": expected, "api_numbers": api,
                          "note": "display suffix only" if card["dbf"] == 135699 else "inspect E19 and overlay"}))
