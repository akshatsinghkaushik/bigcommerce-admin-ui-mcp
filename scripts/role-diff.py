#!/usr/bin/env python3
"""Diff two inventories and report what a role cannot reach.

    python3 scripts/role-diff.py docs/features/_inventory.json \
        docs/features/roles/content-editor/_inventory.json

Prints a markdown section: denied routes, allowed routes, and the counts. The
denied list is the answer to "what can this role do", because the control panel
hides what a role may not have.
"""
import json
import sys


def load(path):
    with open(path) as fh:
        return json.load(fh)


def by_path(doc):
    out = {}
    for section in doc.get("sections", []):
        for page in section.get("pages", []):
            out[page["path"]] = (section.get("section", ""), page)
    return out


def main(argv):
    if len(argv) != 3:
        print(__doc__)
        return 2
    base, role = by_path(load(argv[1])), by_path(load(argv[2]))
    denied = sorted(p for p in base if p not in role or role[p][1].get("status") != "[Supported]")
    allowed = sorted(p for p in base if p not in denied)
    print(f"# Role diff\n")
    print(f"- administrator routes: {len(base)}")
    print(f"- reachable by this role: {len(allowed)}")
    print(f"- denied: {len(denied)}\n")
    print("## Denied\n")
    for path in denied:
        section, page = base[path]
        print(f"- `{path}` ({section} / {page.get('title', '')})")
    print("\n## Reachable\n")
    for path in allowed:
        section, page = base[path]
        print(f"- `{path}` ({section} / {page.get('title', '')})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
