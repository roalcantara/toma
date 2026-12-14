# AGENTS.md

## Project overview

`toma` ("toma aí — your command"): a standalone Rust tool that turns plain English into an editable shell command,
inline at the zsh prompt, with backends chosen in TOML (`fm`, the default, `omp-json`, `lines`).

## Repository map

- `crates/toma-core/`: pure domain logic (session state machine, prompt builder, candidate clean-up, risky check,
  backend events and settings trait). No UI, terminal, or async runtime dependency.
- `crates/toma/`: binary crate (CLI, config, `omp-json` and `lines` backends, ratatui inline UI on tokio, zsh hook,
  hand-off).
- `toma.plugin.zsh`: zsh plugin that zimfw sources; loads the installed binary's hook from a cache.
- `.github/`: GitHub Actions CI/CD workflow, packaging/gate scripts, Dependabot config, and locked `semantic-release`
  toolchain (`.github/release/`).
- `docs/adr/`: architecture decision records.
- `PRODUCT.md`: why `toma` exists, users, principles, and anti-goals.
- `DESIGN.md`: states 0–10 as text frames, exact copy, and styles. Read before any UI change.
- `CONTEXT.md`: domain vocabulary.
- `TODO.md`: pending roadmap items managed with the `todo` CLI.

## Core engineering rules

- `toma-core` must never depend on `ratatui`, `crossterm`, `tokio`, `tui-textarea`, or `toma`, directly or
  transitively. The `core-purity` hk step enforces it; do not bypass it.
- Keep quality gates and lint thresholds unchanged (`unsafe_code = "forbid"`, clippy `pedantic`, `-D warnings`). No
  crate- or module-wide `allow`; use scoped `#[expect(…, reason = "…")]` only.
- Never execute model output, never write requests to shell history, and never lose the zsh line on any exit path
  (accept, leave, error, timeout, panic): leaving gives it back as it was before `⌃X⌃X`, and the record keeps the
  request.
- Every backend subprocess runs with stdin closed (`Stdio::null()`), argv passed as a vector (never via a shell), in
  its own process group, and kills the entire process group on cancel.
- No process at shell start: `toma init zsh` only defines the widget, its key binding, the `prompt_toma` segment and a
  `preexec` hook. One exception: `toma.plugin.zsh` runs `toma init zsh` once after the binary changes, to refresh its
  cache ([ADR 0006](docs/adr/0006-zsh-plugin-hook-cache.md)).

## Naming conventions

- Crate directories kebab-case; Rust files and modules snake_case; one concept per file.
- Prefer `module.rs` with `module/` children; no `mod.rs`.
- Use the domain vocabulary in [CONTEXT.md](CONTEXT.md).

## Setup

```bash
mise run setup
```

## Validation

```bash
mise run gate
```

It runs, in order, stopping at the first failure: `cargo nextest run`, `cargo test --doc`, `cargo clippy -D warnings`,
`cargo build --release`, `hk check --all`, `cargo deny check`, and `cargo doc -D warnings`.

`mise run audit` runs the full CI check suite: the gate's checks through hk's `candidate` and `release` profiles, plus
coverage, full-history gitleaks and zizmor. Release builds inject the version at compile time via `TOMA_VERSION`
(`crates/toma/src/version.rs`), keeping `Cargo.toml` at `0.0.0`.

## Testing expectations

- Write the failing test first. Unit tests sit beside the code in `#[cfg(test)]` modules; integration and end-to-end
  tests live in `crates/*/tests/`.
- UI states are verified with ratatui `TestBackend` and `insta` snapshots.

## Commits

Conventional Commits with a sentence-case subject, at most 72 characters.

Stage named paths with `git add <paths>`, then run `git commit`; never `git commit <paths>` and never `git commit -a`.
Format with `hk fix --all` before running the gate; `hk check --all` and `mise run gate` only check.
