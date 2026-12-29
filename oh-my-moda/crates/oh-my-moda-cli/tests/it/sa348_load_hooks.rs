//! SA-348（REQ-311 批次 1a）：外掛 hook 的載入驗收。hook 只解析與保存，不執行（L6）。
//! 技能是否可用以送進模型的技能清單判斷：stub 收到的第一個請求，系統提示中每個技能一行，行內含技能名稱與 `from <外掛名稱>`。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use crate::d214_support::stub::Stub;
use harness::Env;
use run::{Out, print};
use serde_json::{Value, json};
use std::path::Path;

const SECRET: &str = "SA348-SECRET-COMMAND";

/// 建立外掛目錄（`env` 下的 `name`）：`skills` 各一個技能，技能描述為 `from <name>`；
/// `hooks_json` 寫入 hooks/hooks.json；`manifest` 為 plugin.json 內容（會補上 `name`）。
fn plugin(env: &Env, name: &str, skills: &[&str], hooks_json: Option<&str>, mut manifest: Value) -> String {
    let root = env.path(name);
    for skill in skills {
        let dir = root.join("skills").join(skill);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), format!("---\nname: {skill}\ndescription: from {name}\n---\nbody\n")).unwrap();
    }
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    manifest["name"] = json!(name);
    std::fs::write(root.join(".claude-plugin/plugin.json"), manifest.to_string()).unwrap();
    if let Some(text) = hooks_json {
        std::fs::create_dir_all(root.join("hooks")).unwrap();
        std::fs::write(root.join("hooks/hooks.json"), text).unwrap();
    }
    root.to_str().unwrap().to_string()
}

/// `event` 下一個 command hook。
fn hooks_file(event: &str, command: &str) -> String {
    json!({"hooks": {event: [{"hooks": [{"type": "command", "command": command}]}]}}).to_string()
}

/// 寫入登錄檔（`~/.ommd/plugins/registry.json`），每個外掛啟用，路徑為 `path`。
fn register(env: &Env, entries: &[(&str, &str)]) {
    std::fs::create_dir_all(env.path("home/.ommd/plugins")).unwrap();
    let plugins: Vec<Value> = entries
        .iter()
        .map(|(name, path)| {
            json!({"name": name, "version": "", "enabled": true, "source": "default", "installed_at": "0", "path": path})
        })
        .collect();
    env.put("home/.ommd/plugins/registry.json", &json!({"plugins": plugins}));
}

/// `ommd -p` 執行，模型請求經本機 stub 收下；回傳輸出與收到的請求。
fn run_model(env: &Env, args: &[&str]) -> (Out, Vec<Value>) {
    let (stub, port) = Stub::start(vec![]);
    let url = format!("http://127.0.0.1:{port}");
    let out = print(env, &[("OMMD_BASE_URL", &url)], args);
    (out, stub.requests())
}

/// 第一個請求的系統提示（沒有 `system` 字串時用整個請求的文字）。
fn system_text(requests: &[Value]) -> String {
    let Some(first) = requests.first() else { return String::new() };
    first["system"]
        .as_str()
        .map(str::to_string)
        .or_else(|| first["messages"][0]["content"].as_str().map(str::to_string))
        .unwrap_or_else(|| first.to_string())
}

/// 技能清單中是否有一行同時含技能名稱與 `from <plugin>`。
fn listed(text: &str, skill: &str, plugin: &str) -> bool {
    let origin = format!("from {plugin}");
    text.lines().any(|l| l.contains(skill) && l.contains(&origin))
}

