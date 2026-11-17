# 0002. Backends configured by format instead of per-provider crates

- Status: accepted
- Date: 2026-11-17

## Context

Users rely on different LLM CLIs (`omp`, `llm`, `aichat`, `ollama`, Apple's `fm`, Gemini CLI). Compiling a crate per
provider adds maintenance burden, duplicates routing/auth logic, and slows iteration.

## Decision

Expose two backend **formats** in `config.toml` (`omp-json` and `lines`) under named `[backends.<name>]` entries, with
a built-in `omp` entry using `omp-json`.

## Consequences

- `omp-json` reuses `omp`'s roles, `cycleOrder`, `enabledModels`, and `retry.fallbackChains` while streaming tokens,
  reasoning, answering model, and cost.
- `lines` lets any command-line model tool plug in through TOML without code changes, using whole-argument placeholder
  substitution and never invoking a shell.
- Direct HTTP provider backends remain a deferred roadmap item.
