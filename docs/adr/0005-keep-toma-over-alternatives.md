# 0005. Keep building toma: no alternative lets you switch backends at will

- Status: accepted
- Date: 2026-12-05

## Context

Buy is preferred over build. A spike
([architecture-toma-alternatives-buy-vs-build-spike.md](../spikes/architecture-toma-alternatives-buy-vs-build-spike.md))
inventoried about 30 tools that turn plain English into a shell command, and scored the shortlist against toma's
requirements:

- The closest tool is [zsh-ai-cmd](https://github.com/kylesnowschwartz/zsh-ai-cmd): a zsh widget that puts the
  command on the line without running it, cycles alternatives and flags destructive commands. A proof of concept ran it
  against Apple's on-device model through `fm serve` with configuration only, but the answers were poor (a `kill -9`
  for "show what is using port 3000", invented `rg` flags) and two of four requests timed out.
- [Atuin AI](https://docs.atuin.sh/latest/ai/introduction/) is the largest project, but needs an Atuin Hub account or
  a self-hosted server, and has no `fm` or CLI backend.
- No tool lets the user pick the backend, model and role per request with a key inside the widget. Every one fixes its
  provider and model in environment variables, flags or a config file.

Switching at will is what makes `fm` viable as the default (ADR 0004): its weak answers are acceptable only because a
stronger backend is one key away (`⌃!` backend, `⌃@` model, `⌃#` role).

## Decision

Keep building toma. Switching backend, model and role at will, per request, inside the widget is a hard requirement,
and no existing tool meets it. toma's scope stays limited to what the alternatives lack; anything an alternative does
well is borrowed as an idea, not rebuilt for its own sake.

## Consequences

- The roadmap (r001–r005 in TODO.md) continues, after a review that cuts items an alternative already covers.
- Ideas to borrow: zsh-ai-cmd's filter for commands that would leave the shell waiting for more input and its
  destructive tint; hunch's tldr few-shot retrieval to improve `fm`'s answers.
- `fm serve` is a known second route to Apple's model if `fm respond` falls short.
- The decision is reopened if an alternative adds per-request backend switching inside its widget.