/// L1：只有 `hooks/hooks.json`、沒有技能的外掛，`--plugin-dir` 與 `plugin install` 都成功。
#[test]
fn hooks_only_plugin_loads_with_plugin_dir_and_install() {
    let env = Env::new();
    let dir = plugin(&env, "sa348-hooks-only", &[], Some(&hooks_file("Stop", "true")), json!({}));
    let got = print(&env, &[], &["--plugin-dir", &dir]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(!got.stderr.contains("no plugins found"), "{}", got.stderr);
    assert!(!got.stderr.contains("ommd does not run"), "{}", got.stderr);

    let out = env
        .command()
        .env("OMMD_TRUST_WORKSPACE", "1")
        .args(["plugin", "install", &dir])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(!stderr.contains("載入失敗"), "{stderr}");
}

/// L2：裁決 4 每一列各一例，檢查結束碼與警告；結束碼 0 的列再加一個技能，斷言它出現在技能清單。
#[test]
fn each_failure_row_matches_the_spec_table() {
    let env = Env::new();
    std::fs::write(env.path("escape.json"), hooks_file("Stop", "true")).unwrap();
    // (後綴, hooks/hooks.json, manifest 的 hooks, 結束碼, 警告片段)
    let rows: Vec<(&str, Option<String>, Value, i32, &str)> = vec![
        ("broken-json", Some("{".into()), json!({}), 0, "JSON 語法錯誤"),
        ("unknown-event", Some(hooks_file("NoSuchEvent", "true")), json!({}), 0, "不是 Claude Code 的事件名稱"),
        (
            "stop-bad-type",
            Some(json!({"hooks": {"Stop": [{"hooks": [{"type": "bogus"}]}]}}).to_string()),
            json!({}),
            0,
            "Unknown hook type",
        ),
        (
            "pretooluse-bad-type",
            Some(json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "bogus"}]}]}}).to_string()),
            json!({}),
            1,
            "整個外掛不載入",
        ),
        ("pretooluse-outside-hooks", Some(json!({"PreToolUse": []}).to_string()), json!({}), 1, "整個外掛不載入"),
        ("manifest-no-dot-slash", None, json!({"hooks": "hooks/x.json"}), 1, "必須以 ./ 開頭"),
        ("manifest-missing", None, json!({"hooks": "./nope.json"}), 0, "路徑不存在"),
        ("manifest-outside", None, json!({"hooks": "./../escape.json"}), 0, "外掛目錄外"),
        ("hooks-type-error", None, json!({"hooks": 1}), 1, "整個外掛不載入"),
    ];
    for (suffix, hooks_json, manifest, code, fragment) in rows {
        let name = format!("sa348-row-{suffix}");
        let skill = format!("ok-{suffix}");
        let dir = plugin(&env, &name, &[skill.as_str()], hooks_json.as_deref(), manifest);
        let (got, requests) = run_model(&env, &["--plugin-dir", &dir]);
        assert_eq!(got.code, Some(code), "{suffix}: {}", got.stderr);
        assert!(got.stderr.contains(fragment), "{suffix}: {}", got.stderr);
        if code == 0 {
            assert!(got.stderr.contains("它的 hook 沒有執行"), "{suffix}: {}", got.stderr);
            assert!(listed(&system_text(&requests), &skill, &name), "{suffix}: 技能應載入：{}", got.stderr);
        }
    }
}

/// L2 補充：`hooks/hooks.json` 指向外部的符號連結照常載入。
#[test]
fn symlinked_hooks_file_outside_the_plugin_loads() {
    let env = Env::new();
    let target = env.path("linked.json");
    std::fs::write(&target, hooks_file("Stop", "true")).unwrap();
    let dir = plugin(&env, "sa348-link", &[], None, json!({}));
    std::fs::create_dir_all(Path::new(&dir).join("hooks")).unwrap();
    std::os::unix::fs::symlink(&target, Path::new(&dir).join("hooks/hooks.json")).unwrap();
    let got = print(&env, &[], &["--plugin-dir", &dir]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(!got.stderr.contains("ommd does not run"), "{}", got.stderr);
}

/// L2 補充：安裝遇到整個外掛不載入的錯誤即失敗，不寫入登錄檔。
#[test]
fn install_refuses_a_plugin_that_cannot_load() {
    let env = Env::new();
    let block = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "bogus"}]}]}}).to_string();
    let dir = plugin(&env, "sa348-install-bad", &[], Some(&block), json!({}));
    let out = env
        .command()
        .env("OMMD_TRUST_WORKSPACE", "1")
        .args(["plugin", "install", &dir])
        .output()
        .unwrap();
    assert!(!out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!env.path("home/.ommd/plugins/registry.json").exists(), "登錄檔不可寫入");
}

/// L3：警告不含 hook 內容（command、args 的值）。
#[test]
fn warnings_never_echo_hook_content() {
    let env = Env::new();
    let bad_args = json!({"hooks": {"Stop": [{"hooks": [{"command": SECRET, "args": "x"}]}]}}).to_string();
    let skipped = plugin(&env, "sa348-secret-skip", &[], Some(&bad_args), json!({}));
    let got = print(&env, &[], &["--plugin-dir", &skipped]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(got.stderr.contains("它的 hook 沒有執行"), "{}", got.stderr);
    assert!(!got.stderr.contains(SECRET), "{}", got.stderr);

    let fatal = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "bogus", "command": SECRET}]}]}}).to_string();
    let dir = plugin(&env, "sa348-secret-fatal", &[], Some(&fatal), json!({}));
    let got = print(&env, &[], &["--plugin-dir", &dir]);
    assert_eq!(got.code, Some(1), "{}", got.stderr);
    assert!(!got.stderr.contains(SECRET), "{}", got.stderr);
}

