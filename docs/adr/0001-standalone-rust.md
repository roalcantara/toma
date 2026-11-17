# 0001. Standalone Rust binary with a thin shell hook

- Status: accepted
- Date: 2026-11-17

## Context

Turning plain English into an editable command inline at the prompt needs live streaming below the input line,
cancellable subprocess trees, safe terminal restoration, and room to grow into pickers, previews, multi-line editing,
and `@`/`/`/`#` references. Pure zsh (`zle`) and hybrid zsh-front/Rust-back prototypes hit zle's UI ceiling quickly.

## Decision

Build `toma` as a standalone Rust workspace (`toma-core` + `toma`) with a thin zsh hook (`toma init zsh`) that only
binds a key and delegates the interactive loop to `toma ask`.

## Consequences

- `toma-core` stays shell- and terminal-agnostic and is unit-tested in isolation.
- Shell startup pays zero process cost because `toma` runs only when the hotkey is pressed.
- Future roadmap features (pickers, previews, multi-line editing, bash/fish hooks) land as additions rather than
  rewrites.
