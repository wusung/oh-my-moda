//! SA-390（REQ-332 FR-332-16、17）：代理檔的 `omitClaudeMd` 與 `initialPrompt`。以送給模型的請求判定。
#![cfg(unix)]

use crate::d217_support::stub::{blocks, text, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::{json, Value};
use std::process::{Output, Stdio};

/// 代理檔的內文，只出現在該代理的系統提示。
const BODY: &str = "AGENT-BODY";
const MARKS: [&str; 4] = ["MANAGED-MARK", "USER-MARK", "PROJECT-MARK", "LOCAL-MARK"];
const RULE: &str = "RULE-MARK";

fn write(sb: &Sandbox, rel: &str, content: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

/// 專案代理 `zt`，`fields` 是額外的 frontmatter 行。
fn agent(fields: &str) -> Sandbox {
    let sb = Sandbox::new();
    write(&sb, "proj/.claude/agents/zt.md", &format!("---\nname: zt\ndescription: d\n{fields}---\n{BODY}\n"));
    sb
}

/// 四層各一個標記，加上一條只在讀到 `src/` 的檔案時送出的規則。
fn with_instructions(fields: &str) -> Sandbox {
    let sb = agent(fields);
    write(&sb, "managed.json", &json!({"claudeMd": "MANAGED-MARK"}).to_string());
    write(&sb, "home/.claude/AGENTS.md", "USER-MARK\n");
    write(&sb, "proj/.claude/AGENTS.md", "PROJECT-MARK\n");
    write(&sb, "proj/AGENTS.local.md", "LOCAL-MARK\n");
    write(&sb, "proj/.claude/rules/src.md", &format!("---\npaths: [\"src/**\"]\n---\n{RULE}\n"));
    write(&sb, "proj/src/a.txt", "FILE-TEXT\n");
    sb
}

fn call(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

fn delegate() -> Value {
    call("toolu_main", "Agent", json!({"description": "d", "prompt": "SUB-GO", "subagent_type": "zt"}))
}

/// 執行 `ommd -p go`，模型依序回覆 `replies`；回傳全部請求。
#[track_caller]
fn print(sb: &Sandbox, args: &[&str], replies: Vec<Value>) -> (Vec<Value>, Output) {
    let total = replies.len();
    let (stub, port) = Stub::start(replies.into_iter().map(|block| Reply::Json(vec![block])).collect());
    let out = sb.command(port, &[&["-p", "go"], args].concat()).stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert_eq!(stub.received(), total, "{stderr}");
    ((1..=total).map(|n| stub.request(n)).collect(), out)
}

fn has(request: &Value, needle: &str) -> bool {
    request.to_string().contains(needle)
}

fn marks(request: &Value) -> Vec<&'static str> {
    MARKS.into_iter().filter(|m| has(request, m)).collect()
}

/// 請求中最後一則使用者訊息的文字。
fn last_user(request: &Value) -> String {
    let texts = blocks(request).into_iter().filter(|(role, b)| role == "user" && b["type"] == "text");
    texts.last().unwrap().1["text"].as_str().unwrap().to_string()
}

/// AC-332-16：`true` 時子代理只有 managed 的指示，讀到符合的檔案也不送規則；`false` 時都有。
/// 主會話的請求不受影響。
#[test]
fn omit_claude_md_leaves_only_managed_instructions() {
    for (omit, expected) in [(true, &MARKS[..1]), (false, &MARKS[..])] {
        let sb = with_instructions(&format!("tools: Read\nomitClaudeMd: {omit}\n"));
        let read = call("toolu_sub", "read", json!({"path": "src/a.txt"}));
        let (requests, _) = print(&sb, &[], vec![delegate(), read, text("SUB-END"), text("END")]);
        let sub: Vec<bool> = requests.iter().map(|r| has(r, BODY)).collect();
        assert_eq!(sub, [false, true, true, false], "omit={omit}");
        for (n, request) in requests.iter().enumerate() {
            let want = if sub[n] { expected } else { &MARKS[..] };
            assert_eq!(marks(request), want, "omit={omit}，第 {} 個請求", n + 1);
        }
        assert!(has(&requests[2], "FILE-TEXT"), "子代理沒有讀到檔案：{:#}", requests[2]);
        assert_eq!((has(&requests[1], RULE), has(&requests[2], RULE)), (false, !omit), "omit={omit}");
    }
}

/// C7：以 `--agent` 作為主會話時，`omitClaudeMd` 沒有作用。
#[test]
fn omit_claude_md_does_not_apply_to_the_main_session() {
    let sb = with_instructions("omitClaudeMd: true\n");
    let (requests, _) = print(&sb, &["--agent", "zt"], vec![text("END")]);
    assert!(has(&requests[0], BODY), "--agent 沒有生效");
    assert_eq!(marks(&requests[0]), MARKS);
}

/// AC-332-17：`initialPrompt` 只加在 `--agent` 主會話的提示之前，作為子代理時不使用。
#[test]
fn initial_prompt_applies_only_to_the_main_session() {
    let sb = agent("initialPrompt: INITP\n");
    let (requests, _) = print(&sb, &["--agent", "zt"], vec![text("END")]);
    assert!(has(&requests[0], BODY), "--agent 沒有生效");
    assert_eq!(last_user(&requests[0]), "INITP\n\ngo");

    let (requests, _) = print(&sb, &[], vec![delegate(), text("SUB-END"), text("END")]);
    assert!(has(&requests[1], BODY) && has(&requests[1], "SUB-GO"));
    assert!(requests.iter().all(|r| !has(r, "INITP")), "{requests:#?}");
}

/// AC-332-17：互動模式的 `initialPrompt` 可以是技能，使用者的提示成為參數。
#[test]
fn an_initial_prompt_can_run_a_skill_interactively() {
    let sb = agent("initialPrompt: /s1\n");
    write(&sb, "home/.claude/skills/s1/SKILL.md", "---\ndescription: d\n---\nS1-TEXT [$ARGUMENTS]\n");
    let (stub, port) = Stub::start(vec![]);
    let _tui = Tui::spawn(sb.command(port, &["--interactive", "--agent", "zt", "TASK-ARG"]), BAR);
    let sent = last_user(&stub.request(1));
    assert!(sent.contains("Base directory for this skill") && sent.contains("S1-TEXT [TASK-ARG]"), "{sent}");
}

/// 三個欄位都支援，不再警告；對照：`memory` 還不支援。
#[test]
fn the_fields_no_longer_warn() {
    let fields = "skills: []\nomitClaudeMd: true\ninitialPrompt: INITP\n";
    for (extra, warns) in [("", false), ("memory: user\n", true)] {
        let (_, out) = print(&agent(&format!("{fields}{extra}")), &[], vec![text("END")]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(stderr.contains("欄位目前不會生效：memory"), warns, "{stderr}");
        assert!(["skills", "omitClaudeMd", "initialPrompt"].iter().all(|f| !stderr.contains(f)), "{stderr}");
    }
}
