# 0001. The local chat model is Qwen2.5 7B Q4_K_M

Date: 2026-12-17
Status: accepted

## Context

The app ships a model so a user has a working chat without a cloud account. The
3B was tried first as the smallest thing that emits tool calls: it completed the
simplest turn, but across repeated live runs it repeated a call that had already
failed until the step budget ran out, typed into a button and narrated the
filter it never applied, and reported counts it had not read. Every one of
those runs is in the test logs for 2026-12-17.

## Decision

Ship Qwen2.5 7B Instruct Q4_K_M (about 4.4 GB) as the default, served by
`llama-server` with `--jinja` and a 16k context. The 3B is not offered as a
default; the model file name is fixed, so the setup row judges it by size
(4 GB floor) and reports an old file as out of date.

## Consequences

- Chat turns take longer per step (roughly 35 s per tool step on an M-series
  laptop), which is why every step is shown rather than hidden.
- 16k context is required: a page read plus 24 tool schemas does not fit in 8k.
- A larger model is a drop-in replacement through the model panel; do not
  lower the default without re-running the live agent tests three times and
  showing the failure that motivated it.
