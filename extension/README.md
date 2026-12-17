# Playwright Debugger for Zed

Adds a **Debug** action to Playwright test tasks, so you can stop on breakpoints in your `.spec.ts` files with Zed's built-in JavaScript debugger.

The extension provides a debug locator. Zed asks it about every task that applies to the current file. For Playwright test tasks it returns a launch configuration for the JavaScript adapter (vscode-js-debug), which runs the same command and attaches to the Node processes Playwright spawns.

## You need Playwright tasks

The Debug action is attached to tasks, so your project needs Zed tasks that run `npx playwright test`. Ready-made ones (▶ next to every test, run file, headed, with trace, UI mode, codegen and more) are in [`.zed/tasks.json`](https://github.com/ykrestinin/playwright-debugger/blob/main/.zed/tasks.json): copy the file to your project's `.zed/` folder and open the project folder in Zed.

## How to debug

1. Set a breakpoint in a `.spec.ts` file.
2. Put the cursor on a `test(...)` line and press `cmd-.` (`ctrl-.` on Linux).
3. Pick the debug entry for the task. You can also start it from the debug panel with "New Session".

## Recognised tasks

`npx playwright test [args…]`, for example the tasks from this repository's `.zed/tasks.json`.

Tasks run through `npm`, `pnpm` or `yarn` are already handled by Zed's built-in Node locator.

For a debug run the extension adds `--workers=1` and `--timeout=0`, unless the task already sets them. Tasks with `--ui` or `--debug` (Playwright Inspector) are skipped because they open their own UIs.

## License

[MIT](LICENSE)

## Install as a dev extension

1. Install Rust with [rustup](https://rustup.rs).
2. In Zed, run `zed: install dev extension` and select this `extension/` folder.

## Develop

```bash
cargo test
cargo build --release --target wasm32-wasip2
```

Run Zed with `zed --foreground` to see the extension's log output.
