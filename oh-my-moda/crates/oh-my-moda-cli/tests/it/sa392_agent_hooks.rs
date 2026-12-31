//! SA-392：代理定義的 `hooks` 欄位（REQ-332 第 1 批，不含 Stop，SA-394）。
//!
//! 每個「沒有執行」都有只差一個條件、會執行的對照。hook 以標記檔證明有沒有執行。

use crate::sa381_agent_files::{agent_call, agent_file, any_request_contains, dirs, project_agent, run, sub_count, text, tool_use, write_file, SENTINEL};
use serde_json::{json, Value};
use std::path::Path;

/// 代理檔的 PreToolUse hook：子代理呼叫 Read 時觸發，建立標記檔。
fn agent_with_hook(marker: &Path) -> String {
    format!(
        "tools: read\nhooks:\n  PreToolUse:\n    - matcher: Read\n      hooks:\n        - type: command\n          command: touch {}\n",
        marker.display()
    )
}

/// 腳本：委派給 zt、子代理呼叫 Read，然後結束。
fn script() -> Vec<Value> {
    vec![agent_call("zt"), tool_use("read", json!({"path": "input.txt"})), text("sub-end"), text("end")]
}

/// 代理欄位（frontmatter 額外內容）。
fn agent_field(extra: &str) -> String {
    agent_file("zt", "Zt test agent", extra)
}

// ---------- 1～4：執行與信任條件 ----------

/// P1：專案層受信任資料夾的代理 hooks 執行（標記檔存在）。
#[test]
fn agent_file_hooks_execute_in_trusted_project() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let marker = work.path().join("agent-hook-ran");
    write_file(&home.path().join(".config/ommd/trusted-folders"), &format!("{}\n", work.path().display()));
    project_agent(work.path(), "zt", &agent_with_hook(&marker));
    let r = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "子代理應委派；stderr={}", r.stderr);
    assert!(marker.exists(), "受信任專案資料夾的代理 hooks 應執行；stderr={}", r.stderr);
}

/// P2：專案層未受信任資料夾的代理 hooks 被略過（無標記、有警告）；對照：受信任時執行。
#[test]
fn agent_file_hooks_skipped_in_untrusted_project() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let marker = work.path().join("agent-hook-ran");
    project_agent(work.path(), "zt", &agent_with_hook(&marker));
    let r = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "代理仍應可委派；stderr={}", r.stderr);
    assert!(!marker.exists(), "未受信任專案資料夾的代理 hooks 不得執行；stderr={}", r.stderr);
    assert!(r.stderr.contains("未受信任"), "應警告未受信任；stderr={}", r.stderr);

    // 對照：同一設定，資料夾受信任 → hook 執行。
    let (home2, work2) = dirs();
    std::fs::write(work2.path().join("input.txt"), "hello").unwrap();
    let marker2 = work2.path().join("agent-hook-ran");
    write_file(&home2.path().join(".config/ommd/trusted-folders"), &format!("{}\n", work2.path().display()));
    project_agent(work2.path(), "zt", &agent_with_hook(&marker2));
    let r2 = run(&[], home2.path(), work2.path(), &json!({}), script());
    assert!(r2.success, "stderr={}", r2.stderr);
    assert!(marker2.exists(), "對照：受信任時 hooks 應執行；stderr={}", r2.stderr);
}

/// P3：使用者層代理 hooks 不受資料夾信任限制，照常執行。
#[test]
fn agent_file_hooks_execute_in_user_layer() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let marker = work.path().join("agent-hook-ran");
    write_file(
        &home.path().join(".claude/agents/zt.md"),
        &agent_file("zt", "Zt test agent", &agent_with_hook(&marker)),
    );
    let r = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "子代理應委派；stderr={}", r.stderr);
    assert!(marker.exists(), "使用者層代理 hooks 應執行；stderr={}", r.stderr);
}

