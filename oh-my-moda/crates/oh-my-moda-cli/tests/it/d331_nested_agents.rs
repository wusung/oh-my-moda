//! D-331 Commit 1：子代理可再委派自訂代理；主會話與子代理共用代理清單。
//!
//! zt 與 other 都在使用者層（HOME/.claude/agents），各自有不同的內文標記，
//! 以 stub 收到的請求判定子代理是否真的被委派。

use crate::sa381_agent_files::{
    agent_call, any_request_contains, dirs, run, run_env, sub_count, text, tool_names, tool_use, Run, SENTINEL,
};
use serde_json::{json, Value};
use std::path::Path;

/// other 代理的內文標記（與 zt 的 SENTINEL-ZT 區別）。
const SENTINEL_OTHER: &str = "SENTINEL-OTHER";

/// 在使用者層寫代理檔；`sentinel` 出現在內文，出現在請求中即表示該請求的系統提示含該代理內文。
fn write_agent(home: &Path, name: &str, sentinel: &str, extra: &str) {
    let agents = home.join(".claude/agents");
    std::fs::create_dir_all(&agents).unwrap();
    std::fs::write(
        agents.join(format!("{name}.md")),
        format!(
            "---\nname: {name}\ndescription: {name} test agent\n{extra}---\n\n{sentinel} 你是 {name}。\n"
        ),
    )
    .unwrap();
}

/// 任一子代理請求（系統提示含 `sentinel`）。
fn sub_by_sentinel<'a>(run: &'a Run, sentinel: &str) -> Option<&'a Value> {
    run.requests.iter().find(|q| q.to_string().contains(sentinel))
}

/// 該子代理請求中 `Agent` 工具定義的描述文字（可見代理清單）。
fn agent_desc_of(run: &Run, sentinel: &str) -> String {
    sub_by_sentinel(run, sentinel)
        .and_then(|req| req["tools"].as_array())
        .and_then(|tools| tools.iter().find(|t| t["name"] == "Agent"))
        .map(|t| t.to_string())
        .unwrap_or_default()
}

// ---------- 自訂代理可再委派 ----------

#[test]
fn custom_agent_can_delegate_to_another_custom_agent() {
    let (home, work) = dirs();
    write_agent(home.path(), "zt", SENTINEL, "");
    write_agent(home.path(), "other", SENTINEL_OTHER, "");
    let r = run(
        &[],
        home.path(),
        work.path(),
        &json!({}),
        vec![
            agent_call("zt"),
            tool_use("Agent", json!({"description": "d", "prompt": "go", "subagent_type": "other"})),
            text("OTHER-DONE"),
            text("end"),
        ],
    );
    assert!(
        sub_count(&r) >= 2,
        "應有 zt 與 other 兩層子代理請求；stderr={}",
        r.stderr
    );
    assert!(
        sub_by_sentinel(&r, SENTINEL_OTHER).is_some(),
        "other 的請求應送到 stub（系統提示含 other 標記）；stderr={}",
        r.stderr
    );
    let desc = agent_desc_of(&r, SENTINEL);
    assert!(
        desc.contains("- other:"),
        "zt 請求的 Agent 工具說明應列出 other；desc={desc}"
    );
}

// ---------- deny 在巢狀層也生效 ----------

#[test]
fn deny_applies_to_nested_agent() {
    let (home, work) = dirs();
    write_agent(home.path(), "zt", SENTINEL, "");
    write_agent(home.path(), "other", SENTINEL_OTHER, "");
    let settings = json!({"permissions": {"deny": ["Agent(other)"]}});
    let r = run(
        &[],
        home.path(),
        work.path(),
        &settings,
        vec![
            agent_call("zt"),
            tool_use("Agent", json!({"description": "d", "prompt": "go", "subagent_type": "other"})),
            text("end"),
        ],
    );
    assert!(
        sub_by_sentinel(&r, SENTINEL_OTHER).is_none(),
        "不得有 other 的子代理請求；stderr={}",
        r.stderr
    );
    assert!(
        any_request_contains(&r, "has been denied by permission rule 'Agent(other)'"),
        "zt 應收到 deny 錯誤；stderr={}",
        r.stderr
    );
    let desc = agent_desc_of(&r, SENTINEL);
    assert!(desc.contains("- zt:"), "{desc}");
    assert!(
        !desc.contains("- other:"),
        "zt 的 Agent 工具說明不得列出 other；desc={desc}"
    );
}

// ---------- 括弧清單在子代理中被忽略 ----------