/// L4：已安裝的外掛與 `--plugin-dir` 的外掛同名 `dup`：命令列的 `dup` 可用且優先；已安裝的 `other` 可用；
/// 被略過的 `dup` 警告一次。
#[test]
fn explicit_plugin_wins_a_same_named_skill_and_other_skills_still_load() {
    let env = Env::new();
    let explicit = plugin(&env, "sa348-explicit", &["dup"], None, json!({}));
    let installed = plugin(&env, "sa348-installed", &["dup", "other"], None, json!({}));
    register(&env, &[("sa348-installed", installed.as_str())]);

    let (got, requests) = run_model(&env, &["--plugin-dir", &explicit]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    let warned: Vec<&str> = got.stderr.lines().filter(|l| l.contains("skill 'dup' is already loaded")).collect();
    assert_eq!(warned.len(), 1, "{}", got.stderr);
    assert!(warned[0].contains("sa348-installed"), "{}", warned[0]);

    let text = system_text(&requests);
    assert!(listed(&text, "dup", "sa348-explicit"), "命令列的 dup 應可用：{text}");
    assert!(!listed(&text, "dup", "sa348-installed"), "已安裝的 dup 應被略過：{text}");
    assert!(listed(&text, "other", "sa348-installed"), "已安裝的 other 應可用：{text}");
}

/// L4 補充（裁決 6）：已安裝的外掛有技能與壞的 `PreToolUse` hook → 結束碼 0、stderr 含「整個外掛不載入」、
/// 會話照常完成，該技能不在清單中。
#[test]
fn installed_plugin_with_broken_pretooluse_is_skipped_and_session_completes() {
    let env = Env::new();
    let block = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "bogus"}]}]}}).to_string();
    let bad = plugin(&env, "sa348-inst-bad", &["still-here"], Some(&block), json!({}));
    let good = plugin(&env, "sa348-inst-good", &["fine"], None, json!({}));
    register(&env, &[("sa348-inst-bad", bad.as_str()), ("sa348-inst-good", good.as_str())]);

    let (got, requests) = run_model(&env, &[]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(got.stderr.contains("整個外掛不載入"), "{}", got.stderr);
    assert!(!requests.is_empty(), "會話應照常送出模型請求：{}", got.stderr);
    let text = system_text(&requests);
    assert!(!text.contains("from sa348-inst-bad"), "整個外掛不載入，技能不應在清單中：{text}");
    assert!(listed(&text, "fine", "sa348-inst-good"), "其他已安裝外掛應照常載入：{text}");
}

/// L6（SA-348 裁決 7；1a 的斷言已反轉）：外掛的 `PreToolUse` hook 會執行，exit 2 擋下 Bash；不再有 D-201 警告。
#[test]
fn plugin_pretooluse_hook_runs_and_blocks() {
    let env = Env::new();
    let flag = env.path("hook-ran");
    let block = hooks_file("PreToolUse", &format!("touch {}; exit 2", flag.display()));
    let dir = plugin(&env, "sa348-guard", &[], Some(&block), json!({}));
    let got = print(&env, &[], &["--plugin-dir", &dir]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(flag.exists(), "外掛的 PreToolUse 應執行：{}", got.stderr);
    assert!(!got.ran, "exit 2 應擋下 Bash");
    assert!(!got.stderr.contains("ommd does not run"), "{}", got.stderr);
}

/// E7（FR-311-13、AC-311-18、AC-311-19）：每個不支援項目的警告各出現一次（事件、類型、`if`、`async`）；
/// 警告與輸出不含 hook 的命令或提示內容。
#[test]
fn e7_unsupported_items_each_warn_once_without_content() {
    let env = Env::new();
    let hooks = json!({"hooks": {
        "UserPromptSubmit": [{"hooks": [{"command": "SECRET-E7-EVENT"}]}],
        "Stop": [{"hooks": [
            {"type": "prompt", "prompt": "SECRET-E7-PROMPT"},
            {"command": "true", "if": "SECRET-E7-IF", "async": true}
        ]}]
    }})
    .to_string();
    let dir = plugin(&env, "sa348-e7", &[], Some(&hooks), json!({}));
    let got = print(&env, &[], &["--plugin-dir", &dir]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    for needle in ["hooks.UserPromptSubmit", "類型 prompt", "欄位 if", "欄位 async"] {
        assert_eq!(got.stderr.matches(needle).count(), 1, "{needle} 應只警告一次：{}", got.stderr);
    }
    assert!(!got.stderr.contains("SECRET-E7"), "警告不可含 hook 內容：{}", got.stderr);
    assert!(!got.stdout.contains("SECRET-E7"), "{}", got.stdout);
}
