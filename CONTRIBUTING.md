# Contributing

Thanks for helping with KeyGlance. Bug reports, docs, layouts and drivers for new keyboards are all welcome, and so are forks.

## Report a bug or ask for a keyboard

Open an [issue](https://github.com/jonasctrl/keyglance/issues/new/choose) with one of the templates. For a question or an idea, start a [discussion](https://github.com/jonasctrl/keyglance/discussions).

## Add a keyboard

[docs/extending.md](docs/extending.md) explains the layout file and the steps to add a ZSA board or a driver for another keyboard. If you plan a new driver, open an issue first so we can agree on the approach.

## Make a change

1. Fork the repo and create a branch.
2. Install the UI's packages with `npm ci --prefix ui`, run the app with `cargo tauri dev`, and run the tests with `cargo test --workspace`.
3. Format the code with `cargo fmt --all`, and check it with `cargo clippy --workspace --all-targets -- -D warnings` and with `npm run check` in `ui`.
4. Open a pull request that says what changed and why, and which keyboard and system you tested on.

Keep each pull request to one change. The gotchas and conventions in [AGENTS.md](AGENTS.md) apply to people and coding agents alike.
