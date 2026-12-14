# toma

_"toma aí — your command."_ Turn plain English into an editable shell command, inline at your prompt.

## Why

Describe a shell command in plain English, stream the answer right below your prompt line, refine or cycle alternatives,
and accept the command onto your line to edit and run yourself. Throwaway shell-only spikes lose typed text, give bare
spinner feedback, and trap the flow inside modal pickers instead of the prompt line itself.

## Users

- Keyboard-first developers who want Warp's inline AI command prompt inside their own terminal emulator and shell
  setup (Ghostty, zsh, Powerlevel10k, Lig), including anyone on a Mac with Apple Intelligence: the default backend,
  `fm`, needs nothing installed.
- Coding agents maintaining `toma`, guided by [AGENTS.md](AGENTS.md), [CONTEXT.md](CONTEXT.md), and
  [DESIGN.md](DESIGN.md).

## Principles

1. **Inline, not a modal box.** The zsh line's own rows become toma's request box, and the suggestion appears right
   below it (DESIGN.md).
2. **Never lose the zsh line.** Accepting puts the command on it; leaving, errors, timeouts and panics give it back as
   it was before `⌃X⌃X`. A request written in toma is no use on the zsh line, so the scrollback record keeps it.
3. **Never execute model output.** `toma` hands text back to the shell; the user decides whether to run it.
4. **Backends by config.** `fm` (Apple's on-device model, the default) and `omp` ship built in; any CLI model tool
   plugs in through `lines` in TOML without recompiling.
5. **Zero cost at shell start.** `toma init zsh` only defines the widget, its key, a prompt segment and a `preexec`
   hook; `toma` starts only when invoked. The plugin loads that hook from a cache, and runs `toma init zsh` only once
   after the binary changes.

## Anti-goals

- Running a background daemon or spawning `toma` during shell initialization, beyond loading its hook.
- Writing plain-English requests into shell history.
- Implementing custom provider HTTP clients or routing logic already owned by `omp`.
- Modifying anything in the shell beyond what `toma init zsh` defines, or editing the user's config files (`toma setup`
  only prints the line to add).