/// P4：`--agents` 代理 hooks 不受資料夾信任限制，照常執行。
#[test]
fn agent_file_hooks_execute_via_flag() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let marker = work.path().join("agent-hook-ran");
    let agents = json!({
        "zt": {
            "description": "d",
            "prompt": SENTINEL,
            "tools": ["read"],
            "hooks": {
                "PreToolUse": [
                    {"matcher": "Read", "hooks": [{"type": "command", "command": format!("touch {}", marker.display())}]}
                ]
            }
        }
    });
    let r = run(
        &["--agents", &agents.to_string()],
        home.path(),
        work.path(),
        &json!({}),
        script(),
    );
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "子代理應委派；stderr={}", r.stderr);
    assert!(marker.exists(), "`--agents` 代理 hooks 應執行；stderr={}", r.stderr);
}

// ---------- 5～8：Stop 與格式 ----------

/// P5：代理檔的 hooks.Stop 產生警告且不執行 Stop；其他 hooks 照常。
#[test]
fn agent_file_hooks_stop_warning() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let marker = work.path().join("agent-hook-ran");
    let stop_marker = work.path().join("stop-hook-ran");
    let extra = format!(
        "{}\nhooks:\n  Stop:\n    - matcher: *\n      hooks:\n        - type: command\n          command: touch {}\n",
        agent_with_hook(&marker),
        stop_marker.display()
    );
    write_file(&home.path().join(".config/ommd/trusted-folders"), &format!("{}\n", work.path().display()));
    project_agent(work.path(), "zt", &extra);
    let r = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "子代理應委派；stderr={}", r.stderr);
    assert!(r.stderr.contains("hooks.Stop 目前不會執行"), "應有 Stop 警告；stderr={}", r.stderr);
    assert!(!stop_marker.exists(), "Stop hook 不得執行；stderr={}", r.stderr);
    assert!(marker.exists(), "其他 hooks（PreToolUse）應照常執行；stderr={}", r.stderr);
}

/// P6：代理檔的 `hooks` 格式錯誤（非物件） → 整個代理略過，無法委派。
#[test]
fn agent_file_hooks_invalid_format_skips_agent() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let text = "---\nname: zt\ndescription: d\nhooks: not-an-object\n---\n你是 zt。\n";
    project_agent(work.path(), "zt", text);
    let r = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(r.success, "壞代理不得使程式失敗；stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 0, "格式錯誤的代理不得被委派；stderr={}", r.stderr);
    assert!(any_request_contains(&r, "Invalid subagent_type: zt"), "stderr={}", r.stderr);
}

/// P7：代理檔的 hooks 含不明事件，不明事件略過、已知事件保留。
#[test]
fn agent_file_hooks_unknown_event_skipped_others_kept() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let marker = work.path().join("agent-hook-ran");
    let unknown_marker = work.path().join("unknown-hook-ran");
    let extra = format!(
        "{}\nhooks:\n  NoSuchEvent:\n    - matcher: *\n      hooks:\n        - type: command\n          command: touch {}\n",
        agent_with_hook(&marker),
        unknown_marker.display()
    );
    write_file(&home.path().join(".config/ommd/trusted-folders"), &format!("{}\n", work.path().display()));
    project_agent(work.path(), "zt", &extra);
    let r = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "子代理應委派；stderr={}", r.stderr);
    assert!(!unknown_marker.exists(), "不明事件的 hook 不得執行；stderr={}", r.stderr);
    assert!(marker.exists(), "已知事件的 hook 應照常執行；stderr={}", r.stderr);
}

/// P8：`--agents` 的 hooks.Stop: [] 不應產生任何警告。
#[test]
fn agent_flag_hooks_stop_empty_no_warning() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let agents = json!({
        "zt": {
            "description": "d",
            "prompt": SENTINEL,
            "tools": ["read"],
            "hooks": {"Stop": []}
        }
    });
    let r = run(
        &["--agents", &agents.to_string()],
        home.path(),
        work.path(),
        &json!({}),
        script(),
    );
    assert!(r.success, "stderr={}", r.stderr);
    assert!(!r.stderr.contains("hooks.Stop"), "Stop: [] 不應有警告；stderr={}", r.stderr);
}

