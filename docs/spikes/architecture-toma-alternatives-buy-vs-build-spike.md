---
title: "Can an existing tool replace toma? (buy vs build)"
category: "Architecture & Design"
status: "🟢 Complete"
priority: "High"
timebox: "1 day"
created: 2026-12-05
updated: 2026-12-05
owner: "roalcantara"
tags: ["technical-spike", "architecture", "research", "buy-vs-build"]
---

# Can an existing tool replace toma? (buy vs build)

## Summary

**Spike Objective:** Decide whether toma should be retired in favour of an existing tool that turns plain English into
an editable shell command at the zsh prompt.

**Why This Matters:** Buy is preferred over build. toma is 33 commits and ~6.6k lines of Rust old (started
2026-11-17) and its roadmap (r001–r005) adds more to build and maintain. If a maintained tool already covers the need,
every further hour on toma is waste.

**Timebox:** 1 day of desk research and a proof of concept.

**Decision Deadline:** Before any work starts on r001 (memory and ask history store).

## Research Question(s)

**Primary Question:** Does any existing tool meet toma's hard requirements well enough that toma can be retired?

**Secondary Questions:**

- Which tools exist in this space, and how alive are they?
- Which of toma's requirements does the nearest tool miss, and could a small upstream contribution close the gap?
- Can Apple's on-device model (`fm`) drive a third-party tool without toma?

## Investigation Plan

### Research Tasks

- [x] Search GitHub, awesome-zsh-plugins, Warp-alternative lists and Apple `fm` write-ups for similar tools
- [x] Inventory each tool: description, references, stack, highlights, stars and last push (`gh api`, 2026-12-05)
- [x] Score the shortlist against toma's hard requirements from [PRODUCT.md](../../PRODUCT.md)
- [x] Proof of concept: drive the nearest candidate (zsh-ai-cmd) with Apple's on-device model through `fm serve`

### Success Criteria

**This spike is complete when:**

- [x] Every tool found is inventoried with references
- [x] Each shortlisted tool is scored against the same requirements
- [x] A recommendation is documented
- [x] The `fm` integration path is proven or disproven by a prototype
- [x] The operator has decided: keep building toma (R7 is a must-have)

## Technical Context

**Related Components:** the whole product. A retire decision supersedes the roadmap in [TODO.md](../../TODO.md).

**Dependencies:** r001–r005 in TODO.md wait on this decision.

**Constraints:** toma's hard requirements, taken from PRODUCT.md's principles and anti-goals:

| ID | Requirement                                                                                           |
| -- | ----------------------------------------------------------------------------------------------------- |
| R1 | Inline at the zsh line; the result lands on the line as editable text; model output is never executed |
| R2 | Never lose the zsh line (leave, error, timeout give it back); requests never reach shell history      |
| R3 | Apple's on-device model (`fm`) works by default, with nothing to install or keep running              |
| R4 | `omp` with role and model switching, and any CLI model tool plugged in by config                      |
| R5 | No daemon and no process at shell start                                                               |
| R6 | Streaming answer, several alternatives to cycle, refine the request in place                          |
| R7 | Pick the backend, model and role at will, per request, with a key inside the widget                   |

## Research Findings

### Investigation Results

#### Inventory

Stars and last push are from the GitHub API on 2026-12-05.

**A. zsh widgets: request at the prompt, command into the buffer (same category as toma)**

