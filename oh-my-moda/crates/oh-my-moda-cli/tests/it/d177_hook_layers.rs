//! D-177（REQ-167）端到端驗收：各層 hooks 合併執行，`disableAllHooks` 與 `allowManagedHooksOnly`
//! 對一般 hook、`/goal` 與載入警告的結果一致。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;

use harness::{Env, Run};
use serde_json::{Value, json};
use std::process::Command;

const BYPASS: &[&str] = &["--permission-mode", "bypassPermissions"];
const ASK: &str = "Allow this action? [y/n]: ";
/// 輸出含工具結果，可核對拒絕的原因。
const STREAM: &[&str] = &["--output-format", "stream-json", "--verbose"];
const CLOSED: &str = "permission denied by settings (fail-closed)";
const DENIED: &str = "命中 deny 規則";
const BLOCKED: &str = "Matching actions are blocked";
const BY_DISABLE: &str = "/goal is unavailable: disableAllHooks is set.";
const BY_MANAGED_DISABLE: &str = "/goal is unavailable: managed settings set disableAllHooks.";
const BY_MANAGED_ONLY: &str = "/goal is unavailable: managed settings set allowManagedHooksOnly.";
const GOAL_SET: &str = "Goal set: finish";

/// 各層的設定；`None` 表示沒有這個檔。
#[derive(Default, Clone)]
struct Layers {
    managed: Option<Value>,
    user: Option<Value>,
    project: Option<Value>,
    local: Option<Value>,
    cli: Option<Value>,
}

struct Case {
    env: Env,
    args: Vec<String>,
    managed: Option<String>,
}

impl Case {
    /// 寫入設定檔。`"$ran"` 換成紀錄檔的路徑。
    fn new(layers: &Layers) -> Self {
        let env = Env::new();
        let ran = env.path("ran").display().to_string();
        let put = |rel: &str, v: &Option<Value>| {
            let v: Value = serde_json::from_str(&v.as_ref()?.to_string().replace("$ran", &ran)).unwrap();
            Some(env.put(rel, &v))
        };
        put("home/.claude/settings.json", &layers.user);
        put("work/.claude/settings.json", &layers.project);
        put("work/.claude/settings.local.json", &layers.local);
        let managed = put("managed.json", &layers.managed);
        let cli = put("cli.json", &layers.cli);
        let mut args: Vec<String> = BYPASS.iter().map(|s| s.to_string()).collect();
        args.extend(cli.into_iter().flat_map(|path| ["--settings".to_string(), path]));
        Self { env, args, managed }
    }

    fn command(&self) -> Command {
        let mut cmd = self.env.command();
        cmd.env("OMMD_TRUST_WORKSPACE", "1");
        if let Some(path) = &self.managed {
            cmd.env("OMMD_MANAGED_SETTINGS_FILE", path);
        }
        cmd
    }

