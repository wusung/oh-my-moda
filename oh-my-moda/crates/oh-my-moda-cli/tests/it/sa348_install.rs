//! SA-348（REQ-311 批次 1b）：安裝與解除安裝相關的執行驗收（E1 新會話、E1 宣告形式、E4 目錄不存在、E10 Stop、E11 uninstall）。
//! 由 `sa348_run_hooks.rs` 的 `be6905235` 之前版本取回（lead 審查退回）。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use crate::d214_support::stub::{Reply, Stub};
use harness::Env;
use run::print;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// 建立外掛目錄 `env/<dir>`，manifest 名稱為 `name`，`manifest_extra` 併入 plugin.json；`hooks_json` 寫入 hooks/hooks.json。
fn plugin(env: &Env, dir: &str, name: &str, hooks_json: Option<Value>, manifest_extra: Value) -> PathBuf {
    let root = env.path(dir);
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    let mut manifest = json!({"name": name});
    if let Value::Object(extra) = manifest_extra {
        for (k, v) in extra {
            manifest[k] = v;
        }
    }
    std::fs::write(root.join(".claude-plugin/plugin.json"), manifest.to_string()).unwrap();
    if let Some(hooks) = hooks_json {
        std::fs::create_dir_all(root.join("hooks")).unwrap();
        std::fs::write(root.join("hooks/hooks.json"), hooks.to_string()).unwrap();
    }
    root
}

/// `event` 下一個 command hook。
fn command_hook(event: &str, command: &str) -> Value {
    json!({"hooks": {event: [{"hooks": [{"type": "command", "command": command}]}]}})
}

/// 阻擋型 hook：建立標記檔後 exit 2。
fn block_with_flag(flag: &Path) -> Value {
    command_hook("PreToolUse", &format!("touch {}; exit 2", flag.display()))
}

fn bash(id: &str, command: &str) -> Value {
    message(json!([{"type": "tool_use", "id": id, "name": "bash", "input": {"command": command}}]), "tool_use")
}
fn say(text: &str) -> Value {
    message(json!([{"type": "text", "text": text}]), "end_turn")
}
fn message(content: Value, stop: &str) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
}

/// 依序回覆 `replies` 的模型；回傳 `-p` 輸出與收到的請求。
fn scripted(env: &Env, args: &[&str], replies: Vec<Value>) -> (run::Out, Vec<Value>) {
    let (stub, port) = Stub::start(replies.into_iter().map(|r| Reply::Whole(r.to_string())).collect());
    let url = format!("http://127.0.0.1:{port}");
    let out = print(env, &[("OMMD_BASE_URL", url.as_str())], args);
    (out, stub.requests())
}

/// E1（AC-311-01、02）：hooks 檔、manifest 行內物件、manifest 路徑、路徑與行內陣列，各自的 PreToolUse 都執行並擋下 Bash。
#[test]
fn e1_pretooluse_runs_for_each_declaration_form() {
    let env = Env::new();
    let forms: Vec<(&str, Option<Value>, Value)> = vec![
        ("file", Some(block_with_flag(&env.path("f-file"))), json!({})),
        (
            "inline",
            None,
            json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": format!("touch {}; exit 2", env.path("f-inline").display())}]}]}}),
        ),
        ("path", Some(block_with_flag(&env.path("f-path"))), json!({"hooks": "./hooks/hooks.json"})),
        (
            "array",
            Some(block_with_flag(&env.path("f-array"))),
            json!({"hooks": ["./hooks/hooks.json", {"PreToolUse": [{"hooks": [{"type": "command", "command": format!("touch {}; exit 0", env.path("f-array-inline").display())}]}]}]}),
        ),
    ];
    for (form, hooks, manifest) in forms {
        let dir = plugin(&env, &format!("e1-{form}"), &format!("e1-{form}"), hooks, manifest);
        let got = print(&env, &[], &["--plugin-dir", dir.to_str().unwrap()]);
        assert_eq!(got.code, Some(0), "{form}: {}", got.stderr);
        assert!(env.path(&format!("f-{form}")).exists(), "{form}：外掛 hook 應執行：{}", got.stderr);
        assert!(!got.ran, "{form}：exit 2 應擋下 Bash：{}", got.stderr);
        std::fs::remove_file(env.path(&format!("f-{form}"))).ok();
        if form == "array" {
            // 陣列中的行內項目也要實際載入並執行（自己的標記檔）。
            assert!(env.path("f-array-inline").exists(), "陣列中的行內項目應執行：{}", got.stderr);
            std::fs::remove_file(env.path("f-array-inline")).ok();
        }
    }
}

/// E1 補充：已安裝外掛的新會話也擋下（`plugin install` 後的新 `-p` 會話），擋下理由含該外掛名稱。
#[test]
fn e1_installed_plugin_blocks_in_a_new_session() {
    let env = Env::new();
    let flag = env.path("f-installed");
    let dir = plugin(&env, "e1-installed", "e1-installed", Some(block_with_flag(&flag)), json!({}));
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "install", dir.to_str().unwrap()]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let (got, requests) = scripted(&env, &[], vec![bash("t1", "touch x"), say("done")]);
    assert!(flag.exists(), "已安裝外掛的 hook 應執行：{}", got.stderr);
    assert!(requests.len() >= 2, "應有第二個請求");
    assert!(requests[1].to_string().contains("This hook comes from the e1-installed plugin."), "擋下理由應含外掛名稱：{}", requests[1]);
}