// ---------- 9～12：範圍與順序 ----------

/// P9：未受信任專案代理同一事件兩個群組，警告只列一次事件名稱。
#[test]
fn agent_file_hooks_two_groups_same_event_warning_once() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let marker1 = work.path().join("agent-hook-ran-1");
    let marker2 = work.path().join("agent-hook-ran-2");
    let extra = format!(
        "tools: read\nhooks:\n  PreToolUse:\n    - matcher: Read\n      hooks:\n        - type: command\n          command: touch {}\n    - matcher: Read\n      hooks:\n        - type: command\n          command: touch {}\n",
        marker1.display(),
        marker2.display()
    );
    project_agent(work.path(), "zt", &extra);
    let r = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "子代理應委派；stderr={}", r.stderr);
    assert!(!marker1.exists() && !marker2.exists(), "未受信任時 hooks 不得執行；stderr={}", r.stderr);
    let count = r.stderr.matches("PreToolUse").count();
    assert_eq!(count, 1, "同一事件名稱應只列一次；stderr={}", r.stderr);
}

/// P10：代理 hooks 僅在該代理執行期間有效；委派給其他代理時不執行。
#[test]
fn agent_hooks_only_for_that_agent() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let marker = work.path().join("agent-hook-ran");
    // 代理 zt 有 hooks，代理 other 沒有。
    write_file(&home.path().join(".config/ommd/trusted-folders"), &format!("{}\n", work.path().display()));
    project_agent(work.path(), "zt", &agent_with_hook(&marker));
    project_agent(work.path(), "other", "tools: read\n");
    let script = vec![agent_call("other"), tool_use("read", json!({"path": "input.txt"})), text("sub-end"), text("end")];
    let r = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "子代理應委派；stderr={}", r.stderr);
    assert!(!marker.exists(), "其他代理的 hooks 不得在本代理執行期間啟動；stderr={}", r.stderr);
}

/// P11：設定檔 hooks 與代理 hooks 都執行（兩個標記檔都存在）。
#[test]
fn settings_and_agent_hooks_both_run() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let agent_marker = work.path().join("agent-hook-ran");
    let settings_marker = work.path().join("settings-hook-ran");
    write_file(&home.path().join(".config/ommd/trusted-folders"), &format!("{}\n", work.path().display()));
    project_agent(work.path(), "zt", &agent_with_hook(&agent_marker));
    let settings = json!({
        "hooks": {
            "PreToolUse": [
                {"matcher": "Read", "hooks": [{"type": "command", "command": format!("touch {}", settings_marker.display())}]}
            ]
        }
    });
    let r = run(&[], home.path(), work.path(), &settings, script());
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "子代理應委派；stderr={}", r.stderr);
    assert!(agent_marker.exists(), "代理 hooks 應執行；stderr={}", r.stderr);
    assert!(settings_marker.exists(), "設定檔 hooks 應執行；stderr={}", r.stderr);
}

/// P12：主會話的工具呼叫不觸發代理 hooks（代理 hooks 只對該代理的子代理會話有效）。
#[test]
fn agent_hooks_not_run_for_main_session() {
    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let marker = work.path().join("agent-hook-ran");
    write_file(&home.path().join(".config/ommd/trusted-folders"), &format!("{}\n", work.path().display()));
    project_agent(work.path(), "zt", &agent_with_hook(&marker));
    // 主會話直接呼叫 Read，不委派給任何代理。
    let script = vec![tool_use("read", json!({"path": "input.txt"})), text("end")];
    let r = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 0, "不應有子代理請求；stderr={}", r.stderr);
    assert!(!marker.exists(), "主會話的工具呼叫不得觸�代理 hooks；stderr={}", r.stderr);
}

