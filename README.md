# Playwright for Zed

Zed tasks and a debugger extension that together bring the core features of the Playwright extension for VS Code to [Zed](https://zed.dev).

| What | Where |
|---|---|
| ▶ buttons next to tests, run modes, UI mode, codegen, reports | tasks: [`.zed/tasks.json`](.zed/tasks.json) |
| Debugging with breakpoints, Playwright snippets (`pwt`, `pwd`, `pwrole`, …) | the **Playwright Debugger** extension: [`extension/`](extension/) |
| Running tests from the editor with results on the failing lines, trace viewer, browser picker | the community extension [Playwright Runner](https://github.com/radekBednarik/playwright-zed) (optional) |
| Playwright MCP for Zed's AI agent | a few lines in `settings.json`, see below |

## Install the tasks

Copy `.zed/tasks.json` to the root of your Playwright project, next to `playwright.config.ts` and `node_modules`:

```bash
mkdir -p /path/to/your-project/.zed && cp .zed/tasks.json /path/to/your-project/.zed/
```

**Open that folder in Zed.** The tasks run `npx playwright` from the root of the opened folder. If you open a parent folder, npx picks up a different copy of Playwright and tests fail with `did not expect test.beforeEach() to be called here`.

You can also put the file in `~/.config/zed/tasks.json` to use it in every project. Project tasks take precedence over global ones.

## Try the example

`example/` is a small Playwright project: 4 tests, the page is set inline, no network needed. The tasks are already in place.

```bash
cd example && npm install && npx playwright install chromium
```

Then open **the `example/` folder itself** in Zed (`zed example`), not the repository root, and open `tests/todo.spec.ts`.

## Usage

### ▶ next to a test

Zed already tags `test(...)`, `test.describe(...)`, `it(...)` and `describe(...)` calls in TS/JS as `js-test`. Tasks with `"tags": ["js-test"]` are bound to the gutter button:

- **click ▶** to run the first task, `npx playwright test <file>:<line>`. On a `test.describe` line the whole group runs;
- **`cmd-.`** on a test line opens a menu with every variant: plain run, headed, Playwright Inspector, with trace, and Debug (with the extension below).

### Task palette: `cmd-shift-r`

| Task | What it does |
|---|---|
| PW: run test at line N | the test or group under the cursor |
| PW: … (headed) | with a visible browser |
| PW: debug … (Inspector) | step through in Playwright Inspector |
| PW: … (with trace) | records a trace |
| PW: run current file | all tests in the file |
| PW: run tests matching selection | `--grep` with the selected text (listed only when text is selected) |
| PW: run all tests | the whole suite |
| PW: rerun last failed | `--last-failed` (Playwright 1.44+) |
| PW: update snapshots in current file | `--update-snapshots` |
| PW: open UI mode | UI mode window: test tree, watch, traces, pick locator |
| PW: record new test (codegen) | records your actions in a browser |
| PW: show HTML report | the latest report |
| PW: open trace viewer | the trace viewer |
| PW: install browsers | `npx playwright install` |

`cmd-alt-r` reruns the last task.

### Key bindings (optional)

Add to `~/.config/zed/keymap.json`:

```json
[
  {
    "context": "Editor",
    "bindings": {
      "cmd-; t": "editor::SpawnNearestTask",
      "cmd-; f": ["task::Spawn", { "task_name": "PW: run current file" }],
      "cmd-; a": ["task::Spawn", { "task_name": "PW: run all tests" }],
      "cmd-; l": ["task::Spawn", { "task_name": "PW: rerun last failed" }],
      "cmd-; u": ["task::Spawn", { "task_name": "PW: open UI mode" }]
    }
  }
]
```

`editor::SpawnNearestTask` runs the test closest to the cursor.

## Debugging with breakpoints (extension)

[`extension/`](extension/) contains the Zed extension **Playwright Debugger**. It adds a Debug variant to Playwright test tasks: the test runs under Zed's built-in JavaScript debugger and breakpoints in `.spec.ts` files are hit.

Install it from Zed's extension page (`zed: extensions`, search for "Playwright Debugger"), or as a dev extension:

1. Install Rust with [rustup](https://rustup.rs).
2. In Zed, run `zed: install dev extension` and select the `extension/` folder.

To debug: set a breakpoint (click left of the line number), put the cursor on the test line, press `cmd-.` and pick the debug entry. You can also start it from the debug panel with "New Session". For a debug run the extension adds `--workers=1 --timeout=0`. It leaves UI mode and Inspector (`--debug`) tasks alone.

### Snippets

The extension also adds Playwright snippets for TypeScript, TSX and JavaScript: `pwt` (test), `pwd` (describe), `pwbe` (beforeEach), `pwstep`, `pwrole` (getByRole), `pwvisible` (toBeVisible) and more. The full list is in [`extension/README.md`](extension/README.md#snippets).

### Together with Playwright Runner

[Playwright Runner](https://github.com/radekBednarik/playwright-zed) is a community extension with its own language server: Run buttons above tests (`"code_lens": "on"`), errors on the failing lines, step durations, trace viewer, browser picker. It has no breakpoint debugging yet, so it complements Playwright Debugger well. They should not conflict, since Playwright Debugger has no language server (not tested together). Debugging still needs the tasks from `.zed/tasks.json`: the Debug entry is attached to them.

## Playwright MCP for Zed's AI agent

No extension needed: Zed no longer accepts new MCP extensions and configures MCP servers in settings. Add to `~/.config/zed/settings.json`:

```json
{
  "context_servers": {
    "playwright": {
      "command": "npx",
      "args": ["@playwright/mcp@latest"],
      "env": {}
    }
  }
}
```

The agent in the Agent Panel can then open pages, click and take page snapshots through Playwright.

## Limitations

- `js-test` tasks from `.zed/tasks.json` replace the built-in Jest/Vitest runner **for the whole project**. If one repository has both unit tests and Playwright tests, ▶ next to a unit test runs Playwright too. Use `cmd-.` in that case, or keep the e2e tests in a separate worktree.
- Zed must have the folder with `playwright.config.ts` open. Monorepos with the Playwright project in a subfolder are not supported: open the subfolder on its own.
- There is no test tree or pick locator inside the editor: Zed's API does not allow it yet. UI mode covers both.

## License

[MIT](LICENSE)
