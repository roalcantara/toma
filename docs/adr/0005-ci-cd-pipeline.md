# 0005. Self-contained CI/CD pipeline with GitHub Actions and semantic-release

- Status: accepted
- Date: 2026-12-14

## Context

`toma` had local quality gates (`mise run gate`, `hk check --all`) and a versioned workspace manifest (`0.1.0`), but no
continuous integration workflow, automated release packaging, or release publishing pipeline. Every pull request needs
automated verification on Linux and macOS, plus proof that the release archives build, unpack, report the right version,
and run without a terminal or network. Releases on `main` must not commit back to `main`, which would conflict with
branch rulesets and risk duplicate releases if tagging failed.

## Decision

Add a single GitHub Actions workflow (`.github/workflows/ci.yml`) backed by repository scripts and a locked
`semantic-release` toolchain in `.github/release/`:

- Run `mise run audit` on Linux (full gate, `HK_PROFILE=release` security checks, and coverage) and `mise run gate` on
  macOS, plus an `install` job verifying `cargo install --path crates/toma --locked` with `TOMA_VERSION=0.0.0-ci`.
  Omit an `msrv` job while `rust-version` (`1.99`) matches the pinned toolchain (`1.99.0`).
- Build, checksum, unpack, and trial-run (`--version` and `init zsh` with stdin from `/dev/null`) release archives for
  `aarch64-apple-darwin` and `x86_64-apple-darwin` on every pull request (`0.0.0-ci`) and on `main` when a release is
  due.
- Gate merges on a fail-closed `Ready to merge` job (`.github/ready.sh`) that blocks on any failed, cancelled, missing,
  unreadable, or skipped job, allowing skipped `build` only on `main` when no release is due.
- Keep `Cargo.toml` at `version = "0.0.0"` and inject the release version at build time through `TOMA_VERSION`
  (`crates/toma/src/version.rs`). Compute versions and GitHub Release notes from Conventional Commits via
  `semantic-release` (`feat` minor, `fix`/`perf` patch, breaking changes minor pre-1.0), verify prior `v*` tags have
  releases (`.github/check-releases.sh`), attest archives with `actions/attest`, and publish without committing back to
  `main`.
- Pin all GitHub Actions by commit SHA, lock mise tools in `mise.lock` for `linux-x64` and `macos-arm64`, lock
  `semantic-release` in `.github/release/package-lock.json` (`npm ci --ignore-scripts`), and configure Dependabot with
  a 7-day cooldown (`.github/dependabot.yml`).

## Consequences

- Every pull request exercises the exact packaging and trial-run path before merge, and `main` publishes attested
  macOS archives automatically on releasing commits.
- GitHub Releases are the canonical changelog; `Cargo.toml` stays at `0.0.0` (acceptable while `publish = false`).
- Tool updates in `mise.toml` require `mise lock` so CI's `--locked` installs stay reproducible.
- `main` requires a baseline `v0.0.1` tag on the initial commit (with no GitHub Release), non-squash merges (or PR
  title Conventional Commit checks), and a ruleset requiring `Ready to merge`.
