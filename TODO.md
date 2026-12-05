<!-- todo-project: toma · xc · https://github.com/roalcantara/xcheck -->

# Tasks

- [ ] r001 **-** Memory and ask history store
  - **Priority**: medium
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap
  - **Comments**: spv8

- [ ] r002 **-** Frecency ranking for past commands and requests
  - **Priority**: medium
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap
  - **Comments**: VTVx

- [ ] r003 **-** Interactive model picker overlay
  - **Priority**: medium
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, ui

- [ ] r004 **-** Interactive role picker overlay
  - **Priority**: medium
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, ui

- [ ] r005 **-** Request editor autocomplete
  - **Priority**: medium
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, ui

- [ ] r006 **-** Request editor autosuggestion
  - **Priority**: medium
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, ui

- [ ] r007 **-** Command preview pane
  - **Priority**: medium
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, ui

- [ ] r008 **-** RAG and MCP context providers
  - **Priority**: low
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, core

- [ ] r009 **-** Multi-line request editing
  - **Priority**: medium
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, ui

- [ ] r010 **-** `@file`, `/skill`, and `#command` references
  - **Priority**: medium
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, core, ui

- [ ] r011 **-** Syntax highlighting for commands and code
  - **Priority**: low
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, ui

- [ ] r012 **-** Markdown rendering in explanations and previews
  - **Priority**: low
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, ui

- [ ] r013 **-** Bash and fish shell hooks
  - **Priority**: low
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, shell

- [ ] r014 **-** Direct HTTP backends
  - **Priority**: low
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, backend

- [ ] r015 **-** CI workflows and release automation
  - **Priority**: low
  - **Created**: 2026-11-17 20:35
  - **Tags**: roadmap, ci

- [ ] pm94 **-** Tie validity to the ask: ASK number, accept only when SUGGESTION.ask == ASK, Tab only cycles (no re-ask after edit); see tmp/design/message-placement/findings.md §9
  - **Priority**: high
  - **Created**: 2026-11-18 13:39
  - **Tags**: session, ui
  - **Position**: "file:///Users/roalcantara/Work/toma/crates/toma-core/src/session.rs#L150:1"

- [ ] 0zWd **-** Improve fm suggestion correctness with few-shot examples of macOS (BSD) commands in its prompt
  - **Priority**: medium
  - **Created**: 2026-11-19 21:45
  - **Tags**: backend, fm, roadmap
  - **Comments**: 0BDl

- [ ] UCYc **-** Study a local RAG (sqlite of man pages and accepted commands) or a local MCP to ground fm's suggestions
  - **Priority**: low
  - **Created**: 2026-11-19 21:45
  - **Tags**: backend, fm, roadmap
  - **Comments**: NuLd

- [ ] Xvua **-** Widen the risky check beyond rm -rf and --force (git branch -m/-D, kill -9, git reset --hard)
  - **Priority**: medium
  - **Created**: 2026-11-19 21:45
  - **Tags**: roadmap, safety
  - **Comments**: SMRG

- [x] Y5NO **-** Bring docs/toma.feature in line with the D9 decisions (keys, backends, outcome, risky marking)
  - **Priority**: high
  - **Created**: 2026-11-19 21:45
  - **Tags**: docs, spec

- [ ] T853 **-** Add a fixed request corpus run against every backend, scoring correctness and latency (seed from zsh-ai-cmd, zsh-llm-assist, hunch)
  - **Priority**: high
  - **Tags**: eval, backend, fm
  - **Position**: "docs/spikes/architecture-toma-alternatives-buy-vs-build-spike.md"

- [ ] CqK1 **-** Try hunch (tldr few-shot retrieval for fm) as a lines backend and measure it with the eval corpus
  - **Priority**: high
  - **Tags**: backend, fm
  - **Position**: "docs/spikes/architecture-toma-alternatives-buy-vs-build-spike.md"

- [ ] cCyJ **-** Tell the model which tools are installed (fd, rg, gsed, jq) and that macOS uses BSD flags
  - **Priority**: high
  - **Tags**: prompt, fm
  - **Position**: "docs/spikes/architecture-toma-alternatives-buy-vs-build-spike.md"

- [ ] Bmgd **-** Let backends return 1 to 5 alternatives instead of exactly five; hide the counter for one
  - **Priority**: high
  - **Tags**: prompt, fm, ui
  - **Position**: "docs/spikes/architecture-toma-alternatives-buy-vs-build-spike.md"

- [ ] YM23 **-** Drop alternatives that would leave the shell waiting for input (open quote, trailing &&, backslash, heredoc)
  - **Priority**: high
  - **Tags**: core, safety
  - **Position**: "docs/spikes/architecture-toma-alternatives-buy-vs-build-spike.md"

- [ ] cvam **-** After a failed command, seed the request with the command and its exit status on ⌃X⌃X
  - **Priority**: medium
  - **Tags**: shell, ui
  - **Position**: "docs/spikes/architecture-toma-alternatives-buy-vs-build-spike.md"

- [ ] GGHU **-** Let config.toml append user text to the system prompt (e.g. prefer rg over grep)
  - **Priority**: medium
  - **Tags**: config, prompt
  - **Position**: "docs/spikes/architecture-toma-alternatives-buy-vs-build-spike.md"

- [ ] cLVx **-** Cache answers by request, backend, model and context in a file (no daemon)
  - **Priority**: medium
  - **Tags**: backend, perf
  - **Position**: "docs/spikes/architecture-toma-alternatives-buy-vs-build-spike.md"

- [ ] 2hCM **-** Ship backend-entry presets for CLI tools (Claude CLI with tools and hooks off, Gemini, Codex) and document their latency
  - **Priority**: low
  - **Tags**: backend, docs
  - **Position**: "docs/spikes/architecture-toma-alternatives-buy-vs-build-spike.md"

- [ ] 3nzH **-** Explain mode for the command on the zsh line
  - **Priority**: low
  - **Tags**: ui, core
  - **Position**: "docs/spikes/architecture-toma-alternatives-buy-vs-build-spike.md"

# Actors

# Comments

- 0BDl **-** Borrowing review (spike): hunch's tldr few-shot retrieval took the 3B model from ~40% to ~83%; try hunch as a lines backend first, build retrieval in only if it clearly wins
- NuLd **-** Borrowing review (spike): hunch found man pages did not help the 3B model; solved examples (tldr) did
- SMRG **-** Borrowing review (spike): Atuin AI asks for Enter twice on dangerous commands; consider for ⌃⏎ on risky suggestions
- spv8 **-** Borrowing review (spike): Atuin covers shell history and search; check overlap before building
- VTVx **-** Borrowing review (spike): Atuin covers shell history and search; check overlap before building
