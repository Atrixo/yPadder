# Contributing to yPadder

Start with the [user guide](docs/Guide.md) and [test guide](TESTING.md). Use English for the default interface, issues, pull requests, documentation and release notes. Keep the German translation available.

## Choose a change

- Search [existing issues](https://github.com/Atrixo/yPadder/issues). Describe the task and what you expected to happen. Use [private reporting](SECURITY.md) for security issues.
- For controller support, include the model, transport, Windows build, driver and Steam Input state. State whether the result comes from a physical device, virtual target, simulation or game.
- For profile contributions, provide an original layout. Remove private notes, identifiers and personal paths. Include game version, keyboard layout, sensitivity and actions tested. Technical validation and in-game verification are recorded separately.

## Dependency updates

Keep the Rust `tauri` crate and `@tauri-apps/api` on the same major and minor version. Update them together, check the desktop Rust requirement and run `npm run tauri --prefix app -- build`. Dependabot handles their patch releases. It groups Vite with its Svelte plugin and groups TypeScript with the Svelte checker and configuration.

Review TypeScript major upgrades manually. Check that the checker actually analyzes Svelte components and catches a deliberate type error in a temporary copy. Keep the existing compiler until those checks pass without experimental integration.

## Submit a pull request

1. Fork the repository, create a focused branch and follow the [build instructions](README.md#build-and-test).
2. Preserve existing profiles and settings. Test the emergency stop and release held inputs on cancellation, disconnect or failure. Use synthetic fixtures that can be redistributed.
3. Add a regression test. Run the [automated checks](TESTING.md#automated-checks). For interface changes check English, German and the minimum window size. Include screenshots when useful.
4. Summarize the result and list any checks you could not run. Update the guide, changelog, license notices and dependency inventory where appropriate.

Submit only work you are entitled to share under the project's choice of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Preserve applicable third-party notices. Do not include proprietary binaries, private game assets, credentials or signing material.
