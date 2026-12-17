#!/usr/bin/env python3
"""Prove a permission with a real write, then clean up after itself.

A page-level probe can only see that a control is absent. It cannot prove the
server would accept or refuse the action. This runs the write: grant the create
permissions, sign the test account in, create a record through the UI, verify it
exists, then grant the delete permissions and remove it again.

    python3 scripts/write-probe.py --dry-run
    python3 scripts/write-probe.py

It only ever touches records it names itself, and it removes them. Run it on a
scratch store. The result is written to docs/features/roles/matrix/writes.md.

Two things it depends on, both learned the hard way:
  - applying a permission set signs the test account out, so the order is apply,
    sign in, act;
  - the delete confirmation lives outside the reachable DOM, so it is pressed by
    screenshot-relative coordinates with `bc_click_at`.
"""
import argparse
import json
import os
import select
import subprocess
import sys
import time
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent
BIN = ROOT / "target/release/bigcommerce-admin-ui-mcp"
ADMIN = pathlib.Path.home() / ".local/share/bigcommerce-admin-ui-mcp/profile"
USER = pathlib.Path.home() / ".local/share/bigcommerce-admin-ui-mcp/profile-editor"
CREDS = pathlib.Path.home() / ".config/bigcommerce-admin-ui-mcp/editor-profile.json"
OUT = ROOT / "docs/features/roles/matrix/writes.md"

CREATE_SET = ["Manage Brands", "Add Brands", "Edit Brands"]
DELETE_SET = ["Manage Brands", "Delete Brands"]
RESTORE_SET = [
    "Manage Products", "Create Products", "Edit Products", "Product Options", "Manage Categories",
    "Create Categories", "Edit Categories", "Manage Brands", "Add Brands", "Edit Brands",
    "Manage Pages", "Create Pages", "Edit Pages", "Manage Banners", "Use Image Manager",
]

# The confirmation dialog sits outside the DOM; its OK button sits at this
# fraction of the viewport, measured from a 1440x900 capture.
OK_AT = (0.832, 0.314)


class Client:
    def __init__(self, profile):
        env = dict(os.environ, BC_PROFILE=str(profile), BC_RECORD="0",
                   BC_SESSION_LABEL="write-probe", BC_FAST="1")
        self.p = subprocess.Popen([str(BIN)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  text=True, bufsize=1, env=env)
        self.n = 1
        self._rpc({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                   "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                              "clientInfo": {"name": "write-probe", "version": "1"}}})
        select.select([self.p.stdout], [], [], 90)
        self.p.stdout.readline()
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
        self.p.stdin.flush()

    def _rpc(self, obj):
        self.p.stdin.write(json.dumps(obj) + "\n")
        self.p.stdin.flush()

    def call(self, name, args=None, timeout=90):
        self.n += 1
        self._rpc({"jsonrpc": "2.0", "id": self.n, "method": "tools/call",
                   "params": {"name": name, "arguments": args or {}}})
        ready, _, _ = select.select([self.p.stdout], [], [], timeout)
        if not ready:
            return "ERR timeout"
        line = self.p.stdout.readline()
        if not line:
            return "ERR no reply"
        result = json.loads(line)["result"]
        return ("ERR " if result.get("isError") else "") + result["content"][0]["text"]

    def close(self):
        try:
            self.p.stdin.close()
            self.p.wait(timeout=20)
        except Exception:
            self.p.kill()


def apply(perms):
    subprocess.run([sys.executable, str(HERE / "permission-matrix.py"), "--set-only", ",".join(perms)],
                   cwd=str(ROOT), capture_output=True, timeout=400)


def signed_in_client():
    creds = json.loads(CREDS.read_text())
    c = Client(USER)
    c.call("bc_goto", {"path": "https://login.bigcommerce.com/login"}, timeout=60)
    time.sleep(2)
    c.call("bc_type", {"text": "Email", "value": creds["email"]})
    c.call("bc_type", {"text": "Password", "value": creds["password"]})
    c.call("bc_click", {"text": "commit"})
    time.sleep(8)
    return c


def list_has(client, text, route="/manage/products/brands"):
    client.call("bc_goto", {"path": route})
    time.sleep(2)
    return text in client.call("bc_page", {"mode": "elements", "max": 250})


def delete_row(client, name, route="/manage/products/brands"):
    page = client.call("bc_page", {"mode": "elements", "max": 250})
    lines = [l.strip() for l in page.split("\n") if l.strip() and l.strip()[0].isdigit()]
    idx = next((i for i, l in enumerate(lines) if name in l and "/ng-brands/" in l), None)
    if idx is None:
        return "row not found"
    box = next((int(lines[j].split()[0]) for j in range(idx - 1, max(-1, idx - 4), -1)
                if "checkbox" in lines[j]), None)
    if box is None:
        return "no row checkbox"
    client.call("bc_check", {"ref": box, "checked": True})
    time.sleep(1)
    client.call("bc_click", {"text": "Delete"})
    time.sleep(2)
    size = client.call("bc_page", {"mode": "text", "limit": 60})
    # The dialog is outside the DOM; press its OK by viewport fraction.
    client.call("bc_click_at", {"x": int(1440 * OK_AT[0]), "y": int(900 * OK_AT[1])})
    time.sleep(3)
    return "pressed"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()
    name = f"BC Matrix Test {time.strftime('%Y%m%d-%H%M%S')}"
    if args.dry_run:
        print(f"would create a brand named {name!r}, verify it, delete it, restore {len(RESTORE_SET)} permissions")
        return 0

    rows = []
    print("apply create set", flush=True)
    apply(CREATE_SET)
    c = signed_in_client()
    c.call("bc_goto", {"path": "/manage/products/brands"})
    c.call("bc_click", {"text": "Add a Brand…"})
    time.sleep(3)
    c.call("bc_type", {"text": "Brand Names", "value": name})
    c.call("bc_click", {"text": "Save"})
    time.sleep(3)
    created = list_has(c, name)
    c.close()
    print("created:", created, flush=True)

    print("apply delete set", flush=True)
    apply(DELETE_SET)
    c = signed_in_client()
    listed = list_has(c, name)
    pressed = delete_row(c, name) if listed else "not listed"
    gone = not list_has(c, name)
    c.close()
    print("listed:", listed, "| delete:", pressed, "| gone:", gone, flush=True)

    apply(RESTORE_SET)
    print("curated set restored", flush=True)

    rows.append({"record": name, "created": created, "listedUnderDeleteSet": listed,
                 "deleted": gone, "at": time.strftime("%Y-%m-%dT%H:%M:%SZ")})
    status = "proven" if created and gone else "incomplete"
    block = ["# Write-level proof\n",
             "Each run creates one record with the create permissions, deletes it with the delete\n"
             "permissions, and removes it again. Generated by `scripts/write-probe.py`.\n",
             "| Run | Created with Add Brands | Listed under Delete Brands | Deleted | Status |",
             "| --- | --- | --- | --- | --- |"]
    for r in rows:
        block.append(f"| {r['at']} | {r['created']} | {r['listedUnderDeleteSet']} | {r['deleted']} | {status} |")
    previous = OUT.read_text() if OUT.exists() else ""
    if previous.startswith("# Write-level proof"):
        keep = [l for l in previous.split("\n") if l.startswith("| 20")]
        block = block[:6] + keep + [l for l in block[6:]]
    OUT.write_text("\n".join(block) + "\n")
    print("wrote", OUT, flush=True)
    return 0 if created and gone else 1


if __name__ == "__main__":
    raise SystemExit(main())
