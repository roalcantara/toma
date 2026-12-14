# toma

## Project Name and Description

`toma` (*"toma aí — your command"*) is a standalone Rust tool that turns plain English into an editable shell command,
inline at your zsh prompt. Press `⌃X⌃X`, describe what you want, stream the answer below the request, cycle or refine
alternatives with `Tab`, and seal the command onto your shell line with `Enter` without ever executing model output.

## Technology Stack

- Rust 1.99+ (edition 2024), Cargo workspace (`toma-core` + `toma`)
- Ratatouille inline viewport + Crossterm on Tokio
- Clap for CLI, serde + toml + serde_json for configuration and streaming events
- mise for tool versions and tasks; hk for git hooks and quality gates

## Project Architecture

| Crate / folder     | Role                                                                                          |
| ------------------ | --------------------------------------------------------------------------------------------- |
| `crates/toma-core` | Pure domain: session state machine, prompt builder, candidate clean-up, risky check, settings |
| `crates/toma`      | CLI, config, backends (`omp-json`, `lines`), inline UI, zsh hook and hand-off                 |
| `toma.plugin.zsh`  | zsh plugin: loads the hook of the installed `toma` from a cache                               |

`toma-core` never depends on `ratatui`, `crossterm`, `tokio`, `tui-textarea`, or `toma`; the `core-purity` hk step
enforces it. See [CONTEXT.md](CONTEXT.md) for the vocabulary and [docs/adr](docs/adr) for architectural decisions.

## Getting Started

**1. Install the binary** in one of these ways; both compile it, so they need Rust.

From a Brewfile, at a [released version](https://github.com/roalcantara/toma/releases):

```ruby
cargo "toma", source: "https://github.com/roalcantara/toma?tag=v0.1.0"
```

From a clone of this repository:

```bash
cargo install --locked --path crates/toma
```

Either way `toma --version` prints `0.0.0`: only the release archives carry their version.

**2. Load the hook** in one of these ways, not both.

With [zimfw](https://zimfw.sh), add this to `~/.zimrc` and run `zimfw install`:

```zsh
zmodule roalcantara/toma
```

`toma` must be on the `PATH` before zimfw loads (Cargo installs it in `~/.cargo/bin` by default); without it, the plugin
does nothing.

Without a plugin manager, add this to `~/.zshrc`:

```zsh
eval "$(toma init zsh)"
```

**Update.** Change the tag in the Brewfile, run `brew bundle`, and open a new shell. The plugin refreshes its copy of the
hook by itself; `zimfw update` updates the plugin, not the binary.

**Keys (defaults, all configurable).**

| Key          | Action                                                       |
| ------------ | ------------------------------------------------------------ |
| `⌃X⌃X`       | Enter ask mode on the current prompt line                    |
| `Enter`      | Ask (when empty), seal shown command, or retry on error      |
| `Tab`        | Ask, cycle to next alternative, refine if edited, or retry   |
| `Shift-Tab`  | Previous alternative                                         |
| `⌃T`         | Cycle role (keeps model)                                     |
| `⌃P`         | Cycle model (keeps role)                                     |
| `Esc` / `⌃C` | Cancel running ask and restore the request on the shell line |

**Backends.**

Configured in `~/.config/toma/config.toml` (or `$TOMA_CONFIG`). A built-in `omp` entry (`format = "omp-json"`) works
with no config file. Any command-line model tool can be added with `format = "lines"`:

```toml
backend = "omp"

[backends.omp]
format = "omp-json"

[backends.llm]
format = "lines"
command = ["llm", "-m", "{model}", "-s", "{system}", "{user}"]
models = ["gpt-6-luna", "claude-haiku-4-5"]
roles = ["default"]
```

**Privacy — what leaves the machine.**

What leaves the machine per ask: the request, the previous alternative when refining, the OS, the shell, the current
directory path, its top-level entry names (≤ 40) and the git branch. No file contents, history or environment.

## Project Structure

Tracked folders at the root (`crates/`, `docs/`, `.github/`, and `.mise/`); the `root-layout` hk step rejects
unexpected top-level folders.

```text
.github/
  workflows/   GitHub Actions CI/CD workflow
  release/     locked semantic-release toolchain
.mise/
  locks/       locked pipx/npm tool dependencies for mise
crates/
  toma-core/   pure domain logic (no terminal, async runtime, or UI dependencies)
  toma/        binary, config, backends, inline UI, shell hook and hand-off
docs/
  adr/         architecture decision records
```

## Key Features

- Inline ask mode at the prompt (`⇒ ` replaces the input line; `❯ ` streams below it).
- Backend-agnostic configuration: rich streaming via `omp-json`, or any CLI model tool via `lines`.
- Independent role and model selection remembered within the shell session.
- Up to 5 single-line alternatives with Tab cycling and refinement.
- Risky-command warning styling; model output is never executed and requests are never written to shell history.

## Development Workflow

| Command            | Does                                                                           |
| ------------------ | ------------------------------------------------------------------------------ |
| `mise run setup`   | Install tools, fetch crates, and install git hooks                             |
| `mise run gate`    | Run all quality gates in order (`--fast` for inner loop)                       |
| `mise run audit`   | Run full gate plus release security checks (`zizmor`, `gitleaks`) and coverage |
| `mise run release` | Run `semantic-release` using the locked toolchain in `.github/release`         |
| `hk check --all`   | Run all baseline repository checks                                             |

## Coding Standards

- Follow [AGENTS.md](AGENTS.md) and [CONTEXT.md](CONTEXT.md).
- `unsafe_code = "forbid"`, clippy `pedantic` with `-D warnings`, no `unwrap`/`expect`/`print_*` in production code.
- One concept per file, `module.rs` + `module/` (no `mod.rs`).

## Testing

```bash
cargo nextest run --workspace --locked
cargo test --doc --workspace --locked
```

## Contributing

Every change must pass `mise run gate` and follow Conventional Commits with a sentence-case subject (≤ 72 characters).
Pending roadmap items live in [TODO.md](TODO.md).

## License

[MIT](LICENSE).