#[test]
fn bracket_list_ignored_in_subagent() {
    let (home, work) = dirs();
    write_agent(home.path(), "zt", SENTINEL, "tools: Agent(explorer)\n");
    write_agent(home.path(), "other", SENTINEL_OTHER, "tools: Read\n");
    let r = run(
        &[],
        home.path(),
        work.path(),
        &json!({}),
        vec![
            agent_call("zt"),
            tool_use("Agent", json!({"description": "d", "prompt": "go", "subagent_type": "other"})),
            text("OTHER-DONE"),
            text("end"),
        ],
    );
    assert!(
        sub_by_sentinel(&r, SENTINEL_OTHER).is_some(),
        "括弧清單被忽略後 zt 應仍能委派 other；stderr={}",
        r.stderr
    );
}

// ---------- 省略 Agent ----------

#[test]
fn omitted_agent_tool_not_in_subagent() {
    let (home, work) = dirs();
    write_agent(home.path(), "zt", SENTINEL, "tools: Read\n");
    let r = run(
        &[],
        home.path(),
        work.path(),
        &json!({}),
        vec![agent_call("zt"), text("ZT-DONE"), text("end")],
    );
    let sub = sub_by_sentinel(&r, SENTINEL).expect("zt 應有子代理請求");
    let names = tool_names(sub);
    assert!(
        !names.contains(&"Agent".to_string()),
        "zt 工具不應含 Agent；names={names:?}"
    );
}

// ---------- disallowedTools: Agent ----------

#[test]
fn disallowed_tools_agent_removed_in_subagent() {
    let (home, work) = dirs();
    write_agent(home.path(), "zt", SENTINEL, "disallowedTools: Agent\n");
    let r = run(
        &[],
        home.path(),
        work.path(),
        &json!({}),
        vec![agent_call("zt"), text("ZT-DONE"), text("end")],
    );
    let sub = sub_by_sentinel(&r, SENTINEL).expect("zt 應有子代理請求");
    let names = tool_names(sub);
    assert!(
        !names.contains(&"Agent".to_string()),
        "disallowedTools: Agent 應移除 Agent 工具；names={names:?}"
    );
}

/// 系統提示含 `sentinel` 的每個請求中有沒有 `Agent` 工具，依送出順序。
fn agent_tool_in(run: &Run, sentinel: &str) -> Vec<bool> {
    let sent = run.requests.iter().filter(|q| q.to_string().contains(sentinel));
    sent.map(|q| tool_names(q).contains(&"Agent".to_string())).collect()
}

// ---------- 深度上限：到達上限後移除子代理的 `Agent` 工具 ----------

/// 預設上限 3：第 1、2 層請求有 `Agent`、第 3 層沒有。
#[test]
fn default_limit_keeps_agent_in_first_two_layers_only() {
    let (home, work) = dirs();
    write_agent(home.path(), "zt", SENTINEL, "");
    write_agent(home.path(), "other", SENTINEL_OTHER, "");
    let r = run(
        &[],
        home.path(),
        work.path(),
        &json!({}),
        vec![
            agent_call("zt"),
            tool_use("Agent", json!({"description": "d", "prompt": "go", "subagent_type": "other"})),
            tool_use("Agent", json!({"description": "d", "prompt": "go", "subagent_type": "other"})),
            text("DONE"),
            text("end"),
        ],
    );
    // zt（第 1 層）：委派、收到結果各一次。
    assert_eq!(agent_tool_in(&r, SENTINEL), [true, true], "stderr={}", r.stderr);
    // other：第 2 層委派、第 3 層回答、第 2 層收到結果。
    assert_eq!(agent_tool_in(&r, SENTINEL_OTHER), [true, false, true], "stderr={}", r.stderr);
}

/// 上限 1：第 1 層就沒有 `Agent`。
#[test]
fn limit_one_removes_agent_in_first_layer() {
    let (home, work) = dirs();
    write_agent(home.path(), "zt", SENTINEL, "");
    let r = run_env(
        &[],
        home.path(),
        work.path(),
        &json!({}),
        vec![agent_call("zt"), text("ZT-DONE"), text("end")],
        &[("CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH", "1")],
    );
    assert_eq!(agent_tool_in(&r, SENTINEL), [false], "stderr={}", r.stderr);
}

/// 上限 2：第 1 層有 `Agent`、第 2 層沒有。
#[test]
fn limit_two_keeps_agent_in_first_layer_only() {
    let (home, work) = dirs();
    write_agent(home.path(), "zt", SENTINEL, "");
    write_agent(home.path(), "other", SENTINEL_OTHER, "");
    let r = run_env(
        &[],
        home.path(),
        work.path(),
        &json!({}),
        vec![
            agent_call("zt"),
            tool_use("Agent", json!({"description": "d", "prompt": "go", "subagent_type": "other"})),
            text("OTHER-DONE"),
            text("end"),
        ],
        &[("CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH", "2")],
    );
    assert_eq!(agent_tool_in(&r, SENTINEL), [true, true], "stderr={}", r.stderr);
    assert_eq!(agent_tool_in(&r, SENTINEL_OTHER), [false], "stderr={}", r.stderr);
}
