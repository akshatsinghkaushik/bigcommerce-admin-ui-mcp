# Roles

The same control panel at a different permission level is a different panel.
This folder holds one inventory per role, each taken while signed in as that
role, so "what can this person do" is a diff rather than an opinion.

The measured summary, and the rule all of this produces, is
[../permission-map.md](../permission-map.md).

## What exists

| Role | Profile | Inventory | Status |
| --- | --- | --- | --- |
| Store owner / administrator | `~/.local/share/bigcommerce-admin-ui-mcp/profile` | [../README.md](../README.md) | 100 of 102 routes supported |
| Content editor (custom) | `~/.local/share/bigcommerce-admin-ui-mcp/profile-editor` | `roles/content-editor/` | 13 of 78 routes reachable, 9 of 18 in the matrix probe, see [content-editor.md](content-editor.md) |
| Every other permission set | same profile, permissions edited between runs | [matrix/](matrix/README.md) | 19 configurations measured; [findings.md](matrix/findings.md) says what gates what |

## The content editor account

Created 2026-12-16 on store-g2h5i5tjyh through the control panel, with the
permissions below and nothing else. The control panel labels a customized set
`sales` in the user list; the permissions are what matter, and they were read
back from the form before saving.

- email: `ghostlesssshell+bc-editor@gmail.com`
- products: Manage, Create, Edit, Product Options, Categories (manage, create,
  edit), Brands (manage, add, edit)
- storefront content: Pages (manage, create, edit), Banners, Image manager
- deliberately absent: orders, customers, reviews, promotions, settings, users,
  design mode, imports, analytics

## Taking a role inventory

1. Sign the role's profile in by hand:

   ```bash
   BC_PROFILE=~/.local/share/bigcommerce-admin-ui-mcp/profile-editor \
     bigcommerce-admin-ui-mcp login open
   ```

   The invite has to be accepted and a password set in that window. The tool
   never types a password.

2. Inventory as that role, into its own tree:

   ```bash
   BC_PROFILE=~/.local/share/bigcommerce-admin-ui-mcp/profile-editor \
     bigcommerce-admin-ui-mcp inventory --as content-editor
   ```

3. Diff against the administrator inventory. What is missing from a role is the
   answer to "what can this person do", and it reads better than what is
   present:

   ```bash
   python3 scripts/role-diff.py docs/features/_inventory.json \
     docs/features/roles/content-editor/_inventory.json
   ```

   The script prints denied and reachable routes, which is what
   [content-editor.md](content-editor.md) records.

## Why not use one profile per role for everything

A profile carries one session. Two roles running at once would fight over the
store's session cookie, so the tool runs one profile at a time and the role
inventories are taken in sequence.
