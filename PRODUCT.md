# toma

_"toma aí — your command."_ Turn plain English into an editable shell command, inline at your prompt.

## Why

Describe a shell command in plain English, stream the answer right below your prompt line, refine or cycle alternatives,
and accept the command onto your line to edit and run yourself. Throwaway shell-only spikes lose typed text, give bare
spinner feedback, and trap the flow inside modal pickers instead of the prompt line itself.

## Users

- Keyboard-first developers who want Warp's inline AI command prompt inside their own terminal emulator and shell
  setup (Ghostty, zsh, Powerlevel10k, Lig).
- Coding agents maintaining `toma`, guided by [AGENTS.md](AGENTS.md), [CONTEXT.md](CONTEXT.md), and
  [DESIGN.md](DESIGN.md).

## Principles

1. **Inline, not a modal box.** `⇒ ` replaces the prompt's input line and streams `❯ ` directly beneath it.
2. **Never lose typed text.** Seal keeps the request in scrollback; Esc/⌃C, errors, timeouts, and panics return the
   typed text to the shell line.
3. **Never execute model output.** `toma` hands text back to the shell; the user decides whether to run it.
4. **Backend-agnostic by config.** Switch between `omp-json` and any CLI tool (`lines`) in TOML without recompiling.
5. **Zero cost at shell start.** The shell hook only binds a key; `toma` starts only when invoked.

## Anti-goals

- Running a background daemon or spawning `toma` during shell initialization.
- Writing plain-English requests into shell history.
- Implementing custom provider HTTP clients or routing logic already owned by `omp`.
- Modifying anything in the shell outside the single key binding.
