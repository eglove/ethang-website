#!/usr/bin/env python3
"""Audit the URLs in content/learn.toml.

For every entry: fetch its URL, then report the final status code, any redirect
that changes the URL, and any page whose title does not look like the entry's
title - the shape of a link that points at the wrong page rather than a dead
one. 403 is bot filtering, not a dead link: confirm with web_fetch. 000 or 404
is dead. A redirect to an unrelated page means the URL should be updated to the
destination.

    python quality/check_learn_links.py
    python quality/check_learn_links.py --only 9   # one stage
""";

import argparse
import html
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOML = ROOT / "content" / "learn.toml"
UA = (
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
    "(KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"
)
STOP = {
    "the", "a", "an", "of", "and", "to", "in", "for", "on", "with", "by",
    "your", "you", "is", "at", "from", "or", "how", "what", "it", "as",
    "not", "more", "than", "this", "that", "be", "are", "can", "do", "does",
    "into", "about", "why", "when", "who", "one",
}

HEADER = "[[stages.groups.entries]]"

def unquote(value):
    value = value.strip()
    if value.startswith("'"):
        return value[1 : value.rindex("'" )]
    if value.startswith('"'):
        return value[1 : value.rindex('"')]
    return value

def load_entries(text):
    entries = []
    stage = 0
    want_number = False
    current = None
    for raw in text.splitlines():
        line = raw.strip()
        if line == "[[stages]]":
            want_number = True
            current = None
        elif line == HEADER:
            want_number = False
            current = {"stage": stage, "title": "", "url": ""}
            entries.append(current)
        elif line == "[[stages.groups]]":
            want_number = False
        elif want_number and line.startswith("number"):
            stage = int(line.partition("=")[2])
            want_number = False
        elif current is not None and "=" in line:
            key, _, value = line.partition("=")
            key = key.strip()
            if key in ("title", "url"):
                current[key] = unquote(value)
    return entries

def tokens(text):
    words = re.findall(r"[a-z0-9]+", text.lower())
    return {w for w in words if len(w) > 2 and w not in STOP}

def probe(url):
    proc = subprocess.run(
        ["curl", "-s", "-L", "--max-time", "25", "-A", UA,
         "-w", "\n@@%{http_code} %{url_effective}", url],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    body, _, tail = proc.stdout.rpartition("@@")
    parts = tail.strip().split(" ", 1)
    code = parts[0] if parts else "000"
    final = parts[1] if len(parts) > 1 else url
    match = re.search(r"<title[^>]*>(.*?)</title>", body, re.I | re.S)
    page = html.unescape(match.group(1).strip()) if match else ""
    return code, final, page

def main():
    parser = argparse.ArgumentParser(description="Audit every URL in content/learn.toml")
    parser.add_argument("--only", type=int, help="audit only one stage number")
    args = parser.parse_args()

    entries = [
        e for e in load_entries(TOML.read_text(encoding="utf-8"))
        if e["url"] and (args.only is None or e["stage"] == args.only)
    ]
    dead = 0
    findings = 0
    for entry in entries:
        code, final, page = probe(entry["url"])
        notes = []
        if code != "200":
            notes.append(f"status {code}")
            if code != "403":
                dead += 1
        if code == "200" and final != entry["url"]:
            notes.append(f"redirects to {final}")
        wanted = tokens(entry["title"])
        if wanted and page:
            share = len(wanted & tokens(page)) / len(wanted)
            if share < 0.34:
                notes.append(f"page title does not match: {page[:90]!r}")
        if notes:
            findings += len(notes)
            print(f"[stage {entry['stage']}] {entry['title']}")
            print(f"  {entry['url']}")
            for note in notes:
                print(f"  - {note}")
    print(f"checked {len(entries)} urls, {dead} dead, {findings} findings")
    return 1 if dead else 0

if __name__ == "__main__":
    sys.exit(main())
