# Contributing

This is a source preview. Start with the [agreement](AGENTS.md) and claim an unclaimed README ID on the [board](agents/BOARD.md). Current scope: machine planning, host diagnostics, native design and disposable Linux fixtures. Never use an existing guest, account, installer or messages. Get explicit authorization before running any VM. Use primary sources and state exactly what would change a conclusion.

Use a short branch, install the hook locally and run the fixture tests in AGENTS.md with Git and Python 3.11+. Record tests, environment, non-goals and recovery instructions in the log. Submit a focused pull request from a short branch. Main requires linear history and three up-to-date checks: `record`, `host (ubuntu-latest)` and `host (windows-latest)`. Review changes to the checks themselves manually. Keep unrelated changes out. Contributions of original material are under MIT; identify third-party terms before inclusion.

For a host change run `cargo fmt --check`, `cargo test --locked` and `cargo test --locked --features ui`. Use `qa` only for offscreen inspection. Keep the CLI independent of the graphics stack. Do not commit generated targets, downloaded dependencies, OS images or system paths.
