# Load toma through zimfw

- Date: 2026-12-14
- Status: approved
- Size: small change, in two repositories (`toma` and the owner's dotfiles)

## Intent

Set toma up the way the owner's other zsh tools are: one line in `.zimrc`, one in the Brewfile, and no
`eval "$(toma init zsh)"` in `.zshrc`.

```zsh
# .zimrc
zmodule roalcantara/toma --if '[[ -z "$ZSH_MINIMAL_TERMINAL" ]]'
```

```ruby
# Brewfile
cargo "toma", source: "https://github.com/roalcantara/toma?tag=v0.1.0"
```

## Goals

- zimfw loads the hook; `brew bundle` installs the binary.
- The hook always comes from the installed binary, although zimfw follows `main` and the binary follows a tag.
- A normal shell start runs no toma process.
- `eval "$(toma init zsh)"` keeps working, unchanged.

## Non-goals

- A Homebrew tap. It comes when toma is stable, and changes only the Brewfile line.
- Downloading the binary from zimfw (`--on-pull`) or from the plugin.
- Testing other plugin managers. Those that source `<name>.plugin.zsh` may work, but none is promised.
- Fixing `toma --version`, which prints `0.0.0` for Cargo installs because only release builds set the version.

## Approaches

1. **Own Homebrew tap**: prebuilt binary, correct version, updated by `brew upgrade`. Needs a tap repository, a release
   step and a token. Chosen for later.
2. **Cargo entry in the Brewfile**, as `xc` has: compiles from a tag and needs no release work, but the tag is edited
   by hand for each update. **Chosen for now** by the owner.
3. **`install.sh` run by zimfw's `--on-pull`**: `zimfw update` would update the binary too, but toma would own an
   installer. Dropped in favour of Homebrew.

## Design

### `toma.plugin.zsh`, at the root of the toma repository

zimfw sources this file by its name. It:

1. Finds `toma` on the `PATH`. If it is missing, it does nothing and prints nothing.
2. Identifies the binary by its resolved path, modification time and size, using zsh builtins only.
3. Reads `${XDG_CACHE_HOME:-$HOME/.cache}/toma/init.zsh`, whose first line records the binary it came from.
4. If that line matches, sources the cache. No process starts.
5. Otherwise runs `toma init zsh` once, writes the cache whole (temporary file, then rename) and sources it.
6. If that run fails or prints nothing, leaves the old cache alone, does not source it, and prints one line to stderr.

It leaves no helper functions, variables or options behind in the shell.

### Documents

- `README.md`: the zimfw and Brewfile lines, beside the existing install steps.
- `AGENTS.md` and `PRODUCT.md`: both forbid a toma process at shell start. They gain one exception: the plugin runs
  `toma init zsh` once after the binary changes.

### Dotfiles

Add the two lines above. The `zmodule` line goes after `powerlevel10k` and before the local `keybindings` module, so
the owner's own bindings win. Cargo's `bin` is already on the `PATH` when zimfw loads.

To update toma: change the tag in the Brewfile, then run `brew bundle`. The next shell refreshes the hook.

## Tests

Written first, against real `zsh -f` sessions with a stub `toma` that counts its runs:

- no toma on the `PATH`: no output, no error;
- first start: one run, and `⌃X⌃X` is bound;
- second start: no run, and `⌃X⌃X` is bound;
- changed binary: one run, and the new hook is loaded;
- failing or silent binary: one line on stderr, the shell starts, the stale hook is not loaded.

Then one check by hand in the owner's shell, after `zimfw install`.

## Order

The plugin must be on toma's `main` before the `.zimrc` line is added, because zimfw installs from GitHub.

## Left to the builder

Names inside the plugin, the wording of the stderr line, and where the tests live.
