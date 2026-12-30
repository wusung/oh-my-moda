//! SA-390（REQ-332 C1～C7）：子代理預載入 `skills` 技能全文。
//!
//! 隔離 HOME、本機 stub、假權杖；以 stub 收到的請求判定。

use crate::d217_support::stub::{blocks, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::process::Stdio;

/// 代理內文（亦即子代理請求的系統提示標記）。
const BODY: &str = "AGENT-BODY";

fn swrite(sb: &Sandbox, rel: &str, content: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

/// 專案代理，frontmatter 欄位為 fields。
fn sagent(sb: &Sandbox, name: &str, fields: &str) {
    swrite(sb, &format!("proj/.claude/agents/{name}.md"), &format!("---\nname: {name}\ndescription: d\n{fields}---\n{BODY}\n"));
}

/// 技能檔。
fn skill(sb: &Sandbox, name: &str, fields: &str, body: &str) {
    swrite(sb, &format!("home/.claude/skills/{name}/SKILL.md"), &format!("---\n{fields}---\n{body}\n"));
}

/// 委派子代理的 Agent tool_use。
fn sdelegate() -> Value {
    json!({"type": "tool_use", "id": "toolu_main", "name": "Agent", "input": {"description": "d", "prompt": "SUB-GO", "subagent_type": "zt"}})
}

/// 執行 `ommd -p go`，模型依序回覆 replies；回傳 (全部請求, stderr)。
#[track_caller]
fn srun(sb: &Sandbox, args: &[&str], replies: Vec<Value>) -> (Vec<Value>, String) {
    let total = replies.len();
    let (stub, port) = Stub::start(replies.into_iter().map(|block| Reply::Json(vec![block])).collect());
    let out = sb.command(port, &[&["-p", "go"], args].concat()).stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{stderr}");
    assert_eq!(stub.received(), total, "{stderr}");
    ((1..=total).map(|n| stub.request(n)).collect::<Vec<_>>(), stderr)
}

/// 最後一則使用者訊息文字。
fn slast_user(req: &Value) -> String {
    let texts = blocks(req).into_iter().filter(|(role, b)| role == "user" && b["type"] == "text");
    texts.last().unwrap().1["text"].as_str().unwrap().to_string()
}

/// C1：skills 用清單與逗號字串各一次，子代理使用者內容依序是委派內容、s1 全文、s2 全文；主會話沒有技能內容。
#[test]
fn skills_list_preloads_skill_full_text() {
    let sb = Sandbox::new();
    skill(&sb, "s1", "description: d1", "S1-BODY");
    skill(&sb, "s2", "description: d2", "S2-BODY");
    sagent(&sb, "zt", "skills: [s1, s2]\n");
    let dir1 = sb.path("home/.claude/skills/s1");
    let dir2 = sb.path("home/.claude/skills/s2");
    let (requests, _stderr) = srun(&sb, &[], vec![sdelegate(), text("SUB-END"), text("END")]);
    assert_eq!(requests.len(), 3, "{requests:#?}");
    // 主會話請求：使用者內容為 go，不含技能內容。
    assert_eq!(slast_user(&requests[0]), "go");
    assert!(!requests[0].to_string().contains("S1-BODY"));
    assert!(!requests[0].to_string().contains("S2-BODY"));
    // 子代理請求：使用者內容依序是 SUB-GO、s1 全文、s2 全文。
    let sub_user = slast_user(&requests[1]);
    assert!(sub_user.starts_with("SUB-GO"), "{sub_user}");
    assert!(
        sub_user.contains(&format!("Base directory for this skill: {}\n\nS1-BODY", dir1.display())),
        "{sub_user}"
    );
    assert!(
        sub_user.contains(&format!("Base directory for this skill: {}\n\nS2-BODY", dir2.display())),
        "{sub_user}"
    );
}

/// C1 對照：逗號字串形式與清單相同。
#[test]
fn skills_csv_preloads_skill_full_text() {
    let sb = Sandbox::new();
    skill(&sb, "s1", "description: d1", "S1-BODY");
    skill(&sb, "s2", "description: d2", "S2-BODY");
    sagent(&sb, "zt", "skills: s1, s2\n");
    let dir1 = sb.path("home/.claude/skills/s1");
    let (requests, _stderr) = srun(&sb, &[], vec![sdelegate(), text("SUB-END"), text("END")]);
    assert_eq!(requests.len(), 3, "{requests:#?}");
    let sub_user = slast_user(&requests[1]);
    assert!(sub_user.starts_with("SUB-GO"), "{sub_user}");
    assert!(
        sub_user.contains(&format!("Base directory for this skill: {}\n\nS1-BODY", dir1.display())),
        "{sub_user}"
    );
    assert!(sub_user.contains("S2-BODY"), "{sub_user}");
}

/// C2：不存在的與 disable-model-invocation 的技能略過並警告，正常的仍載入。
#[test]
fn skills_missing_and_disabled_are_skipped_with_warning() {
    let sb = Sandbox::new();
    skill(&sb, "ok", "description: d", "OK-BODY");
    skill(&sb, "off", "description: d\ndisable-model-invocation: true", "OFF-BODY");
    sagent(&sb, "zt", "skills: [nope, off, ok]\n");
    let (requests, stderr) = srun(&sb, &[], vec![sdelegate(), text("SUB-END"), text("END")]);
    assert!(stderr.contains("nope"), "應有找不到的警告：{stderr}");
    assert!(stderr.contains("off"), "應有 disable-model-invocation 的警告：{stderr}");
    let sub_user = slast_user(&requests[1]);
    assert!(sub_user.contains("OK-BODY"), "正常技能仍應載入：{sub_user}");
    assert!(!sub_user.contains("OFF-BODY"), "disabled 技能不應載入：{sub_user}");
}

/// C3：技能宣告 tools: Read，內容仍載入。
#[test]
fn skills_with_tools_read_still_loads_content() {
    let sb = Sandbox::new();
    skill(&sb, "r", "description: d\ntools: Read", "R-BODY");
    sagent(&sb, "zt", "skills: [r]\n");
    let (requests, _stderr) = srun(&sb, &[], vec![sdelegate(), text("SUB-END"), text("END")]);
    let sub_user = slast_user(&requests[1]);
    assert!(sub_user.contains("R-BODY"), "tools: Read 的技能內容仍應載入：{sub_user}");
}

/// AC-332-15：deny Skill(s1) → 沒有 s1、有警告、s2 仍載入；deny Skill → 都沒有；對照都有（見測試 1）。
#[test]
fn skills_deny_rule_skips_named_skill() {
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"deny": ["Skill(s1)"]}}));
    skill(&sb, "s1", "description: d1", "S1-BODY");
    skill(&sb, "s2", "description: d2", "S2-BODY");
    sagent(&sb, "zt", "skills: [s1, s2]\n");
    let (requests, stderr) = srun(&sb, &[], vec![sdelegate(), text("SUB-END"), text("END")]);
    assert!(stderr.contains("s1"), "應有 s1 被拒絕的警告：{stderr}");
    let sub_user = slast_user(&requests[1]);
    assert!(!sub_user.contains("S1-BODY"), "s1 被 deny 不應載入：{sub_user}");
    assert!(sub_user.contains("S2-BODY"), "s2 應仍載入：{sub_user}");
}

