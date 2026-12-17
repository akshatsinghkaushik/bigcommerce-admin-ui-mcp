#!/usr/bin/env python3
"""Prove a modify permission by doing the thing, then undoing it.

A UI probe can only see that a control is absent. It cannot prove the server
would refuse the action, because with the control hidden there is no path to
attempt it. This script does the one thing that settles it: creates a record as
a role that should be allowed, confirms it exists, then deletes it as a role
that holds the delete permission.

    python3 scripts/write-validation.py --dry-run     # print the plan
    python3 scripts/write-validation.py               # do it

It only ever touches records it created, named with a timestamp, and it removes
them at the end. Run it on a scratch store.
"""
import argparse
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

BIN = os.path.join(HERE, "..", "target/release/bigcommerce-admin-ui-mcp")
ADMIN = os.path.expanduser("~/.local/share/bigcommerce-admin-ui-mcp/profile")
USER = os.path.expanduser("~/.local/share/bigcommerce-admin-ui-mcp/profile-editor")

# Permission sets the run needs. The harness owns the knowledge of labels.
CREATE_SET = ["Manage Brands", "Add Brands", "Edit Brands"]
DELETE_SET = ["Manage Brands", "Delete Brands"]
RESTORE_SET = [
    "Manage Products", "Create Products", "Edit Products", "Product Options", "Manage Categories",
    "Create Categories", "Edit Categories", "Manage Brands", "Add Brands", "Edit Brands",
    "Manage Pages", "Create Pages", "Edit Pages", "Manage Banners", "Use Image Manager",
]


def mcpserver(profile):
    env = dict(os.environ, BC_PROFILE=profile, BC_RECORD="0", BC_SESSION_LABEL="write-validation", BC_FAST="1")
    p = subprocess.Popen([BIN], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1, env=env)
    import select
    import itertools
    ids = itertools.count(2)
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                              "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                                         "clientInfo": {"name": "write-validation", "version": "1"}}}) + "\n")
    p.stdin.flush()
    select.select([p.stdout], [], [], 90)
    p.stdout.readline()
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
    p.stdin.flush()

    def call(name, args=None, timeout=90):
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": next(ids), "method": "tools/call",
                                  "params": {"name": name, "arguments": args or {}}}) + "\n")
        p.stdin.flush()
        ready, _, _ = select.select([p.stdout], [], [], timeout)
        if not ready:
            return "ERR timeout"
        line = p.stdout.readline()
        if not line:
            return "ERR no reply"
        r = json.loads(line)["result"]
        return ("ERR " if r.get("isError") else "") + r["content"][0]["text"]

    return p, call


def close(p):
    try:
        p.stdin.close()
        p.wait(timeout=20)
    except Exception:
        p.kill()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()
    stamp = time.strftime("%Y%m%d-%H%M%S")
    name = f"BC Matrix Test {stamp}"
    print("plan:")
    print(f"  1. grant {CREATE_SET}")
    print(f"  2. create a brand named {name!r} as the test account")
    print(f"  3. grant {DELETE_SET}, confirm the brand is listed, delete it")
    print(f"  4. restore the curated set")
    if args.dry_run:
        return 0

    admin_p, call_admin = mcpserver(ADMIN)
    user_p, call_user = mcpserver(USER)
    try:
        # The harness owns the permission editing; drive it rather than repeat it.
        for perms, label in ((CREATE_SET, "create"), (DELETE_SET, "delete"), (RESTORE_SET, "restore")):
            subprocess.run(
                [sys.executable, os.path.join(HERE, "permission-matrix.py"),
                 "--set-only", ",".join(perms)],
                capture_output=True,
            )
            print(f"granted {label}: {', '.join(perms)}", flush=True)
            if label == "create":
                call_user("bc_goto", {"path": "/manage/products/brands"})
                page = call_user("bc_page", {"mode": "elements", "max": 80})
                print("   add control present:", "Add a Brand" in page)
                call_user("bc_click", {"text": "Add a Brand…"})
                call_user("bc_wait", {"text": "Brand", "timeoutMs": 15000})
                call_user("bc_type", {"text": "Name", "value": name})
                saved = call_user("bc_click", {"text": "Save"})
                print("   create:", saved[:70].replace("\n", " "), flush=True)
            if label == "delete":
                call_user("bc_goto", {"path": "/manage/products/brands"})
                page = call_user("bc_page", {"mode": "elements", "max": 120})
                listed = name in page
                print("   brand listed after create:", listed, flush=True)
                found = call_user("bc_find", {"text": stamp})
                if not found.startswith("ERR") and found.strip() not in ("", '{"hits": []}'):
                    call_user("bc_click", {"text": name})
                    call_user("bc_wait", {"text": "Delete", "timeoutMs": 8000})
                    deleted = call_user("bc_click", {"text": "Delete"})
                    print("   delete:", deleted[:70].replace("\n", " "), flush=True)
                after = call_user("bc_goto", {"path": "/manage/products/brands"}) and call_user(
                    "bc_page", {"mode": "elements", "max": 120}
                )
                print("   brand gone after delete:", name not in after, flush=True)
    finally:
        close(user_p)
        close(admin_p)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
