//! REQ-332 第 3a 段整合測試（AC-332-16、AC-332-17；FR-332-15～17）。
//!
//! 隔離 HOME、本機 scripted stub、假權杖；以 stub 收到的請求判定。
//! 子代理請求 = 系統提示含代理內文（SENTINEL）的請求。
//! managed 設定以 `OMMD_MANAGED_SETTINGS_FILE` 指向暫存檔（不碰真實 /etc）。

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

use crate::sa381_agent_files::{
    agent_call, dirs, is_sub, project_agent, run, run_with_env, text, Run, SENTINEL,
};

/// 子代理請求的系統提示文字。
fn sub_system(run: &Run) -> Option<String> {
    run.requests
        .iter()
        .find(|q| is_sub(q))
        .and_then(|q| q["system"].as_str().map(str::to_string))
}

/// 唯一請求（`--agent` 主會話不委派子代理時只有一次模型請求）。
fn sole_request(run: &Run) -> &Value {
    &run.requests[0]
}

/// 任一請求是否含 needle（以整個請求 JSON 判斷，涵蓋系統提示與訊息）。
fn any_contains(run: &Run, needle: &str) -> bool {
    run.requests.iter().any(|q| q.to_string().contains(needle))
}

/// 子代理請求是否含 needle。
fn sub_contains(run: &Run, needle: &str) -> bool {
    run.requests.iter().any(|q| is_sub(q) && q.to_string().contains(needle))
}

