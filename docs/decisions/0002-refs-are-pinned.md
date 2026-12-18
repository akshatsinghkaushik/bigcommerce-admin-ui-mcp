# 0002. A ref is valid only on the page it was scanned from

Date: 2026-12-17
Status: accepted

## Context

`bc_page` hands the model numbered refs, resolved as a frame index plus a
child-index path. After a navigation, the same path is a different element, and
a model that reused a ref clicked a saved-search link and typed into it while
believing it had filtered a list. Path resolution alone cannot tell "same
element" from "same position".

## Decision

Every scan records a fingerprint of the page it read: the same-origin frame
URLs (unchanged before and after the scan), element count, and text length.
A ref resolves only while the current fingerprint matches; otherwise the call
fails with `stale_ref`. Refs restored from a previous run carry no fingerprint
and are refused.

## Consequences

- Any navigation or in-place re-render invalidates refs. That is intended: the
  alternative is a click on the wrong element.
- A live page whose element count changes continuously (a ticking counter) will
  invalidate refs between actions; the failure is honest and the fix is a fresh
  read, not a looser check.
- Do not remove the fingerprint to make a flaky turn "work". The flaky turn is
  the stale ref.