    fn args<'a>(&'a self, extra: &[&'a str]) -> Vec<&'a str> {
        self.args.iter().map(String::as_str).chain(extra.iter().copied()).collect()
    }

    /// `-p` 執行一次，回傳執行過的 hook（排序）與執行結果。
    fn print(&self, extra: &[&str]) -> (Vec<String>, Run) {
        let run = self.env.print_with(self.command(), &self.args(extra));
        let text = std::fs::read_to_string(self.env.path("ran")).unwrap_or_default();
        let mut tags: Vec<String> = text.lines().map(str::to_string).collect();
        tags.sort();
        (tags, run)
    }

    /// 互動模式輸入 `/goal finish`，等到 `expected` 出現。
    fn goal(&self, extra: &[&str], expected: &str) {
        self.env.interactive_with(self.command(), &self.args(extra), &[("/goal finish", expected)]);
    }

    /// 互動模式讓模型呼叫 Bash，先按 Enter（不會放行，會再問一次）再回答 n，回傳所有輸出。
    fn decline(&self) -> String {
        let turns = [("go", ASK), ("", ASK), ("n", "Interrupted")];
        self.env.interactive_with(self.command(), &self.args(&[]), &turns)
    }
}

fn hook(event: &str, matcher: &str, tag: &str) -> Value {
    let command = format!("echo {tag} >> '$ran'");
    json!({"hooks": {event: [{"matcher": matcher, "hooks": [{"type": "command", "command": command}]}]}})
}

fn pre(tag: &str) -> Value {
    hook("PreToolUse", "Bash", tag)
}

fn with(mut base: Value, key: &str, value: impl Into<Value>) -> Value {
    base[key] = value.into();
    base
}

fn flag(value: bool) -> Value {
    json!({"disableAllHooks": value})
}

#[test]
fn hooks_of_every_layer_run_for_the_same_event() {
    let mut layers = Layers {
        managed: Some(pre("managed")),
        user: Some(pre("user")),
        project: Some(pre("project")),
        local: Some(pre("local")),
        cli: None,
    };
    let (ran, run) = Case::new(&layers).print(&[]);
    assert_eq!(ran, ["local", "managed", "project", "user"], "{}", run.stderr);
    layers.cli = Some(pre("cli"));
    let (ran, run) = Case::new(&layers).print(&[]);
    assert_eq!(ran, ["cli", "local", "managed", "project", "user"], "{}", run.stderr);
}

#[test]
fn hooks_of_every_layer_run_for_different_events() {
    let layers = Layers {
        managed: Some(pre("managed")),
        user: Some(hook("Stop", "", "user")),
        project: Some(pre("project")),
        local: Some(hook("Stop", "", "local")),
        cli: None,
    };
    let (ran, run) = Case::new(&layers).print(&[]);
    assert_eq!(ran, ["local", "managed", "project", "user"], "{}", run.stderr);
}

/// 任何一層的 hook 都能擋下工具，不因 managed 有 hooks 而失效。
#[test]
fn user_hook_still_blocks_when_managed_has_hooks() {
    let mut user = pre("user");
    user["hooks"]["PreToolUse"][0]["hooks"][0]["command"] = json!("echo user >> '$ran'; exit 2");
    let layers = Layers { managed: Some(pre("managed")), user: Some(user), ..Default::default() };
    let (ran, run) = Case::new(&layers).print(&[]);
    assert_eq!(ran, ["managed", "user"], "{}", run.stderr);
    assert!(!run.ran, "{}", run.stderr);
}

/// AC-004-13：完全相同的 hook 只執行一次，即使來自不同層、matcher 不同或同一 matcher 內列兩次（同 CC 2.1.357）；
/// 內容不同的 hook 各執行一次。
#[test]
fn identical_hooks_run_once() {
    let layers = Layers {
        managed: Some(pre("same")),
        user: Some(pre("same")),
        project: Some(hook("PreToolUse", "Bash|Read", "same")),
        ..Default::default()
    };
    assert_eq!(Case::new(&layers).print(&[]).0, ["same"]);

    let mut twice = pre("same");
    let listed = twice["hooks"]["PreToolUse"][0]["hooks"].as_array_mut().unwrap();
    let mut other = listed[0].clone();
    other["command"] = json!("echo other >> '$ran'");
    listed.extend([listed[0].clone(), other]);
    let layers = Layers { user: Some(twice), ..Default::default() };
    assert_eq!(Case::new(&layers).print(&[]).0, ["other", "same"]);
}

/// AC-167-13：（使用者、專案、local、`--settings`）的 `disableAllHooks` 與使用者 hook 是否執行。
#[test]
fn disable_all_hooks_precedence() {
    const T: Option<bool> = Some(true);
    const F: Option<bool> = Some(false);
    let table = [
        ([None, None, None, None], true),
        ([T, None, None, None], false),
        ([None, T, None, None], false),
        ([None, None, T, None], false),
        ([None, None, None, T], false),
        ([T, F, None, None], false),
        ([T, None, F, None], true),
        ([F, T, None, None], false),
        ([None, T, F, None], true),
        ([None, F, T, None], false),
        ([T, None, None, F], true),
        ([None, None, F, T], false),
    ];
    std::thread::scope(|scope| {
        for (values, runs) in table {
            scope.spawn(move || {
                let [user, project, local, cli] = values;
                let layers = Layers {
                    managed: Some(pre("managed")),
                    user: Some(user.map_or(pre("user"), |v| with(pre("user"), "disableAllHooks", v))),
                    project: project.map(flag),
                    local: local.map(flag),
                    cli: cli.map(flag),
                };
                let case = Case::new(&layers);
                let (ran, run) = case.print(&[]);
                let want: &[&str] = if runs { &["managed", "user"] } else { &["managed"] };
                assert_eq!(ran, want, "{values:?}: {}", run.stderr);
                case.goal(&[], if runs { GOAL_SET } else { BY_DISABLE });
            });
        }
    });
}

/// AC-167-01、02、05、10、12：managed 的兩個鍵與非 managed 的 `disableAllHooks`。
#[test]
fn managed_switches() {
    let table = [
        (json!({}), None, "managed user", GOAL_SET),
        (json!({"allowManagedHooksOnly": false}), None, "managed user", GOAL_SET),
        (json!({"allowManagedHooksOnly": true}), None, "managed", BY_MANAGED_ONLY),
        (json!({"allowManagedHooksOnly": true}), Some(true), "managed", BY_MANAGED_ONLY),
        (json!({"disableAllHooks": false}), Some(true), "managed", BY_DISABLE),
        (json!({"disableAllHooks": true}), None, "", BY_MANAGED_DISABLE),
        (json!({"disableAllHooks": true, "allowManagedHooksOnly": true}), None, "", BY_MANAGED_DISABLE),
    ];
    std::thread::scope(|scope| {
        for (keys, user, want, goal) in table {
            scope.spawn(move || {
                let mut managed = pre("managed");
                managed.as_object_mut().unwrap().extend(keys.as_object().unwrap().clone());
                let layers = Layers {
                    managed: Some(managed),
                    user: Some(user.map_or(pre("user"), |v| with(pre("user"), "disableAllHooks", v))),
                    ..Default::default()
                };
                let case = Case::new(&layers);
                let (ran, run) = case.print(&[]);
                assert_eq!(ran.join(" "), want, "{keys} {user:?}: {}", run.stderr);
                case.goal(&[], goal);
            });
        }
    });
}

/// AC-167-03、11：其他層的 `allowManagedHooksOnly` 沒有作用，也不能解除 managed 的限制。
#[test]
fn managed_only_is_read_from_managed_settings_only() {
    let only = |value: bool| json!({"allowManagedHooksOnly": value});
    let mut layers = Layers {
        managed: Some(pre("managed")),
        user: Some(with(pre("user"), "allowManagedHooksOnly", true)),
        project: Some(only(true)),
        local: Some(only(true)),
        cli: Some(only(true)),
    };
    assert_eq!(Case::new(&layers).print(&[]).0, ["managed", "user"]);

    layers.managed = Some(with(pre("managed"), "allowManagedHooksOnly", true));
    layers.user = Some(with(pre("user"), "allowManagedHooksOnly", false));
    layers.cli = Some(json!({"allowManagedHooksOnly": false, "disableAllHooks": false}));
    assert_eq!(Case::new(&layers).print(&[]).0, ["managed"]);
}

/// AC-167-07、14：managed 的兩個鍵不是布林 → 啟動失敗，指出檔案與鍵名，不回顯值。
#[test]
fn invalid_managed_switch_stops_startup() {
    let table = [
        ("allowManagedHooksOnly", json!({"allowManagedHooksOnly": "D177-MARK", "disableAllHooks": false})),
        ("allowManagedHooksOnly", json!({"allowManagedHooksOnly": "D177-MARK", "disableAllHooks": true})),
        ("disableAllHooks", json!({"disableAllHooks": "D177-MARK"})),
        ("disableAllHooks", json!({"disableAllHooks": null, "allowManagedHooksOnly": true})),
    ];
    for (key, managed) in table {
        let case = Case::new(&Layers { managed: Some(managed), ..Default::default() });
        let path = case.managed.clone().unwrap();
        for mode in [&["-p", "go"][..], &["--interactive"]] {
            let out = case.command().args(case.args(mode)).output().unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(1), "{key} {mode:?}: {stderr}");
            assert!(stderr.contains(&path) && stderr.contains(key), "{key} {mode:?}: {stderr}");
            assert!(!stderr.contains("D177-MARK"), "{stderr}");
        }
        assert!(!case.env.path("marker").exists());
        // 不檢查 hook 政策的指令不中止。
        let out = case.command().arg("doctor").output().unwrap();
        assert!(out.status.success(), "{key}: {}", String::from_utf8_lossy(&out.stderr));
    }
}

