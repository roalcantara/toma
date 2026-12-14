# 0006. A zsh plugin that caches the hook of the installed binary

- Status: accepted
- Date: 2026-12-14

## Context

The only way to load toma was `eval "$(toma init zsh)"` in `.zshrc`, which runs toma in every new shell. The owner loads
every other zsh tool with a `zmodule` line in `.zimrc`, and installs binaries through the Brewfile.

zimfw installs the repository's source from `main` and sources `<name>.plugin.zsh`; it never builds a binary. The binary
is built from a tag. A hook taken from the repository could therefore call options the installed binary does not have.

## Decision

Add `toma.plugin.zsh` at the root of the repository. It loads the output of `toma init zsh` from
`${XDG_CACHE_HOME:-$HOME/.cache}/toma/init.zsh`. The cache's first line records the binary's resolved path,
modification time and size; when they no longer match, the plugin runs `toma init zsh` once and replaces the cache.

Without toma on the `PATH` it does nothing. When `toma init zsh` fails, it says so in one line and loads no hook. When
the cache cannot be written, it loads the hook for that shell only.

Install the binary with a `cargo` entry in the Brewfile for now, and from a Homebrew tap once toma is stable.

Rejected:

- Sourcing `crates/toma/src/shell/zsh.zsh` from the plugin: no process at all, but the hook can differ from the binary.
- An `install.sh` run by zimfw's `--on-pull`: `zimfw update` would update the binary too, but toma would own an
  installer that Homebrew makes unnecessary.

## Consequences

- A normal shell start runs no toma process, fewer than with `eval`. The first shell after the binary changes runs one.
  While `toma init zsh` fails, or the cache cannot be written, every shell does.
- Updating toma is a Brewfile change; `zimfw update` only updates the plugin.
- `eval "$(toma init zsh)"` keeps working for setups without a plugin manager.
- Moving to a tap changes the Brewfile line and nothing in the plugin.
- A Cargo install reports version `0.0.0`: only release builds set `TOMA_VERSION` (ADR 0005).
