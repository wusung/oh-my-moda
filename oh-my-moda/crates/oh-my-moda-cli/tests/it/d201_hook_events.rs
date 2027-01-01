//! D-201 端到端驗收：不會執行的 hook 事件與外掛 hook 在啟動時警告。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[path = "d201_hook_events/run.rs"]
mod run;

use harness::Env;
use run::print;
use serde_json::{Value, json};

const MARK: &str = "D201-MARK";

/// `event` 底下有 `n` 個 command hook。
fn hooks(event: &str, n: usize) -> Value {
    let handlers = vec![json!({"type": "command", "command": format!("echo {MARK}")}); n];
    json!({"hooks": {event: [{"hooks": handlers}]}})
}

fn unsupported(path: &str, event: &str, n: usize) -> String {
    format!("warning: {path}: hooks.{event}: ommd does not support this event; its hooks will not run ({n} hook(s)).")
}

fn unknown(path: &str, event: &str, n: usize) -> String {
    format!("warning: {path}: hooks.{event}: unknown hook event (possible typo); its hooks will not run ({n} hook(s)).")
}

/// M1：五個來源各一例，路徑正確；被排除的層不警告，`--safe-mode` 只剩 managed。
#[test]
fn every_loaded_source_warns_with_its_path() {
    let env = Env::new();
    let user = env.user(&hooks("Setup", 2));
    let project = env.project(&hooks("Notification", 1));
    let local = env.put("work/.claude/settings.local.json", &hooks("Notification", 1));
    let custom = env.put("custom.json", &hooks("StopFailure", 1));
    let managed = env.put("managed.json", &hooks("PostCompact", 1));
    let check = |args: &[&str], mut want: Vec<String>| {
        let got = print(&env, &[("OMMD_MANAGED_SETTINGS_FILE", &managed)], &[&["--settings", &custom], args].concat());
        want.sort();
        assert_eq!(got.warnings(), want, "{args:?}: {}", got.stderr);
        assert!(!got.stderr.contains(MARK), "{}", got.stderr);
        assert_eq!(got.code, Some(0), "{}", got.stderr);
    };
    let from_user = unsupported(&user, "Setup", 2);
    let from_managed = unsupported(&managed, "PostCompact", 1);
    let from_custom = unsupported(&custom, "StopFailure", 1);
    check(&[], vec![
        from_user.clone(),
        unsupported(&project, "Notification", 1),
        unsupported(&local, "Notification", 1),
        from_custom.clone(),
        from_managed.clone(),
    ]);
    check(&["--setting-sources", "user"], vec![from_user, from_custom, from_managed.clone()]);
    check(&["--safe-mode"], vec![from_managed]);
}

/// M2：警告只在 stderr；stdout 與結束碼和沒有這些 hook 時相同。
#[test]
fn print_output_and_exit_code_are_unchanged() {
    for format in ["text", "json", "stream-json"] {
        let run = |settings: &Value| {
            let env = Env::new();
            env.user(settings);
            print(&env, &[], &["--output-format", format, "--verbose"])
        };
        let (plain, warned) = (run(&json!({})), run(&hooks("Notification", 1)));
        assert!(plain.warnings().is_empty(), "{format}: {}", plain.stderr);
        assert_eq!(warned.warnings().len(), 1, "{format}: {}", warned.stderr);
        assert_eq!((plain.code, warned.code), (Some(0), Some(0)), "{format}");
        assert!(warned.ran && warned.stdout.contains("reply-2"), "{format}: {}", warned.stdout);
        assert!(!warned.stdout.contains("will not run"), "{format}: {}", warned.stdout);
        assert_eq!(plain.stdout.lines().count(), warned.stdout.lines().count(), "{format}: {}", warned.stdout);
        if format == "text" {
            assert_eq!(plain.stdout, warned.stdout);
        } else {
            assert!(warned.stdout.lines().all(|l| serde_json::from_str::<Value>(l).is_ok()), "{}", warned.stdout);
        }
    }
}