fn managed_settings(home: &Path) -> PathBuf {
    let p = home.join("managed-settings.json");
    std::fs::write(&p, r#"{"claudeMd":"MANAGED-MARK"}"#).unwrap();
    p
}

/// 四個層各放一個標記：user、project（CLAUDE.md）、local（AGENTS.local.md）、managed。
fn lay_marks(home: &Path, work: &Path) {
    write_file(&home.join(".claude/AGENTS.md"), "USER-MARK\n");
    write_file(&work.join(".claude/AGENTS.md"), "PROJECT-MARK\n");
    write_file(&work.join("AGENTS.local.md"), "LOCAL-MARK\n");
}

fn write_file(path: &Path, content: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

// ---------- AC-332-16：omitClaudeMd ---------

#[test]
fn ac332_16_omit_claude_md_subagent_only_managed() {
    let (home, work) = dirs();
    lay_marks(home.path(), work.path());
    let managed = managed_settings(home.path());
    // omitClaudeMd: true → 子代理只有 managed 的標記
    project_agent(work.path(), "zt", "tools: Read\nomitClaudeMd: true\n");
    // 對照：不設 omitClaudeMd → 四個都有
    project_agent(work.path(), "zt2", "tools: Read\n");

    let extra = vec![("OMMD_MANAGED_SETTINGS_FILE", managed.to_str().unwrap())];
    let script = vec![agent_call("zt"), text("sub-ok"), text("end")];
    let r = run_with_env(&[], home.path(), work.path(), &json!({}), script, extra);

    // 主會話請求：四個都有（主會話不受代理的 omitClaudeMd 影響）。
    // 子代理請求內文含 SENTINEL，與主會話請求不同；主會話請求以非子代理判斷。
    let main_reqs: Vec<_> = r.requests.iter().filter(|q| !is_sub(q)).collect();
    assert!(!main_reqs.is_empty());
    let main_sys = main_reqs[0]["system"]
        .as_str()
        .expect("主會話請求應有系統提示")
        .to_string();
    assert!(main_sys.contains("MANAGED-MARK"), "主會話應有 managed：{main_sys}");
    assert!(main_sys.contains("USER-MARK"), "主會話應有 user：{main_sys}");
    assert!(main_sys.contains("PROJECT-MARK"), "主會話應有 project：{main_sys}");
    assert!(main_sys.contains("LOCAL-MARK"), "主會話應有 local：{main_sys}");

    // 子代理請求：只有 managed
    let sub_sys = sub_system(&r).expect("應有子代理請求");
    assert!(sub_sys.contains("MANAGED-MARK"), "子代理應有 managed：{sub_sys}");
    assert!(!sub_sys.contains("USER-MARK"), "子代理不應有 user：{sub_sys}");
    assert!(!sub_sys.contains("PROJECT-MARK"), "子代理不應有 project：{sub_sys}");
    assert!(!sub_sys.contains("LOCAL-MARK"), "子代理不應有 local：{sub_sys}");
}

#[test]
fn ac332_16_omit_claude_md_false_all_four() {
    let (home, work) = dirs();
    lay_marks(home.path(), work.path());
    let managed = managed_settings(home.path());
    project_agent(work.path(), "zt2", "tools: Read\nomitClaudeMd: false\n");

    let extra = vec![("OMMD_MANAGED_SETTINGS_FILE", managed.to_str().unwrap())];
    let script = vec![agent_call("zt2"), text("sub-ok"), text("end")];
    let r = run_with_env(&[], home.path(), work.path(), &json!({}), script, extra);

    let sub_sys = sub_system(&r).expect("應有子代理請求");
    assert!(sub_sys.contains("MANAGED-MARK"), "{sub_sys}");
    assert!(sub_sys.contains("USER-MARK"), "{sub_sys}");
    assert!(sub_sys.contains("PROJECT-MARK"), "{sub_sys}");
    assert!(sub_sys.contains("LOCAL-MARK"), "{sub_sys}");
}

#[test]
fn ac332_16_omit_claude_md_agent_main_session_all_four() {
    // 以 --agent 作為主會話：主會話請求四個都有（C7 的對照）。
    let (home, work) = dirs();
    lay_marks(home.path(), work.path());
    let managed = managed_settings(home.path());
    project_agent(work.path(), "zt", "tools: Read\nomitClaudeMd: true\n");

    let extra = vec![("OMMD_MANAGED_SETTINGS_FILE", managed.to_str().unwrap())];
    let script = vec![text("end")];
    let r = run_with_env(
        &["--agent", "zt"],
        home.path(),
        work.path(),
        &json!({}),
        script,
        extra,
    );

    let main_sys = sole_request(&r)["system"]
        .as_str()
        .expect("唯一請求應有系統提示")
        .to_string();
    assert!(main_sys.contains("MANAGED-MARK"), "{main_sys}");
    assert!(main_sys.contains("USER-MARK"), "{main_sys}");
    assert!(main_sys.contains("PROJECT-MARK"), "{main_sys}");
    assert!(main_sys.contains("LOCAL-MARK"), "{main_sys}");
}

// ---------- AC-332-17：initialPrompt ----------

#[test]
fn ac332_17_initial_prompt_main_session() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt3", "tools: Read\ninitialPrompt: INITP\n");
    // --agent 作為主會話：使用者訊息為 INITP\n\ngo
    let r = run(
        &["--agent", "zt3", "go"],
        home.path(),
        work.path(),
        &json!({}),
        vec![text("end")],
    );
    let main_req = &sole_request(&r);
    // --agent 主會話不委派子代理，只有一次請求；系統提示放代理 prompt（含 SENTINEL）。
    assert_eq!(r.requests.len(), 1);
    assert!(main_req.to_string().contains(SENTINEL));
    // 使用者訊息為 INITP\n\ngo（JSON 序列化會把換行轉成 \n）。
    let user_text = main_req["messages"]
        .as_array()
        .and_then(|m| m.first())
        .and_then(|m| m["content"][0]["text"].as_str())
        .unwrap_or("");
    assert_eq!(user_text, "INITP\n\ngo", "使用者訊息應為 initialPrompt＋提示：{user_text}");
}

#[test]
fn ac332_17_initial_prompt_not_for_subagent() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt3", "tools: Read\ninitialPrompt: INITP\n");
    // 同一代理作為子代理：請求中沒有 INITP，使用者的提示為 go
    let r = run(
        &[],
        home.path(),
        work.path(),
        &json!({}),
        vec![agent_call("zt3"), text("sub-end"), text("end")],
    );
    let sub = sub_system(&r).expect("應有子代理請求");
    assert!(!sub.contains("INITP"), "子代理不應含 initialPrompt：{sub}");
    // 子代理請求內文含 SENTINEL（代理內文），訊息為 go
    assert!(
        sub_contains(&r, SENTINEL),
        "子代理請求應含代理內文：{sub}"
    );
}