| Tool                                                                                               | Stack               | ★ / last push             | Highlights                                                                                                                                                                                                                                                                                                                  |
| -------------------------------------------------------------------------------------------------- | ------------------- | ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [kylesnowschwartz/zsh-ai-cmd][zac]                                                                 | zsh + curl + jq     | 108 / 2026-09             | `⌃Z` → ghost-text suggestion; `⌃Z` again cycles alternatives `⟲ 1/3`; destructive commands tinted red with `⚠`; drops commands that would leave the shell waiting for more input; 8 providers (Anthropic, OpenAI, Gemini, DeepSeek, Ollama, LM Studio, Copilot, Claude Code CLI); keys from env, Keychain or a command; MIT |
| [matheusml/zsh-ai][zsh-ai]                                                                         | zsh + curl + perl   | 232 / 2026-12             | Type `# request`, press Enter, the command replaces the line; sends cwd, nearby files, git state; hosted providers, Ollama, and Apfel for Apple's on-device model; Homebrew tap; MIT                                                                                                                                        |
| [hex/zsh-ai-prompt][hex]                                                                           | zsh                 | 3 / 2026-10               | `⌥A` enters an AI mode on the line; spinner; Esc/⌃C cancel; original buffer restored on any failure; Claude CLI by default, OpenAI, Gemini, Grok, Ollama; MIT                                                                                                                                                               |
| [championswimmer/zsh-llm-assist][zla]                                                              | zsh + Python        | 9 / 2026-11               | `⌃X s` suggest, `⌃X e` explain; wraps CLI tools only (copilot, gemini, claude, codex, opencode, pi, …), the closest thing to toma's `lines` format; non-blocking spinner; MIT                                                                                                                                               |
| [cenzwong/zphrase][zphrase]                                                                        | zsh + jq + `fm`     | 0 / 2026-11               | Requests start with `>` then Enter; uses Apple's `fm` with a JSON schema; prompts in plain-text files; rebinds Enter globally; early prototype, no licence                                                                                                                                                                  |
| [insprd/ghst][ghst]                                                                                | Python daemon + zsh | 2 / 2026-11               | Ghost-text autocomplete as you type, `⌃G` NL→command with `⌃Z` undo, `⌃R` semantic history search; OpenAI/Anthropic; runs a daemon (toma anti-goal); MIT                                                                                                                                                                    |
| [oguzbilgic/aish][aish]                                                                            | zsh + curl          | 5 / 2026-09               | Warp-style completion of the command you started, ~300 lines; wraps the session in `script(1)` to read command output; MIT                                                                                                                                                                                                  |
| [hokupod/zshguy][zshguy]                                                                           | zsh                 | 1 / 2026-09               | LM Studio, Ollama or OpenAI-compatible; empty line → whole command, otherwise inserts at cursor; MIT                                                                                                                                                                                                                        |
| [skymoore/vibe-zsh][vibe]                                                                          | Go + zsh            | 6 / 2026-07               | `⌃G` NL→command for any OpenAI-compatible API, history menu; GPL-3.0                                                                                                                                                                                                                                                        |
| [shanemcd/ai-cmd][aicmd], [m5d215/zsh-ask-llm][ask], [tott/zsh-ai-complete][tott]                  | zsh                 | ≤ 8 / ≤ 2026-12           | Small single-provider widgets (Ollama, Claude/Ollama, OpenAI)                                                                                                                                                                                                                                                               |
| [Myzel394/zsh-copilot][zcop], [tom-doerr/zsh_codex][codex], [stefanheule/zsh-llm-suggestions][zls] | zsh / Python        | 179, 1733, 60 / 2024–2026 | Older OpenAI-first buffer-replace widgets; zsh_codex and zsh-llm-suggestions are stale                                                                                                                                                                                                                                      |

**B. CLIs with a zsh key binding that replaces the line**

| Tool                              | Stack                 | ★ / last push    | Highlights                                                                                                                                                                                                                                                    |
| --------------------------------- | --------------------- | ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [atuinsh/atuin][atuin] (Atuin AI) | Rust + Gleam server   | 32,878 / 2026-12 | Since v18.13: `?` on an empty prompt opens a TUI, Enter runs, Tab edits, `f` follows up; dangerous commands need Enter twice; needs an Atuin Hub account or the self-hosted [atuin-ai-server][atuin-srv] over any OpenAI-compatible endpoint; zsh, bash, fish |
| [TheR1D/shell_gpt][sgpt]          | Python                | 12,336 / 2026-07 | `sgpt --shell`, `⌃L` integration replaces the line; LiteLLM for local models ("not optimized for local models")                                                                                                                                               |
| [sigoden/aichat][aichat]          | Rust                  | 10,637 / 2026-02 | `-e` shell assistant, `⌥E` integration; 20+ providers including OpenAI-compatible; RAG, agents                                                                                                                                                                |
| [Deltik/shell-ai][shai]           | Rust                  | 28 / 2026-06     | `shai` suggest with a menu of options, `explain` citing man pages; `⌃G` binding; several providers                                                                                                                                                            |
| [sorchk/shellmate][shellmate]     | Rust                  | 0 / 2026-10      | Safety checker blocks dangerous commands; Ollama; zsh install                                                                                                                                                                                                 |
| [simonw/llm-cmd][llmcmd]          | Python (`llm` plugin) | 478 / 2025-05    | Command prefilled in a readline prompt; any `llm` model; stale                                                                                                                                                                                                |
| [BuilderIO/ai-shell][aishell]     | TypeScript            | 5,313 / 2026-01  | Menu: run, revise, copy; OpenAI only                                                                                                                                                                                                                          |

