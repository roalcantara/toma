# Context & Vocabulary

Canonical terms used across code, tests, config, and docs.

- **request**: The plain-English text the user types on the `⇒ ` line.
- **ask**: One round-trip to a backend with a request (and optional previous alternative), role, and model.
- **answer line**: The second line of the inline viewport, prefixed with `❯ `, showing the spinner/stream, candidate,
  or error.
- **alternative**: One single-line shell command returned by an ask (up to 5, best first).
- **seal**: Accepting the currently shown alternative with `Enter`: prints the `✓` line to scrollback and hands the
  command to the shell's `BUFFER`.
- **cancel**: Leaving `toma` with `Esc` or `⌃C`: kills any running ask, prints `✗ cancelled`, and restores the request
  to the shell's `BUFFER`.
- **role**: A named thinking/routing profile (e.g. `smol`, `default`, `slow`) cycled with `⌃T`.
- **model**: A provider/model identifier without a thinking suffix (e.g. `deepseek/deepseek-v4-flash`), cycled with
  `⌃P`.
- **backend**: The component that reads available roles/models and streams answers for an ask.
- **backend entry**: A `[backends.<name>]` table in `config.toml` declaring a format and optional command, models, and
  roles.
- **format**: The protocol spoken by a backend entry: `omp-json` (structured streaming from `omp`) or `lines` (stdout
  lines from any CLI model tool).
- **hand-off**: The structured payload (`outcome`, `buffer`, `role`, `model`) written by `toma ask` and read by the zsh
  widget using builtins only.
- **overlay**: The temporary YAML config file `omp-json` passes to `omp --config` to bind the chosen model and thinking
  level to the active role without losing `omp`'s fallback chains.
