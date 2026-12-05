# Trim mise.toml to what the repo needs

## Outcome (2026-12-05)

Approach A was carried out and then partly reversed. Handing tools over to Homebrew saved nothing, because mise caches
the tools it installs. It also made the gate depend on PATH order: macOS ships an unrelated `/usr/bin/mdschema`,
and the `branch` step needed `cchk` from `~/.local/bin`. Nothing recorded the Homebrew versions. Commit `7b02a7e`
pins again every tool the gate runs, at its latest release: 18 tools, plus `node` and `uv` for the npm and pipx ones.
The gate passes with only `mise` and the system PATH.

Kept from this design:

- the yanked `pin-project-lite` fix;
- no `jactionlint`, `pinact` or `zizmor` until r015;
- no `cargo-binstall`, `python` or lockfile settings;
- the latest versions, Rust 1.100.1 and hk 2.15.0.

The sections below record the design as approved.

## Intent

Keep in `mise.toml` only the tools this repo needs and that the owner's Mac cannot supply, so there is less to pin
and keep up to date. CI tooling is decided later, with r015 (CI workflows and release automation). The work goes on
branch `chore/xcheck-todo`, and the yanked `pin-project-lite` that fails `cargo deny` is fixed first.

## Goals

- `mise run gate` passes again: bump the yanked `pin-project-lite 0.2.17`.
- `mise.toml` drops every tool that guards nothing today, or that Homebrew already provides.
- The tools that stay in mise, and the crates in `Cargo.lock`, move to their latest versions; the full gate passes.

## Non-goals

- Anything about CI: workflows, Linux runners, lockfiles for other platforms. All of it waits for r015.
- Upgrading Homebrew tools. That changes the whole machine; outdated ones are listed for the owner instead.

## Anti-goals

- A gate that passes only because a step was dropped without saying so. Every step removed is named in its commit.
- Lowering any lint or quality threshold.

## Approaches

- **A. Keep in mise only the tools the Mac lacks (chosen).** Remove the workflow linters, the runtimes that only run
  other tools, and the tools Homebrew already provides. Six tools stay pinned.
- B. Remove every pin from mise and install the rest globally. Rejected: four Rust test and audit tools would then
  depend on the global setup, with nothing in the repo recording their versions.
- C. Hand tools over to Homebrew but keep the workflow linters. Rejected: they guard workflows that do not exist.

## Design

1. **Fix the yanked crate:** `cargo update -p pin-project-lite`. Commit it on its own.
2. **Trim `mise.toml`:**
   - Remove the workflow linters `jactionlint`, `pinact` and `zizmor`, along with their `hk.pkl` steps
     (`actionlint`, `pinact`, `zizmor`) and the `pinact_token` helper.
   - Remove `cargo-binstall`, `node`, `python` and `uv`. Homebrew's `node` and `uv` take over from them, and `cchk`
     is already on PATH.
   - Hand over to Homebrew: `gitleaks`, `mdschema`, `dprint`, `hk`, `ls-lint`, `commit-check` (`cchk`), `pkl`,
     `shellcheck`, `shfmt`, `taplo`, `tombi` and `quick-commitlint`.
   - Remove the `lockfile_platforms` setting and the lockfile and pipx comments. No `mise.lock` or `.mise/locks`
     exists in the repo.
   - Keep `cargo:cargo-deny`, `cargo:cargo-llvm-cov`, `cargo:cargo-machete`, `cargo:cargo-nextest`, `typos` and
     `npm:jscpd`.
   - `hk.pkl` steps keep calling `mise exec -- <tool>`. For a tool mise does not pin, that runs the one on PATH.
3. **Update to latest:** run `mise upgrade --bump` for the six remaining pins, and `cargo update` for
   `Cargo.lock`, kept within the semver ranges in `Cargo.toml`. Fix whatever breaks. Run `brew outdated` on the
   tools handed over, and report the result.
4. **Verify:** `mise run gate` passes in full, and `hk check --all` passes when run from a fresh shell.

## Left to the builder

- Mentions of removed tools in `README.md`, `AGENTS.md`, `tombi.toml` or `deny.toml`: update or delete them.
- Whether to bump `min_version` to the installed mise.
- How to split the work into commits: one per numbered step above is the default.