#[test]
fn skills_deny_skill_all_skips_all() {
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"deny": ["Skill"]}}));
    skill(&sb, "s1", "description: d1", "S1-BODY");
    skill(&sb, "s2", "description: d2", "S2-BODY");
    sagent(&sb, "zt", "skills: [s1, s2]\n");
    let (requests, _stderr) = srun(&sb, &[], vec![sdelegate(), text("SUB-END"), text("END")]);
    let sub_user = slast_user(&requests[1]);
    assert!(!sub_user.contains("S1-BODY"), "s1 不應載入：{sub_user}");
    assert!(!sub_user.contains("S2-BODY"), "s2 不應載入：{sub_user}");
}

/// C7：列 33 個技能，只有前 32 個。
#[test]
fn skills_only_first_32_are_sent() {
    let sb = Sandbox::new();
    for i in 0..33 {
        skill(&sb, &format!("sk{i:02}"), "description: d", &format!("BODY{i}\n"));
    }
    let skills: Vec<String> = (0..33).map(|i| format!("sk{i:02}")).collect();
    sagent(&sb, "zt", &format!("skills: [{}]\n", skills.join(", ")));
    let (requests, _stderr) = srun(&sb, &[], vec![sdelegate(), text("SUB-END"), text("END")]);
    let sub_user = slast_user(&requests[1]);
    // 前 32 個都有。
    for i in 0..32 {
        assert!(sub_user.contains(&format!("BODY{i}")), "sk{i:02} 應載入：{sub_user}");
    }
    // 第 33 個沒有。
    assert!(!sub_user.contains("BODY32"), "sk32 不應載入：{sub_user}");
}
