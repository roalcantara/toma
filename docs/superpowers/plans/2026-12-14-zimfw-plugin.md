# zimfw Plugin Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Load toma's zsh hook with one `zmodule` line, from a cache that always matches the installed binary.

**Architecture:** A new `toma.plugin.zsh` at the repository root, which zimfw sources by name. It caches the output of
`toma init zsh` and runs toma again only when the binary changes. The binary comes from a Cargo entry in the Brewfile.

**Tech Stack:** zsh 5.9 (builtins and `zsh/stat`), Rust integration tests with `tempfile`.

**Spec:** [2026-12-14-zimfw-plugin-design.md](../specs/2026-12-14-zimfw-plugin-design.md)

## Global Constraints

- A normal shell start runs no toma process. One run of `toma init zsh` is allowed after the binary changes.
- The cache is `${XDG_CACHE_HOME:-$HOME/.cache}/toma/init.zsh`. Its first line is
  `# toma-init <resolved path> <mtime> <size>`.
- The plugin leaves no helper functions, variables or options behind.
- `toma init zsh` and `crates/toma/src/shell/zsh.zsh` do not change.
- Quality gates and lint thresholds do not change. `mise run gate` passes before the branch is handed over.
- Commits: Conventional Commits, sentence-case subject, at most 72 characters, paths staged by name.

## Review Focus

Each line has a test in Task 1.

- The cache folder cannot be written: the hook still loads, at the cost of one run per shell.
- The user's shell sets `noclobber`, `ksharrays`, `shwordsplit` or `nounset`: the plugin loads, and the options stay.
- The cache path contains a space: the plugin loads, and the second start runs nothing.
- The binary breaks after a good start: the old hook is not loaded, and the old cache file is kept.
- The plugin is sourced under `errexit` with no toma installed: the shell does not exit.

---

### Task 1: The plugin

**Files:**

- Create: `toma.plugin.zsh`
- Test: `crates/toma/tests/zsh_plugin.rs`

**Interfaces:**

- Consumes: `toma init zsh`, which prints the hook. The hook defines `_toma_ask` and binds it to `^X^X` in the `emacs`
  and `viins` keymaps.
- Produces: `toma.plugin.zsh`, which returns 0 when sourced, in every case.

- [ ] **Step 1: Write the failing tests**

Each test has its own `TempDir` with `bin/` and a cache folder. A helper writes `bin/toma`, an executable `/bin/sh` stub
that adds one line to a `runs` file, then prints `crates/toma/src/shell/zsh.zsh`. A second helper runs
`zsh -f -c '<setopt line>; path=(<bin> /usr/bin /bin); source <repo>/toma.plugin.zsh; <probe>'` with `XDG_CACHE_HOME`
set, and returns stdout, stderr and the exit status. `BOUND` is `"^X^X" _toma_ask`, quotes included; the probe is
`bindkey -M emacs '^X^X'; bindkey -M viins '^X^X'`.

| Test                                      | Asserts                                                                             |
| ----------------------------------------- | ----------------------------------------------------------------------------------- |
| `first_start_runs_toma_once_and_binds`    | 1 run; stdout has `BOUND` twice; stderr empty; cache starts with `# toma-init `     |
| `second_start_runs_nothing_and_binds`     | after two starts: 1 run; `BOUND` twice                                              |
| `changed_binary_refreshes_the_hook`       | stub rewritten to print `HOOK=new`: 2 runs; a probe of `$HOOK` prints `new`         |
| `missing_toma_is_silent`                  | under `setopt errexit`: exit 0; stderr empty; no `BOUND`; no cache file             |
| `failing_toma_warns_once_and_keeps_cache` | good start, then stub `exit 3`: exit 0; 1 line on stderr; no `BOUND`; cache equal   |
| `empty_hook_warns_once`                   | stub prints nothing: exit 0; 1 line on stderr; no cache file                        |
| `unwritable_cache_still_binds`            | `XDG_CACHE_HOME` is below a regular file: `BOUND` twice; stderr empty               |
| `cache_path_with_a_space_is_reused`       | cache folder `a b`: after two starts, 1 run                                         |
| `user_options_survive`                    | with `noclobber ksharrays shwordsplit nounset`: `BOUND` twice; `setopt` is the same |
| `nothing_leaks`                           | functions added: only `_toma_ask`, `_toma_log`; parameters added: none              |

The stderr line is ``toma: `toma init zsh` failed; run it to see why``.

- [ ] **Step 2: Run them to see them fail**

Run: `cargo nextest run -p toma --test zsh_plugin`
Expected: FAIL, zsh reports `no such file or directory: …/toma.plugin.zsh`.

- [ ] **Step 3: Write `toma.plugin.zsh`**

An anonymous function under `emulate -L zsh` decides whether the cache can be sourced, and the file sources it outside
that function, so the hook's own globals stay global:

```zsh
if () {
  # returns 0: the cache matches the binary; source it
  # returns 1: nothing more to do (no toma, a failed run, or a hook already loaded with eval)
}; then
  source ${XDG_CACHE_HOME:-$HOME/.cache}/toma/init.zsh
fi
```

Inside, in this order:

1. Take the binary from `$commands[toma]`; return 1 if it is not there.
2. Build the key from `${bin:A}` and `zstat`'s `mtime` and `size` (`zmodload -F zsh/stat b:zstat`).
3. Compare it with the cache's first line, read with `read -r`; return 0 if they match.
4. Run `command $bin init zsh </dev/null 2>/dev/null`. On failure or empty output, print the line above, return 1.
5. Write key and hook to `$cache.$$`, then `mv -f` it into place; return 0.
6. If any part of step 5 fails, `eval` the hook and return 1.

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo nextest run -p toma --test zsh_plugin`
Expected: 10 passed.

- [ ] **Step 5: Commit**

```bash
hk fix --all
git add toma.plugin.zsh crates/toma/tests/zsh_plugin.rs
git commit -m "feat: Load the zsh hook as a zimfw plugin"
```

### Task 2: The documents

**Files:**

- Create: `docs/adr/0006-zsh-plugin-hook-cache.md`
- Modify: `README.md`, `AGENTS.md`, `PRODUCT.md`, `DESIGN.md`, `CONTEXT.md`, `TODO.md`, `docs/design.feature`,
  `docs/toma.feature`

**Interfaces:**

- Consumes: the behaviour of `toma.plugin.zsh` from Task 1.
- Produces: the install lines Task 3 copies into the dotfiles.

- [ ] **Step 1: Write ADR 0006**, in the format of ADR 0005. It records the context (zimfw follows `main`, the binary
      follows a tag), the decision (cache `toma init zsh`, keyed by path, mtime and size), the rejected options (source
      `zsh.zsh` from the repository, which can differ from the binary; `--on-pull` with `install.sh`) and the
      consequences (one run after a change; the tap is later work).

- [ ] **Step 2: Update `README.md`**. Split Getting Started into installing the binary (the existing
      `cargo install --path`, or the Brewfile line) and loading the hook (the `.zimrc` line, or the existing `eval`
      line, one of the two). State how to update: change the tag, run `brew bundle`, open a new shell. Say that a Cargo
      install reports version `0.0.0`. Add `toma.plugin.zsh` to the Project Architecture table.

- [ ] **Step 3: Add the exception to the rules**. `AGENTS.md` ("No process at shell start") and `PRODUCT.md`
      (principle 5 and the first anti-goal): `toma.plugin.zsh` runs `toma init zsh` once after the binary changes. Add
      `toma.plugin.zsh` to the repository map in `AGENTS.md`, and to the Install note in `DESIGN.md`.

- [ ] **Step 4: Add two terms to `CONTEXT.md`**:
      **hook**: the zsh code printed by `toma init zsh`;
      **plugin**: `toma.plugin.zsh`, which loads the hook from a cache that matches the installed binary.

- [ ] **Step 5: Update both feature files**. In "Shell start shows nothing and runs nothing", add
      `Given the toma binary has not changed since the last shell started`. After it, add:

```gherkin
Scenario: The first shell after toma changes refreshes the hook
  Given toma is loaded by its zsh plugin
    And the toma binary has changed since the last shell started
   When a new shell starts
   Then "toma init zsh" runs once and its hook is cached
    And the next shell runs no toma process
```

- [ ] **Step 6: Add the tap to `TODO.md`**, as `r016`, after `r015` and in its format: "Homebrew tap with prebuilt
      binaries, once toma is stable", priority low, tags `roadmap, release`.

- [ ] **Step 7: Run the whole gate**

Run: `hk fix --all && mise run gate`
Expected: exit status 0.

- [ ] **Step 8: Commit**

```bash
git add docs/adr/0006-zsh-plugin-hook-cache.md README.md AGENTS.md PRODUCT.md DESIGN.md CONTEXT.md TODO.md \
  docs/design.feature docs/toma.feature
git commit -m "docs: Describe the zimfw plugin and the Cargo install"
```

### Task 3: The owner's dotfiles

Starts only after Task 1 is on toma's `main`: zimfw installs from GitHub.

**Files** (in `~/.local/share/dots`, a separate repository):

- Modify: `config/homebrew/Brewfile`, after the `xc` line
- Modify: `config/zsh/.zimrc`, after the `powerlevel10k` line

- [ ] **Step 1: Check the dotfiles** with `git status --short`. Leave any change already there alone.

- [ ] **Step 2: Add the Brewfile line**, with the latest toma release as the tag (merging Task 1 publishes one):

```ruby
cargo "toma", source: "https://github.com/roalcantara/toma?tag=v0.1.0"  # toma: plain English to a shell command (built from git, needs rust above)
```

- [ ] **Step 3: Add the `.zimrc` line**:

```zsh
zmodule roalcantara/toma --if '[[ -z "$ZSH_MINIMAL_TERMINAL" ]]'  # ⌃X⌃X: plain English to a shell command; does nothing without toma
```

- [ ] **Step 4: Install both**

Run the Brewfile's Cargo line by hand, so `brew bundle` changes nothing else:
`cargo install --locked --git https://github.com/roalcantara/toma --tag <tag> toma`, then `zsh -ic 'zimfw install'`.
Expected: both exit 0.

- [ ] **Step 5: Check a new shell**

Run: `zsh -ic 'bindkey "^X^X"'`
Expected: `"^X^X" _toma_ask`. Then the owner opens a terminal and presses `⌃X⌃X`.

- [ ] **Step 6: Commit in the dotfiles**, only if the owner asks, following that repository's own rules.
