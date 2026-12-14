# Context & Vocabulary

Canonical terms used across code, tests, config, and docs. They follow the v1 design (DESIGN.md); code written
before it still says `seal`, `cancel` and `answer line`, and is renamed as it is rebuilt.

- **request**: The plain-English text typed in toma's request box, the panel on the zsh line's own rows.
- **ask**: One round-trip to a backend with a request (and optional previous alternative), backend, role and model.
- **alternative**: One shell command returned by an ask, a single line or several real lines (up to 5, best first).
- **suggestion**: The alternative shown, whole, under the request, with its `n/N` counter.
- **fresh** / **stale**: A suggestion is fresh while it answers the latest ask, that ask did not fail, and since then
  the request was not edited and the backend was not switched; otherwise it is stale. toma never accepts a stale one.
- **accept**: `⌃⏎` on a fresh suggestion: prints the record and hands the command to the shell's `BUFFER`.
- **leave**: `Esc`, `Esc` (or `⌃C` when no ask runs): stops any ask, prints the record if an ask was made, and gives
  the zsh line back as it was before `⌃X⌃X`.
- **outcome**: How toma ended (`accepted`, `aborted`, or `error` when the last ask failed), said once in the prompt's
  `prompt_toma` segment until the next command runs.
- **record**: The `#` lines toma leaves in scrollback: the request, then backend, model, role and stats.
- **toast**: A one-line notice under the suggestion that goes after about 2 seconds or the next key.
- **backend**: The component that reads available roles/models and streams answers for an ask: `fm` (Apple's
  on-device model, the default) or `omp`; switched with `⌃!`.
- **role**: A named thinking/routing profile of `omp` (e.g. `smol`, `default`, `slow`), switched with `⌃#`.
- **model**: A provider/model identifier without a thinking suffix (e.g. `deepseek/deepseek-v4-flash`), switched with
  `⌃@`; `fm` has one model.
- **backend entry**: A `[backends.<name>]` table in `config.toml` declaring a format and optional command, models, and
  roles.
- **format**: The protocol spoken by a backend entry: `fm` (Apple's Foundation Models CLI, asked through a JSON
  schema), `omp-json` (structured streaming from `omp`) or `lines` (stdout lines from any CLI model tool).
- **hook**: The zsh code printed by `toma init zsh`: the widget and what it needs in the shell.
- **plugin**: `toma.plugin.zsh`, which zimfw sources; it loads the hook from a cache that matches the installed binary.
- **hand-off**: The structured payload (`outcome`, `buffer`, `backend`, `role`, `model`) written by `toma ask` and read
  by the zsh widget using builtins only.
- **overlay**: The temporary YAML config file `omp-json` passes to `omp --config` to bind the chosen model and thinking
  level to the active role without losing `omp`'s fallback chains.