/// E4（AC-311-13，裁決 6，載入期）：外掛目錄不存在時 `--plugin-dir` 失敗、hook 不執行。
/// 會話中移走目錄的執行期情境由 `sa348_run_hooks.rs` 的 `e4_plugin_directory_removed_mid_session` 覆蓋。
#[test]
fn e4_missing_plugin_directory_is_a_failure() {
    let env = Env::new();
    let flag = env.path("f-gone");
    let hooks = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": format!("touch {}; exit 0", flag.display()), "onFailure": "block"}]}]}});
    let dir = plugin(&env, "e4-gone", "e4-gone", Some(hooks), json!({}));
    std::fs::remove_dir_all(&dir).unwrap();
    let got = print(&env, &[], &["--plugin-dir", dir.to_str().unwrap()]);
    assert_ne!(got.code, Some(0), "{}", got.stderr);
    assert!(!flag.exists(), "目錄不存在時 hook 不可執行");
}

/// E10：Stop 的外掛 hook 會執行（Interrupt 見 `sa348_interrupt.rs`）。
#[test]
fn e10_stop_plugin_hook_runs() {
    let env = Env::new();
    let flag = env.path("f-stop");
    let dir = plugin(&env, "e10", "e10", Some(command_hook("Stop", &format!("touch {}", flag.display()))), json!({}));
    let got = print(&env, &[], &["--plugin-dir", dir.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(flag.exists(), "Stop 的外掛 hook 應執行：{}", got.stderr);
}

/// E11：`uninstall` 刪除資料目錄；資料目錄為指向他處的符號連結時只移除連結，目標內容不受影響。
#[test]
fn e11_uninstall_removes_data_dir_and_only_the_link() {
    let env = Env::new();
    let dir = plugin(&env, "e11", "e11", Some(command_hook("Stop", "true")), json!({}));
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "install", dir.to_str().unwrap()]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let got = print(&env, &[], &[]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    let data = env.path("home/.ommd/plugins/data/e11");
    assert!(data.is_dir(), "執行後資料目錄應存在");
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "uninstall", "e11"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!data.exists(), "uninstall 應刪除資料目錄");

    // 符號連結：只移除連結。
    let target = env.path("link-target");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("keep.txt"), "keep").unwrap();
    let dir = plugin(&env, "e11b", "e11b", Some(command_hook("Stop", "true")), json!({}));
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "install", dir.to_str().unwrap()]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let link = env.path("home/.ommd/plugins/data/e11b");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "uninstall", "e11b"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(std::fs::symlink_metadata(&link).is_err(), "連結應被移除");
    assert_eq!(std::fs::read_to_string(target.join("keep.txt")).unwrap(), "keep", "目標內容不受影響");
}

/// AC-311-18（裁決，lead 9c53cc820 退回）：PreToolUse 的 `prompt` hook（ommd 尚未支援）加 `onFailure: "block"` 時，
/// 執行端擋下 Bash，理由送進模型；對照組不加 onFailure 時，hook 略過、Bash 照常執行、同外掛的技能照常載入。
#[test]
fn unsupported_prompt_type_blocks_with_on_failure_and_is_skipped_without() {
    for (label, on_failure) in [("block", Some("block")), ("control", None)] {
        let env = Env::new();
        let mut hook = json!({"type": "prompt", "prompt": "check"});
        if let Some(v) = on_failure {
            hook["onFailure"] = json!(v);
        }
        let root = plugin(
            &env,
            &format!("prompt-{label}"),
            &format!("prompt-{label}"),
            Some(json!({"hooks": {"PreToolUse": [{"hooks": [hook]}]}})),
            json!({}),
        );
        let skill = root.join("skills/s");
        std::fs::create_dir_all(&skill).unwrap();
        std::fs::write(skill.join("SKILL.md"), format!("---\nname: sk-{label}\ndescription: from prompt-{label}\n---\nbody\n")).unwrap();
        let flag = env.path(&format!("f-prompt-{label}"));
        let (got, requests) = scripted(&env, &["--plugin-dir", root.to_str().unwrap()], vec![bash("t1", &format!("touch {}", flag.display())), say("done")]);
        assert_eq!(got.code, Some(0), "{label}: {}", got.stderr);
        assert!(requests.len() >= 2, "{label}：應有第二個請求");
        let system = requests[0]["system"].to_string();
        assert!(system.contains(&format!("sk-{label}")), "{label}：技能應照常載入");
        if on_failure.is_some() {
            assert!(!flag.exists(), "{label}：onFailure block 應擋下 Bash：{}", got.stderr);
            assert!(requests[1].to_string().contains("hook error"), "{label}：擋下理由應送進模型");
        } else {
            assert!(flag.exists(), "{label}：未支援的類型略過，Bash 應執行：{}", got.stderr);
            assert!(!requests[1].to_string().contains("hook error"), "{label}：略過不應擋下");
        }
    }
}
