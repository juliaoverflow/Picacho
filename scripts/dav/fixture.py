#!/usr/bin/env python3
"""Turns an app's recording (`scripts/dav/record.py`) into a fixture the
server's tests replay (`tests/fixtures/dav/<app>.json`, read by
`recorded_apps_get_the_answers_they_got` in src/sync/dav_server/tests.rs).

    python3 -I scripts/dav/fixture.py RECORDING.jsonl SERVED.json OUT.json

SERVED.json is what `serve_for_recording_an_app` wrote: the collections
served and their items at the start. The calendar becomes `cal1` and the
address book `book1`, the collections of the tests' repository in memory,
seeded with the same items. Answers are kept for what the replay learns
from them (ETags, sync tokens), not compared whole: the repository names
its collections and ETags its own way.
"""
import json
import sys

recording, served_path, out_path = sys.argv[1:4]
served = json.load(open(served_path, encoding="utf-8"))
renames = {}
seed = []
for cid, c in served["collections"].items():
    short = "book1" if c["holds"] == "Contacts" else "cal1"
    renames[cid] = short
    for item in c["items"]:
        seed.append({"collection": short, "name": item["name"], "text": item["text"]})


def renamed(text):
    for long, short in renames.items():
        text = text.replace(long, short)
    return text.replace(served["user"], "app")


exchanges = []
agent = ""
for line in open(recording, encoding="utf-8"):
    r = json.loads(line)
    agent = agent or r.get("agent", "")
    exchanges.append({
        "method": r["method"],
        "path": renamed(r["path"]),
        "depth": r["request"].get("depth"),
        "if_match": r["request"].get("if-match"),
        "if_none_match": r["request"].get("if-none-match"),
        "body": renamed(r["body"]),
        "status": r["status"],
        "etag": r["response"].get("etag"),
        "answer": renamed(r["answer"]),
    })
json.dump({"agent": agent, "seed": seed, "exchanges": exchanges},
          open(out_path, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
print(f"{len(exchanges)} exchanges, {len(seed)} items seeded")