**C. Apple on-device (`fm`) command generators**

| Tool                   | Stack                     | ★ / last push | Highlights                                                                                                                                             |
| ---------------------- | ------------------------- | ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [es617/hunch][hunch]   | Python + FoundationModels | 45 / 2026-04  | Retrieves few-shot examples from 21k tldr pages to fix the 3B model's invented flags and Linux-isms; LoRA tooling; `--explain`; [write-up][hunch-blog] |
| [statico/llmac][llmac] | Swift                     | 3 / archived  | `cmd` shell function loads a command into the buffer                                                                                                   |
| Apple `fm` (macOS 27)  | system                    | n/a           | `fm respond` with JSON schema; `fm serve` is a Chat Completions server (verified locally, see PoC)                                                     |

**D. Out of category (agents, terminals, or dropped features)**

- [Warp][warp]: the original inline AI command prompt, but a terminal of its own; toma's users stay on Ghostty.
- [Kiro CLI][kiro] (ex Amazon Q): `kiro-cli translate` is a separate prompt; inline suggestions were removed in 3.0.0.
- [GitHub Copilot CLI][ghcop] (11,509 ★), [ForgeCode][forge] (7,642 ★), [TmuxAI][tmuxai] (1,987 ★),
  [Butterfish][butterfish] (551 ★), oh-my-pi `omp`: coding agents or assistants, not a request→command widget.

#### Scoring the shortlist against toma's requirements

✓ meets, ◐ partly or with extra setup, ✗ misses, ? not verified.

| Tool                        | R1 inline             | R2 line safe                | R3 `fm`                                      | R4 omp / any CLI         | R5 no daemon             | R6 stream / alts / refine | R7 switch at will |
| --------------------------- | --------------------- | --------------------------- | -------------------------------------------- | ------------------------ | ------------------------ | ------------------------- | ----------------- |
| **toma**                    | ✓ panel on the line   | ✓                           | ✓ built in                                   | ✓ `omp-json`, `lines`    | ✓                        | ✓ / ✓ / ✓                 | ✓ `⌃!` `⌃@` `⌃#`  |
| zsh-ai-cmd                  | ✓ ghost text          | ◐ request typed on the line | ◐ via `fm serve` (PoC)                       | ◐ Claude Code CLI only   | ✓ (`fm serve` must run)  | ✗ / ✓ / ✗                 | ✗ env vars        |
| zsh-ai                      | ✓ `#` + Enter         | ?                           | ◐ via Apfel                                  | ◐ hosted + T3 Code login | ✓                        | ✗ / ✗ / ✗                 | ✗ env vars        |
| Atuin AI                    | ◐ TUI, Tab to edit    | ✓                           | ◐ two servers (atuin-ai-server → `fm serve`) | ✗                        | ◐ `atuin` hooks at start | ✓ / ✗ / ✓ follow-up       | ? server config   |
| hex/zsh-ai-prompt           | ✓ AI mode on the line | ✓ restores buffer           | ✗                                            | ◐ Claude CLI             | ✓                        | ✗ / ✗ / ✗                 | ✗ env vars        |
| zsh-llm-assist              | ✓ replaces line       | ?                           | ✗                                            | ◐ fixed list of CLIs     | ✓                        | ✗ / ✗ / ✗                 | ✗ env vars        |
| zphrase                     | ✓ `>` + Enter         | ◐ rebinds Enter             | ✓ native                                     | ✗                        | ✓                        | ✗ / ✗ / ✗                 | ✗ `fm` only       |
| shell_gpt, aichat, shell-ai | ✓ key replaces line   | ?                           | ◐ OpenAI-compatible → `fm serve`             | ✗                        | ✓                        | ✗ / ✗ (shai: menu) / ✗    | ✗ flag or config  |
| ghst                        | ✓                     | ✓ `⌃Z` undo                 | ✗                                            | ✗                        | ✗ daemon                 | ✗ / ✗ / ✗                 | ✗ config file     |