/// M2（互動模式）：設定檔與外掛的警告在多個回合後仍各只有一次。
#[test]
fn interactive_mode_shows_each_warning_once() {
    let env = Env::new();
    let user = env.user(&hooks("Notification", 1));
    let plugin = plugin(&env, "d201-plugin", &hooks("PreToolUse", 1), None);
    let args = ["--permission-mode", "bypassPermissions", "--plugin-dir", &plugin];
    let screen = env.interactive(&args, &[("go", "reply-2"), ("again", "reply-3"), ("more", "reply-4")]);
    // 外掛 PreToolUse 會執行（SA-348 裁決 7），不再有外掛的 D-201 警告。
    let line = unsupported(&user, "Notification", 1);
    assert_eq!(screen.matches(&line).count(), 1, "{line}\n{screen}");
    assert!(!screen.contains("ommd does not run plugin hooks"), "{screen}");
}

/// M3：拼錯、只有大小寫不同、含控制字元與過長的名稱。
#[test]
fn unknown_names_are_reported_safely() {
    let env = Env::new();
    let user = env.user(&hooks("PreToolUze", 1));
    assert_eq!(print(&env, &[], &[]).warnings(), [unknown(&user, "PreToolUze", 1)]);

    let env = Env::new();
    let user = env.user(&hooks("pretooluse", 1));
    let want = unknown(&user, "pretooluse", 1) + " Did you mean \"PreToolUse\"?";
    assert_eq!(print(&env, &[], &[]).warnings(), [want]);

    let env = Env::new();
    let user = env.user(&hooks("Bad\u{1b}[2J\r\n\u{202e}Name", 1));
    let got = print(&env, &[], &[]);
    assert_eq!(got.warnings(), [unknown(&user, "Bad[2JName", 1)]);
    assert!(!got.stderr.contains(['\u{1b}', '\r', '\u{202e}']), "{:?}", got.stderr);

    let env = Env::new();
    env.user(&hooks(&"x".repeat(5000), 1));
    let got = print(&env, &[], &[]);
    assert!(got.warnings().len() == 1 && got.warnings()[0].len() < 400, "{}", got.stderr);
}

/// M3：只設支援的事件，或事件底下沒有 hook 時沒有警告。
#[test]
fn supported_or_empty_events_do_not_warn() {
    let env = Env::new();
    let mut settings = json!({"hooks": {"Notification": [], "Typo": [{"matcher": "x", "hooks": []}]}});
    for event in ["Interrupt", "PermissionRequest", "PostToolUse", "PostToolUseFailure", "PreCompact", "PreToolUse", "Stop", "SubagentStop", "UserPromptSubmit"] {
        settings["hooks"][event] = json!([{"hooks": [{"type": "command", "command": "true"}]}]);
    }
    env.user(&settings);
    let got = print(&env, &[], &[]);
    assert!(got.warnings().is_empty() && got.ran, "{}", got.stderr);
}

/// 做法 4：事件不支援時只印事件的警告，不再逐一列出不支援的類型。
#[test]
fn unsupported_event_is_not_also_reported_by_type() {
    let env = Env::new();
    let handlers = json!([{"type": "prompt", "prompt": "x"}, {"type": "command", "command": "x"}]);
    let user = env.user(&json!({"hooks": {"Notification": [{"hooks": handlers}, {"hooks": handlers}]}}));
    assert_eq!(print(&env, &[], &[]).warnings(), [unsupported(&user, "Notification", 4)]);
}