/// AC-167-14：其他層的 `disableAllHooks` 不是布林 → 同檔 hooks 不載入、`permissions` 照常採用；
/// 同檔有 PreToolUse 就 fail-closed：`-p` 直接拒絕，互動模式逐次詢問，沒有回答 y 就不執行。
#[test]
fn invalid_disable_all_hooks() {
    let deny = json!({"deny": ["Bash(touch *)"]});
    let table = [
        (pre("bad"), Some(json!({"allow": ["Bash"]})), CLOSED, false),
        (pre("bad"), Some(deny.clone()), DENIED, false),
        (pre("bad"), None, CLOSED, false),
        (hook("Stop", "", "bad"), None, "", true),
        (hook("Stop", "", "bad"), Some(deny), DENIED, false),
    ];
    std::thread::scope(|scope| {
        for value in [json!("yes"), json!(null)] {
            for (base, permissions, reason, runs) in table.clone() {
                let value = value.clone();
                scope.spawn(move || {
                    let mut user = with(base, "disableAllHooks", value);
                    if let Some(p) = &permissions {
                        user["permissions"] = p.clone();
                    }
                    let context = user.to_string();
                    let layers = Layers { user: Some(user), local: Some(pre("local")), ..Default::default() };
                    let (ran, run) = Case::new(&layers).print(STREAM);
                    assert_eq!(ran, ["local"], "{context}: {}", run.stderr);
                    assert_eq!(run.ran, runs, "{context}: {}", run.stderr);
                    assert!(run.stderr.contains("settings.json：disableAllHooks"), "{context}: {}", run.stderr);
                    assert!(run.stdout.contains(reason), "{context}: {}", run.stdout); // 工具結果
                    if reason == CLOSED {
                        assert!(run.stdout.contains("settings.json：disableAllHooks"), "{context}: {}", run.stdout);
                        let case = Case::new(&layers); // stub 只在第一個請求呼叫工具
                        let shown = case.decline();
                        assert!(shown.contains("disableAllHooks"), "{context}: {shown}");
                        assert!(!case.env.path("marker").exists(), "{context}: {shown}");
                    }
                });
            }
        }
    });
}