No tool meets R3, R4 and R6 together, and none meets R7 at all: every alternative fixes its provider and model in
environment variables or a config file read at call time, so switching means editing `.zshrc` or wrapping the plugin in
a zsh function per backend (verified in each README; Atuin AI's release posts show no in-TUI model switch). The space is crowded with small, young widgets (most under 10 ★); the only large
project, Atuin, needs an account or a self-hosted server and has no `fm` or CLI backend.

### Prototype/Testing Notes

PoC on this Mac (macOS 27, `fm` at `/usr/bin/fm`), 2026-12-05:

1. `fm serve --port 19761` exposes `GET /v1/models` and `POST /v1/chat/completions` with model `system`. It streams SSE
   unless the request says `"stream": false`; then it returns a normal `chat.completion`. JSON-schema
   `response_format` works.
2. A plain (no schema) request for a `find` command failed with "The model's safety guardrails were triggered."
3. zsh-ai-cmd's OpenAI provider omits `stream: false`, so it cannot read `fm serve`. Its LM Studio provider sends it:
   `ZSH_AI_CMD_PROVIDER=lmstudio ZSH_AI_CMD_LMSTUDIO_HOST=localhost:19761 ZSH_AI_CMD_LMSTUDIO_MODEL=system` works
   with no code change.
4. Four requests through zsh-ai-cmd's own `_zsh_ai_cmd_call_api`:

   | Request                                        | Result                                                                              |
   | ---------------------------------------------- | ----------------------------------------------------------------------------------- |
   | show what is using port 3000                   | 2 s; first alternative `lsof -ti:3000 \| xargs kill -9` (destructive, wrong intent) |
   | find files larger than 100MB changed this week | 5 s; `rg … --size=+100M --modified-within=7` (flags do not exist)                   |
   | delete all .DS_Store files recursively         | no answer, 60 s timeout                                                             |
   | resize video.mp4 to 720p                       | no answer, 60 s timeout                                                             |

**Reading:** the buy path for `fm` is real and costs only configuration, but it needs `fm serve` running and the 3B
model's answers are poor without the prompt work toma or hunch do. Answer quality comes from the prompt and the model
more than from the widget, so the same model behind toma should be compared on the same four requests before deciding.

### External Resources

- Seeds: [insprd/ghst][ghst] ([write-up][ghst-blog]), [kylesnowschwartz/zsh-ai-cmd][zac]
- Lists: [awesome-zsh-plugins][awesome], [OpenAlternative: Warp][oa-warp], [TmuxAI: Warp alternatives][tmux-warp]
- Apple `fm`: [WWDC26 session 334][wwdc], [macOS 27 ships fm][fm-til], [fm one-liners][fm-blog],
  [The 3B wall][hunch-blog]
- Atuin AI: [v18.13 release][atuin-1813], [docs][atuin-docs], [self-hosting][atuin-self], [server OSS post][atuin-oss]
- Kiro: [autocomplete removal notice][kiro]

## Decision

### Recommendation

**Keep building toma, but only where it is unique.** The operator confirmed on 2026-12-05 that picking the backend at
will (R7) is a must-have: it is what makes the on-device `fm` model viable as the default, because a request it answers
badly is one key (`⌃!`) away from `omp` and a stronger model. No tool found offers R7, so there is nothing to buy.
Recorded as [ADR 0005](../adr/0005-keep-toma-over-alternatives.md).

### Rationale

- R7 is the deciding requirement. Every alternative binds one provider and model through environment variables or a
  config file; switching per request means editing `.zshrc` or wrapping the plugin in one zsh function per backend,
  which is rebuilding a slice of toma in shell.
- R7 also explains why the PoC result does not argue against toma: the 3B model's poor answers are acceptable only
  when a stronger backend is one key away.
- zsh-ai-cmd remains the closest tool (same "request on the line → command on the line, never run" model, alternatives
  cycle, destructive flag, incomplete-command filter, no daemon, MIT, 108 ★), but it misses R3 without a server, R4,
  R6 streaming and refine, and R7.
- Atuin AI is the strongest product but the wrong shape: an account or two servers, no `fm`, no CLI backends, no
  documented model switch.
- Everything else is smaller and younger than zsh-ai-cmd, needs a daemon, or is a different category.

### Implementation Notes

- Borrow, do not copy: zsh-ai-cmd's filter for commands that would leave the shell waiting for more input, and its
  destructive tint; hunch's tldr few-shot retrieval as the best-documented fix for the 3B model's invented flags.
- `fm serve` gives toma a second `fm` route (an OpenAI-compatible endpoint) if `fm respond` ever falls short; it needs
  `"stream": false` or an SSE reader, and plain (no schema) prompts can trip Apple's safety guardrails.
- Re-check this spike when a tool adds per-request backend switching inside its widget; that alone would reopen it.

### Follow-up Actions

- [x] Record the decision as an ADR in [docs/adr/](../adr/): keep toma; R7 is the reason
- [ ] Add R7 (switch backend, model and role at will) to PRODUCT.md's principles so it is not traded away later
- [ ] Review r001–r005 in TODO.md against the inventory and cut anything an alternative already does well
- [ ] Run toma's `fm` backend on the four PoC requests and record results beside the table above
- [ ] Open TODO items for the borrowed ideas (incomplete-command filter, tldr few-shot retrieval)

## Borrowing review

A last pass over each tool's best features, ranked for toma, real gaps first (2026-12-05). The ranking is driven by
one fact: `fm` is the default backend and still unbuilt, and the bare 3B model gets about 40% of shell requests right
(hunch's 100-request benchmark). The gaps that matter most are the ones that make `fm` good enough to stay the default.

### P0: real gaps

| ID | Idea                                                                                                 | Source                                                                                           | Why it is a gap                                                                                                                                                                                                                                            |
| -- | ---------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A  | Fixed corpus of requests run against every backend, scoring correctness and latency                  | zsh-ai-cmd (19 prompts, provider comparison), zsh-llm-assist (`benchmark/`), hunch (100 prompts) | toma cannot measure answer quality; every prompt change is a guess without it. Comes first.                                                                                                                                                                |
| B  | Few-shot examples retrieved from tldr pages for `fm`                                                 | hunch                                                                                            | ~40% → ~83% correct on-device at ~0.4 s. The 3B model copies patterns, it does not reason: man pages did not help, solved examples did. First step: hunch itself as a `lines` backend, measured with A; build retrieval into toma only if it clearly wins. |
| C  | Tell the model which tools are installed (fd, rg, gsed, jq…) and that macOS means BSD flags          | vibe-zsh (OS-aware generation)                                                                   | toma's prompt only says `OS: macos`; DESIGN.md's own example request has to say "use fd if Homebrew installed it".                                                                                                                                         |
| D  | Let the model return 1–5 alternatives; hide the counter for one                                      | zsh-ai-cmd (`⟲ 1/3` only when several approaches make sense)                                     | The `fm` design forces exactly five; a small model pads with junk.                                                                                                                                                                                         |
| E  | Drop commands that would leave the shell waiting for input (open quote, trailing `&&`, `\`, heredoc) | zsh-ai-cmd                                                                                       | toma's clean-up does not check this. The risky tint is already covered (DESIGN.md frame 14).                                                                                                                                                               |

### P1: worth doing

| ID | Idea                                                                                                         | Source                                                             | Note                                                                                                         |
| -- | ------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------ |
| F  | After a failed command, `⌃X⌃X` seeds the request with the command and its exit status                        | hunch (not-found and failure hooks)                                | The game-changing one: reuses toma's existing `preexec` hook, no extra process.                              |
| G  | User text appended to the system prompt in `config.toml` ("prefer rg over grep")                             | zsh-ai (`ZSH_AI_PROMPT_EXTEND`), hex/zsh-ai-prompt (system prompt) | toma's prompt is fixed in code.                                                                              |
| H  | Cache answers by request, backend, model and context                                                         | vibe-zsh (24 h cache, ~5 ms hits)                                  | A file on disk, no daemon.                                                                                   |
| I  | Backend-entry presets for CLI tools: Claude CLI as a plain model call (tools, hooks, MCP off), Gemini, Codex | hex/zsh-ai-prompt, zsh-llm-assist                                  | Document the cost: ~6.7 s per request through a CLI (zsh-llm-assist benchmark) against < 1 s through an API. |
| J  | Explain mode for the command on the line                                                                     | zsh-llm-assist, shell-ai                                           | A second product mode, so lower.                                                                             |

### Skipped or parked

- **gollm** (vibe-zsh's Go LLM library): no. toma is Rust and leaves provider HTTP clients to `omp` (PRODUCT.md).
- **Apfel** (zsh-ai): parked. It only matters on macOS 26, which lacks the `fm` CLI.
- **`fm serve`**: parked as a fallback route to Apple's model.
- **`vibe <TAB><TAB>` query suggestions**: a static list; fold into r005/r006 (complete from past requests) instead.
- **Request after typing** (zsh-ai-cmd): already covered, `⌃X⌃X` seeds the request from the zsh line (DESIGN.md
  frame 1).
- **Next-command prediction** (aish) and **semantic history search** (ghst): Atuin covers history and both cut against
  "no process unless invoked". They put r001/r002 (history, frecency) in question.
- **Dangerous commands need two confirmations** (Atuin AI): noted on the risky-check task rather than a new one.

### The daemon premise

Measured on the owner's Mac: `fm respond` takes 1.76 s cold and 0.22 s warm (macOS keeps the model resident), and
`omp` starts in 0.2 s, so latency is the provider's, not start-up. A cache works from a file. Asking ahead while the
user types needs no daemon either: toma's own process is alive while the panel is open, and with `fm` it is free.
Keep "no daemon".

## Status History

| Date       | Status               | Notes                                                                          |
| ---------- | -------------------- | ------------------------------------------------------------------------------ |
| 2026-12-05 | 🔴 Not Started       | Spike created and scoped                                                       |
| 2026-12-05 | 🟡 In Progress       | ~30 tools inventoried, shortlist scored, `fm serve` + zsh-ai-cmd PoC run       |
| 2026-12-05 | 🟡 Awaiting decision | Recommend freezing the roadmap and a one-week zsh-ai-cmd trial                 |
| 2026-12-05 | 🟢 Complete          | R7 (switch backend at will) confirmed must-have; no tool has it: keep toma     |
| 2026-12-05 | 🟢 Complete          | Borrowing review: ranked ideas to take from the alternatives; keep "no daemon" |

---

_Last updated: 2026-12-05 by Claude for roalcantara_

[zac]: https://github.com/kylesnowschwartz/zsh-ai-cmd
[zsh-ai]: https://github.com/matheusml/zsh-ai
[hex]: https://github.com/hex/zsh-ai-prompt
[zla]: https://github.com/championswimmer/zsh-llm-assist
[zphrase]: https://github.com/cenzwong/zphrase
[ghst]: https://github.com/insprd/ghst
[ghst-blog]: https://mattlegrand.ai/work/ghst/
[aish]: https://github.com/oguzbilgic/aish
[zshguy]: https://github.com/hokupod/zshguy
[vibe]: https://github.com/skymoore/vibe-zsh
[aicmd]: https://github.com/shanemcd/ai-cmd
[ask]: https://github.com/m5d215/zsh-ask-llm
[tott]: https://github.com/tott/zsh-ai-complete
[zcop]: https://github.com/Myzel394/zsh-copilot
[codex]: https://github.com/tom-doerr/zsh_codex
[zls]: https://github.com/stefanheule/zsh-llm-suggestions
[atuin]: https://github.com/atuinsh/atuin
[atuin-srv]: https://github.com/atuinsh/atuin-ai-server
[sgpt]: https://github.com/TheR1D/shell_gpt
[aichat]: https://github.com/sigoden/aichat
[shai]: https://github.com/Deltik/shell-ai
[shellmate]: https://github.com/sorchk/shellmate
[llmcmd]: https://github.com/simonw/llm-cmd
[aishell]: https://github.com/BuilderIO/ai-shell
[hunch]: https://github.com/es617/hunch
[hunch-blog]: https://es617.dev/2026/04/08/apple-on-device-llm-shell.html
[llmac]: https://github.com/statico/llmac
[warp]: https://en.wikipedia.org/wiki/Warp_(terminal)
[kiro]: https://kiro.dev/docs/cli/autocomplete/
[ghcop]: https://github.com/github/copilot-cli
[forge]: https://github.com/antinomyhq/forge
[tmuxai]: https://github.com/alvinunreal/tmuxai
[butterfish]: https://github.com/bakks/butterfish
[awesome]: https://github.com/unixorn/awesome-zsh-plugins
[oa-warp]: https://openalternative.co/alternatives/warp
[tmux-warp]: https://tmuxai.dev/warp-terminal-alternatives/
[wwdc]: https://developer.apple.com/videos/play/wwdc2026/334/
[fm-til]: https://clews.id.au/til/macos-27-ships-an-on-device-llm-cli-called-fm/
[fm-blog]: https://marchildmann.com/blog/apple-fm-cli-foundation-models-terminal/
[atuin-1813]: https://blog.atuin.sh/atuin-v18-13/
[atuin-docs]: https://docs.atuin.sh/latest/ai/introduction/
[atuin-self]: https://docs.atuin.sh/18.19/ai/self-hosting/
[atuin-oss]: https://blog.atuin.sh/atuin-ai-oss/