/// M4：同檔的 PreToolUse hook 與 `permissions.deny` 照常擋下工具。
#[test]
fn supported_event_and_permissions_in_the_same_file_still_apply() {
    let env = Env::new();
    let mut settings = hooks("Notification", 1);
    settings["hooks"]["Typo"] = settings["hooks"]["Notification"].clone();
    settings["hooks"]["PreToolUse"] = json!([{"matcher": "Bash", "hooks": [{"command": "echo no >&2; exit 2"}]}]);
    env.user(&settings);
    let got = print(&env, &[], &[]);
    assert_eq!(got.warnings().len(), 2, "{}", got.stderr);
    assert!(!got.ran, "PreToolUse 要擋下：{}", got.stderr);

    let env = Env::new();
    let mut settings = hooks("Notification", 1);
    settings["permissions"] = json!({"deny": ["Bash(touch *)"]});
    env.user(&settings);
    let got = print(&env, &[], &[]);
    assert!(got.warnings().len() == 1 && !got.ran, "deny 要生效：{}", got.stderr);
}

/// 建立含一個技能的外掛；`hooks_json` 為 null 時沒有 hooks 檔，`manifest_hooks` 寫入 manifest。
fn plugin(env: &Env, name: &str, hooks_json: &Value, manifest_hooks: Option<Value>) -> String {
    let root = env.path(name);
    for dir in ["skills/s", "hooks", ".claude-plugin"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    let skill = format!("---\nname: {name}-skill\ndescription: d\n---\nbody\n");
    std::fs::write(root.join("skills/s/SKILL.md"), skill).unwrap();
    let mut manifest = json!({"name": name});
    if let Some(hooks) = manifest_hooks {
        manifest["hooks"] = hooks;
    }
    env.put(&format!("{name}/.claude-plugin/plugin.json"), &manifest);
    if !hooks_json.is_null() {
        env.put(&format!("{name}/hooks/hooks.json"), hooks_json);
    }
    root.to_str().unwrap().to_string()
}

/// A7（SA-348 裁決 7）：外掛 hook 會執行，不再有「不執行」的 D-201 警告；`--plugin-dir` 外掛的 PreToolUse
/// exit 2 擋下模型要求的 Bash（標記檔不存在）。已安裝外掛的 PreToolUse 也會擋下，因此不會有任何警告行。
#[test]
fn d201_plugin_hooks_run_without_warning() {
    let env = Env::new();
    let block = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": "exit 2"}]}]}});
    let inline = json!({"Stop": [{"hooks": [{"type": "command", "command": "x"}]}]});
    let explicit = plugin(&env, "d201-explicit", &block, Some(inline));
    let installed = plugin(&env, "d201-installed", &block, None);
    let quiet = plugin(&env, "d201-quiet", &Value::Null, None);
    std::fs::create_dir_all(env.path("home/.ommd/plugins")).unwrap();
    let entry = |name: &str, path: &str| {
        json!({"name": name, "version": "", "enabled": true, "source": "default", "installed_at": "0", "path": path})
    };
    let registry = json!({"plugins": [entry("d201-installed", &installed), entry("d201-quiet", &quiet)]});
    env.put("home/.ommd/plugins/registry.json", &registry);

    let got = print(&env, &[], &["--plugin-dir", &explicit]);
    assert!(got.warnings().is_empty(), "{}", got.stderr);
    assert!(!got.ran && got.code == Some(0), "外掛 PreToolUse 應擋下 Bash：{}", got.stderr);
    assert!(!got.stdout.contains("will not run"), "{}", got.stdout);

    let got = print(&env, &[], &["--safe-mode"]);
    assert!(got.warnings().is_empty(), "{}", got.stderr);
}

/// `ommd hooks` 列出支援的事件。
#[test]
fn hooks_command_lists_supported_events() {
    let out = Env::new().command().env("OMMD_TRUST_WORKSPACE", "1").arg("hooks").output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let names: Vec<&str> = text
        .lines()
        .skip(1)
        .take_while(|l| !l.is_empty())
        .map(|l| l.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "Interrupt",
            "PermissionRequest",
            "PostToolUse",
            "PostToolUseFailure",
            "PreCompact",
            "PreSkillShellCommand",
            "PreToolUse",
            "SessionEnd",
            "SessionStart",
            "Stop",
            "SubagentStop",
            "UserPromptSubmit",
        ],
        "{text}"
    );
}
