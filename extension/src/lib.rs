//! Playwright Debugger for Zed.
//!
//! Provides a debug locator: Zed asks it about every task that applies to the
//! current buffer, and for Playwright test tasks it returns a debug scenario for
//! Zed's built-in JavaScript debugger (vscode-js-debug). The debugger launches the
//! same command and auto-attaches to the Node processes Playwright spawns, so
//! breakpoints in `.spec.ts` files work.
//!
//! Recognised tasks: `npx playwright test [args...]`.
//!
//! `npm`/`pnpm`/`yarn` tasks are already handled by Zed's built-in Node locator.

use zed_extension_api::{self as zed, serde_json, DebugScenario, TaskTemplate};

const JS_ADAPTER: &str = "JavaScript";

/// Arguments that make no sense under a debugger (they open their own UIs).
const UNSUPPORTED_ARGS: &[&str] = &["--ui", "--debug"];

/// Arguments added for a debug run: one worker so breakpoints hit predictably,
/// and no test timeout so a test is not killed while paused on a breakpoint.
const DEBUG_ARGS: &[&str] = &["--workers=1", "--timeout=0"];

struct PlaywrightDebugger;

impl zed::Extension for PlaywrightDebugger {
    fn new() -> Self {
        PlaywrightDebugger
    }

    fn dap_locator_create_scenario(
        &mut self,
        _locator_name: String,
        build_task: TaskTemplate,
        resolved_label: String,
        debug_adapter_name: String,
    ) -> Option<DebugScenario> {
        if debug_adapter_name != JS_ADAPTER {
            return None;
        }
        let config = debug_config(&build_task)?;
        Some(DebugScenario {
            label: resolved_label,
            adapter: debug_adapter_name,
            build: None,
            config: config.to_string(),
            tcp_connection: None,
        })
    }

    fn run_dap_locator(
        &mut self,
        _locator_name: String,
        _build_task: TaskTemplate,
    ) -> Result<zed::DebugRequest, String> {
        Err("the Playwright locator does not use a build step".into())
    }
}

/// Returns true for `npx playwright test ...`.
fn is_playwright_test(command: &str, args: &[String]) -> bool {
    let program = command.rsplit('/').next().unwrap_or(command);
    if program != "npx" {
        return false;
    }
    let rest: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .skip_while(|a| a.starts_with('-')) // e.g. `npx --yes playwright test`
        .collect();
    rest.first() == Some(&"playwright") && rest.get(1) == Some(&"test")
}

/// Builds the vscode-js-debug launch configuration for a Playwright test task,
/// or `None` if the task is not one we can debug.
fn debug_config(task: &TaskTemplate) -> Option<serde_json::Value> {
    if !is_playwright_test(&task.command, &task.args) {
        return None;
    }
    if task
        .args
        .iter()
        .any(|a| UNSUPPORTED_ARGS.contains(&a.as_str()))
    {
        return None;
    }

    let mut runtime_args = task.args.clone();
    for extra in DEBUG_ARGS {
        let key = extra.split('=').next().unwrap_or(extra);
        if !runtime_args.iter().any(|a| a.starts_with(key)) {
            runtime_args.push((*extra).to_string());
        }
    }

    let env: serde_json::Map<String, serde_json::Value> = task
        .env
        .iter()
        .map(|(k, v)| (k.clone(), serde_json::Value::String(v.clone())))
        .collect();

    let mut config = serde_json::json!({
        "type": "pwa-node",
        "request": "launch",
        "runtimeExecutable": task.command,
        "runtimeArgs": runtime_args,
        "env": env,
        "console": "integratedTerminal",
        "autoAttachChildProcesses": true,
        "skipFiles": ["<node_internals>/**", "**/node_modules/playwright*/**"],
    });
    if let Some(cwd) = &task.cwd {
        config["cwd"] = serde_json::Value::String(cwd.clone());
    }
    Some(config)
}

zed::register_extension!(PlaywrightDebugger);

#[cfg(test)]
mod tests {
    use super::*;

    fn task(command: &str, args: &[&str]) -> TaskTemplate {
        TaskTemplate {
            label: "t".into(),
            command: command.into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            env: vec![("FOO".into(), "bar".into())],
            cwd: Some("$ZED_WORKTREE_ROOT".into()),
        }
    }

    const LINE: &str = "$ZED_RELATIVE_FILE:$ZED_ROW";

    #[test]
    fn builds_launch_config() {
        let cfg = debug_config(&task("npx", &["playwright", "test", LINE])).unwrap();
        assert_eq!(cfg["runtimeExecutable"], "npx");
        assert_eq!(
            cfg["runtimeArgs"],
            serde_json::json!(["playwright", "test", LINE, "--workers=1", "--timeout=0"])
        );
        assert_eq!(cfg["cwd"], "$ZED_WORKTREE_ROOT");
        assert_eq!(cfg["env"]["FOO"], "bar");
        assert_eq!(cfg["type"], "pwa-node");
    }

    #[test]
    fn recognises_npx_playwright_test() {
        assert!(debug_config(&task("npx", &["playwright", "test", "a.spec.ts:3"])).is_some());
        assert!(debug_config(&task("npx", &["--yes", "playwright", "test"])).is_some());
        assert!(debug_config(&task("/opt/homebrew/bin/npx", &["playwright", "test"])).is_some());
    }

    #[test]
    fn ignores_other_tasks() {
        assert!(debug_config(&task("npx", &["playwright", "codegen"])).is_none());
        assert!(debug_config(&task("sh", &["script.sh", "playwright", "test"])).is_none());
        assert!(debug_config(&task("npx", &["playwright", "show-report"])).is_none());
        assert!(debug_config(&task("npx", &["vitest", "run"])).is_none());
        assert!(debug_config(&task("cargo", &["test"])).is_none());
    }

    #[test]
    fn skips_ui_and_inspector_modes() {
        assert!(debug_config(&task("npx", &["playwright", "test", "--ui"])).is_none());
        assert!(debug_config(&task("npx", &["playwright", "test", LINE, "--debug"])).is_none());
    }

    #[test]
    fn keeps_user_workers_and_timeout() {
        let cfg = debug_config(&task("npx", &["playwright", "test", "--workers=4", "--timeout", "5000"])).unwrap();
        let args: Vec<String> = serde_json::from_value(cfg["runtimeArgs"].clone()).unwrap();
        assert_eq!(args.iter().filter(|a| a.starts_with("--workers")).count(), 1);
        assert_eq!(args.iter().filter(|a| a.starts_with("--timeout")).count(), 1);
    }
}
