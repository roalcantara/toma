# 0004. Apple's `fm` as the default backend, asked through a JSON schema

- Status: accepted
- Date: 2026-11-19

## Context

toma needs a backend that works on any recent Mac with nothing to install or pay for. Apple ships the Foundation
Models CLI (`/usr/bin/fm`): an on-device model (`system`), free, private and offline. A spike
(`tmp/spike/fm-spike.zsh`, six requests, toma's own system prompt) found:

- `fm respond -i <instructions> <prompt>` takes toma's system prompt and request as they are; answers took 1–4.5 s.
- Plain text often came back as a single command; with `--schema` (guided generation) it returned exactly five
  alternatives as JSON every time.
- The commands were often wrong for macOS (GNU-only flags, invented options) and now and then destructive
  (`git branch -m` for a request to list branches); prompt rules alone did not fix it.
- `fm` refuses to run until its licence is accepted once (`sudo fm license`, exit status 69 otherwise);
  `fm license --status` and `fm models` report readiness; `fm count-tokens` counts tokens.
- Private Cloud Compute (`--model pcc`) only runs from Terminal.app, not from Ghostty.

## Decision

Ship two backends from the start, `fm` and `omp`, with `fm` the default. Add an `fm` format next to `omp-json` and
`lines` (ADR 0002): it asks `fm respond --no-stream --greedy --schema <alternatives> -i <system prompt> -- <request>`,
reads the alternatives from the JSON, counts tokens with `fm count-tokens`, and reports the cost as free. The backend
is switched with `⌃!`; with `fm` the model and role are not shown.

## Consequences

- toma works on a fresh Mac with Apple Intelligence; `omp` becomes optional.
- fm's weak suggestions are a known v1 limit, made visible by its own pill and suggestion colour (DESIGN.md);
  correctness work (few-shot examples, a local RAG or MCP) is backlog.
- When `fm` cannot run, toma says why with the fix and never falls back silently.
- Private Cloud Compute stays out of reach while Ghostty is the required terminal.
