//! SA-390（REQ-332 C1～C7、AC-332-14、15）：代理檔的 `skills` 在子代理啟動時載入技能全文。以送給模型的請求判定。
#![cfg(unix)]

use crate::d217_support::stub::{bash, blocks, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::process::Stdio;

const BASE: &str = "Base directory for this skill: ";

fn write(sb: &Sandbox, rel: &str, content: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

/// 專案代理 `zt`，`fields` 是額外的 frontmatter 行。
fn agent(fields: &str) -> Sandbox {
    let sb = Sandbox::new();
    write(&sb, "proj/.claude/agents/zt.md", &format!("---\nname: zt\ndescription: d\n{fields}\n---\nAGENT-BODY\n"));
    sb
}

/// 使用者技能；`fields` 是額外的 frontmatter 行。
fn skill(sb: &Sandbox, dir: &str, fields: &str, body: &str) {
    write(sb, &format!("home/.claude/skills/{dir}/SKILL.md"), &format!("---\ndescription: d\n{fields}\n---\n{body}\n"));
}

/// 代理 `zt` 與技能 `s1`、`s2`。
fn two_skills(fields: &str) -> Sandbox {
    let sb = agent(fields);
    skill(&sb, "s1", "", "S1-BODY");
    skill(&sb, "s2", "", "S2-BODY");
    sb
}

/// 主會話委派給 `zt`，之後模型依序回覆 `replies`；回傳全部請求與 stderr。
#[track_caller]
fn delegate(sb: &Sandbox, replies: Vec<Value>) -> (Vec<Value>, String) {
    let input = json!({"description": "d", "prompt": "SUB-GO", "subagent_type": "zt"});
    let call = json!({"type": "tool_use", "id": "toolu_main", "name": "Agent", "input": input});
    let replies: Vec<Value> = std::iter::once(call).chain(replies).collect();
    let total = replies.len();
    let (stub, port) = Stub::start(replies.into_iter().map(|block| Reply::Json(vec![block])).collect());
    let out = sb.command(port, &["-p", "go"]).stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{stderr}");
    assert_eq!(stub.received(), total, "{stderr}");
    ((1..=total).map(|n| stub.request(n)).collect(), stderr)
}

/// 子代理沒有呼叫工具就結束；回傳（主會話第一個請求、子代理請求、stderr）。
#[track_caller]
fn started(sb: &Sandbox) -> (Value, Value, String) {
    let (mut requests, stderr) = delegate(sb, vec![text("SUB-END"), text("END")]);
    let sub = requests.remove(1);
    assert!(sub.to_string().contains("AGENT-BODY"), "第二個請求應是子代理的");
    (requests.remove(0), sub, stderr)
}

/// 子代理請求中，委派內容之後的使用者文字，依序。
#[track_caller]
fn preloaded(sub: &Value) -> Vec<String> {
    let texts = blocks(sub).into_iter().filter(|(role, b)| role == "user" && b["type"] == "text");
    let texts: Vec<String> = texts.map(|(_, b)| b["text"].as_str().unwrap().to_string()).collect();
    let at = texts.iter().position(|t| t == "SUB-GO").unwrap_or_else(|| panic!("沒有委派內容：{texts:?}"));
    texts[at + 1..].to_vec()
}

fn full_text(sb: &Sandbox, dir: &str, body: &str) -> String {
    format!("{BASE}{}\n\n{body}", sb.path(&format!("home/.claude/skills/{dir}")).display())
}

/// stderr 中說明 `name` 沒有載入的行數。
fn warnings(stderr: &str, name: &str) -> usize {
    stderr.lines().filter(|l| l.contains(&format!("skills：{name} 未載入"))).count()
}

/// C1：清單與逗號字串都依序載入全文；主會話沒有。
#[test]
fn skills_follow_the_delegated_prompt_in_order() {
    for fields in ["skills: [s1, s2]", "skills: s1, s2"] {
        let sb = two_skills(fields);
        let (main, sub, stderr) = started(&sb);
        let got: Vec<String> = preloaded(&sub).iter().map(|t| t.trim_end().to_string()).collect();
        assert_eq!(got, [full_text(&sb, "s1", "S1-BODY"), full_text(&sb, "s2", "S2-BODY")], "{fields}");
        assert!(!main.to_string().contains("-BODY"), "主會話不載入");
        assert!(!stderr.contains("未載入"), "{stderr}");
    }
}

/// 同一個技能以目錄名稱與顯示名稱各列一次，只送一份。對照：兩個不同的技能各一份。
#[test]
fn one_skill_listed_under_two_names_is_sent_once() {
    for (second, copies) in [("other", 1), ("s2", 2)] {
        let sb = agent(&format!("skills: [s1, {second}]"));
        skill(&sb, "s1", "name: other", "S1-BODY");
        skill(&sb, "s2", "", "S2-BODY");
        let (_, sub, stderr) = started(&sb);
        assert_eq!(preloaded(&sub).iter().filter(|t| t.starts_with(BASE)).count(), copies, "{second}：{stderr}");
        assert!(!stderr.contains("未載入"), "{stderr}");
    }
}

/// C2：找不到的與模型不可呼叫的略過，各警告一次；其他照常載入。
#[test]
fn unusable_skills_are_skipped_with_a_warning() {
    let sb = two_skills("skills: [nope, off, s1]");
    skill(&sb, "off", "disable-model-invocation: true", "OFF-BODY");
    let (_, sub, stderr) = started(&sb);
    let got = preloaded(&sub);
    assert!(got.len() == 1 && got[0].contains("S1-BODY"), "{got:?}");
    assert_eq!((warnings(&stderr, "nope"), warnings(&stderr, "off"), warnings(&stderr, "s1")), (1, 1, 0), "{stderr}");
}

/// C3：代理沒有 Skill 工具也載入。
#[test]
fn skills_load_without_the_skill_tool() {
    let sb = two_skills("tools: Read\nskills: s1");
    let (_, sub, _) = started(&sb);
    assert!(preloaded(&sub).concat().contains("S1-BODY"));
    let tools: Vec<&str> = sub["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(tools, ["read"]);
}

/// AC-332-15：deny 的技能不載入並警告。
#[test]
fn denied_skills_are_not_loaded() {
    for (deny, loaded) in [(json!([]), &["S1-BODY", "S2-BODY"][..]), (json!(["Skill(s1)"]), &["S2-BODY"]), (json!(["Skill"]), &[])] {
        let sb = two_skills("skills: [s1, s2]");
        sb.settings(json!({"permissions": {"deny": deny}}));
        let (_, sub, stderr) = started(&sb);
        let got = preloaded(&sub);
        assert_eq!(got.len(), loaded.len(), "{deny}：{got:?}");
        assert!(got.iter().zip(loaded).all(|(text, body)| text.contains(body)), "{deny}：{got:?}");
        assert_eq!(warnings(&stderr, "s1") + warnings(&stderr, "s2"), 2 - loaded.len(), "{stderr}");
    }
}

/// AC-332-14：內嵌命令沒有獲准時代理不啟動，錯誤交給主會話。對照：有 allow 規則時執行並附上輸出。
#[test]
fn an_unapproved_embedded_command_stops_the_agent() {
    let body = "!`touch ran`\n\n!`echo CMD-$((40+2))`";
    let sb = agent("skills: s1");
    skill(&sb, "s1", "", body);
    let (requests, _) = delegate(&sb, vec![text("END")]); // 兩個請求都屬於主會話
    let last = requests[1].to_string();
    assert!(!last.contains("AGENT-BODY"), "沒有子代理請求");
    assert!(last.contains("Agent 'zt' was not started: skill 's1':") && last.contains("touch ran"), "{last}");
    assert!(!sb.ran("ran"));

    let sb = agent("skills: s1");
    skill(&sb, "s1", "", body);
    sb.settings(json!({"permissions": {"allow": ["Bash(touch *)", "Bash(echo *)"]}}));
    let (_, sub, _) = started(&sb);
    assert!(preloaded(&sub).concat().contains("CMD-42"), "{sub}");
    assert!(sb.ran("ran"));
}

/// C5：技能的 `allowed-tools` 不放寬子代理的權限。對照：設定檔的 allow 規則有效。
#[test]
fn allowed_tools_of_a_skill_do_not_apply_to_the_agent() {
    for allow in [json!([]), json!(["Bash(touch *)"])] {
        let sb = agent("skills: s1");
        skill(&sb, "s1", "allowed-tools: Bash(touch *)", "S1-BODY");
        sb.settings(json!({"permissions": {"allow": allow}}));
        let (requests, _) = delegate(&sb, vec![bash("toolu_sub", "touch sub-ran"), text("SUB-END"), text("END")]);
        assert!(preloaded(&requests[1]).concat().contains("S1-BODY"));
        assert_eq!(sb.ran("sub-ran"), allow != json!([]), "{allow}");
    }
}

/// C7：最多載入 32 個。
#[test]
fn at_most_32_skills_are_loaded() {
    let names: Vec<String> = (0..33).map(|i| format!("sk{i:02}")).collect();
    let sb = agent(&format!("skills: [{}]", names.join(", ")));
    names.iter().for_each(|name| skill(&sb, name, "", &format!("BODY-{name}")));
    let (_, sub, _) = started(&sb);
    let got = preloaded(&sub);
    assert_eq!(got.len(), 32);
    assert!(got.iter().zip(&names).all(|(text, name)| text.contains(&format!("BODY-{name}"))), "{got:?}");
}