/// 不合法的值視為未設定，不會重新開啟較低層停用的 hook；訊息不回顯值。
#[test]
fn invalid_disable_all_hooks_does_not_override_lower_layers() {
    let layers = Layers {
        user: Some(with(pre("user"), "disableAllHooks", true)),
        local: Some(with(hook("Stop", "", "local"), "disableAllHooks", "D177-MARK")),
        ..Default::default()
    };
    let (ran, run) = Case::new(&layers).print(&[]);
    assert!(ran.is_empty() && run.ran, "{ran:?}: {}", run.stderr);
    assert!(run.stderr.contains("disableAllHooks") && !run.stderr.contains("D177-MARK"), "{}", run.stderr);
}

/// 沒有載入的層，hooks 與 `disableAllHooks` 都不計；safe mode 仍載入各層，只移除非 managed 的 hooks。
#[test]
fn excluded_layers_and_safe_mode() {
    let layers = Layers {
        managed: Some(pre("managed")),
        user: Some(with(pre("user"), "disableAllHooks", true)),
        project: Some(pre("project")),
        ..Default::default()
    };
    let sources = ["--setting-sources", "project"];
    let case = Case::new(&layers);
    assert_eq!(case.print(&sources).0, ["managed", "project"]);
    case.goal(&sources, GOAL_SET);

    let case = Case::new(&layers);
    assert_eq!(case.print(&["--safe-mode"]).0, ["managed"]);
    case.goal(&["--safe-mode"], BY_DISABLE);

    let case = Case::new(&Layers { user: Some(pre("user")), ..layers });
    assert_eq!(case.print(&["--safe-mode"]).0, ["managed"]);
    case.goal(&["--safe-mode"], GOAL_SET);
}

/// L3：不支援類型的警告只針對會執行的層；「Matching actions are blocked」與工具是否被擋一致。
#[test]
fn unsupported_type_warning_matches_what_runs() {
    let prompt = |event: &str| json!({"hooks": {event: [{"hooks": [{"type": "prompt", "prompt": "x", "onFailure": "block"}]}]}});
    let key = |key: &str| json!({key: true});
    let table = [
        (json!({}), json!({}), &[][..], true),
        (key("allowManagedHooksOnly"), json!({}), &[], false),
        (key("disableAllHooks"), json!({}), &[], false),
        (json!({}), key("disableAllHooks"), &[], false),
        (json!({}), json!({}), &["--safe-mode"], false),
    ];
    for (managed, user, args, blocked) in table {
        let merge = |mut base: Value, keys: &Value| {
            base.as_object_mut().unwrap().extend(keys.as_object().unwrap().clone());
            base
        };
        let layers = Layers {
            managed: Some(merge(pre("managed"), &managed)),
            user: Some(merge(prompt("PreToolUse"), &user)),
            project: Some(prompt("SessionStart")),
            ..Default::default()
        };
        let (_, run) = Case::new(&layers).print(args);
        let context = format!("{managed} {user} {args:?}: {}", run.stderr);
        assert_eq!(run.stderr.contains(BLOCKED), blocked, "{context}");
        assert_eq!(run.warnings().len(), usize::from(blocked), "{context}");
        assert_eq!(run.stderr.contains("does not support this event"), blocked, "{context}");
        assert_eq!(run.ran, !blocked, "{context}");
    }
    // managed 自己的 hook 在 `allowManagedHooksOnly` 下仍會擋，也仍要警告。
    let managed = merge_only(prompt("PreToolUse"));
    let (_, run) = Case::new(&Layers { managed: Some(managed), ..Default::default() }).print(&[]);
    assert!(run.stderr.contains(BLOCKED) && !run.ran, "{}", run.stderr);
}

fn merge_only(base: Value) -> Value {
    with(base, "allowManagedHooksOnly", true)
}
