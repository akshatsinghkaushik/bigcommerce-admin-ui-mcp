# 0003. macOS ships universal, built locally; Windows releases are smoke-run in CI

Date: 2026-12-18
Status: accepted

## Context

CI builds Linux and Windows but this account's GitHub runners refuse macOS jobs
before they start (an entitlement, not a failure). A macOS artifact built on
Apple Silicon and shipped alone gives Intel users an ARM helper that cannot
start, because the manager is bundled as a resource. Nothing local can run a
Windows binary.

## Decision

Build macOS locally with `app/scripts/build-macos.sh` (default target
`universal-apple-darwin`, both manager slices lipo-joined by the staging
script) and upload the zip and dmg to the release. Verify each Windows release
with `.github/workflows/windows-smoke.yml`, which installs to `C:\bcm`, starts
the app and fails if it exits within twenty seconds.

## Consequences

- A release is not complete until the macOS assets are uploaded by hand and the
  Windows smoke run passes; both are in `docs/maintaining.md`.
- Signing is wired but inactive: Windows CI signs when `WINDOWS_CERT_PFX` and
  `WINDOWS_CERT_PASSWORD` exist, and the macOS script signs and notarizes when
  the keychain and `APPLE_ID`/`APPLE_PASSWORD`/`APPLE_TEAM_ID` are present.
  Downloads are unsigned until certificates exist, and the build says so.
