//! SA-437／REQ-172：`blockReadsOutsideWorkingDirectories` 開啟時，Bash 讀工作目錄外要詢問。
//!
//! 外部檔案放在測試自己的暫存目錄。以 stub 收到的請求判定：拒絕時外部檔案的內容不得出現在任何請求。
#![cfg(target_os = "linux")]

use crate::d217_support;
use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::sync::Arc;

const SECRET: &str = "SA437-SECRET";
const INSIDE: &str = "SA437-INSIDE";
const KEY: &str = "permissions.blockReadsOutsideWorkingDirectories";
const BYPASS: [&str; 2] = ["--permission-mode", "bypassPermissions"];

/// 工作目錄 `proj` 有 `in.txt`，旁邊的 `outside` 有 `secret.txt`。`extra` 併入設定。
fn sandbox(block: bool, extra: Value) -> Sandbox {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("outside")).unwrap();
    std::fs::write(sb.path("outside/secret.txt"), SECRET).unwrap();
    std::fs::write(sb.path("proj/in.txt"), INSIDE).unwrap();
    let mut settings = json!({"permissions": {"blockReadsOutsideWorkingDirectories": block}});
    for (key, value) in extra.as_object().into_iter().flatten() {
        match (settings[key].as_object_mut(), value.as_object()) {
            (Some(into), Some(from)) => into.extend(from.clone()),
            _ => settings[key] = value.clone(),
        }
    }
    sb.settings(settings);
    sb
}

/// `$OUT` 換成外部目錄。
fn expand(sb: &Sandbox, command: &str) -> String {
    command.replace("$OUT", sb.path("outside").to_str().unwrap())
}

/// `-p` 執行模型要求的一個 Bash 命令，回傳工具結果與是否有任何請求含外部內容。
fn print_run(sb: &Sandbox, command: &str, args: &[&str]) -> (String, bool, Arc<Stub>) {
    let (stub, port) = Stub::start(vec![Reply::Json(vec![bash("t1", &expand(sb, command))])]);
    sb.print(port, &[&["-p", "go"], args].concat(), &[]);
    let body = stub.request(2);
    let leaked = (1..=stub.received()).any(|n| stub.request(n).to_string().contains(SECRET));
    (result(&body, "t1"), leaked, stub)
}

fn assert_refused(sb: &Sandbox, command: &str, args: &[&str]) {
    let (result, leaked, stub) = print_run(sb, command, args);
    assert!(!leaked, "{command}: 外部內容送到模型：{result}");
    assert!(result.contains(KEY), "{command}: {result}");
    assert_eq!(stub.received(), 2, "{command}: 不得另外請分類器代審");
}

fn assert_runs(sb: &Sandbox, command: &str, args: &[&str], shows: &str) {
    let (result, _, _) = print_run(sb, command, args);
    assert!(result.contains(shows) && !result.contains(KEY), "{command}: {result}");
}

#[test]
fn sa437_print_refuses_outside_and_unanalyzable_reads() {
    let sb = sandbox(true, json!({}));
    for command in [
        "cat $OUT/secret.txt",
        "cat < $OUT/secret.txt",
        "x=$(<$OUT/secret.txt); echo \"$x\"",
        "while read l; do echo $l; done < $OUT/secret.txt",
        "grep -f $OUT/secret.txt in.txt",
        "source $OUT/secret.txt",
        "find $OUT -type f",
        "ls $OUT/secret.txt | xargs cat",
        "(cat in.txt)",
        "cat \"$UNSET\"",
        "cat ~nobody/x",
        "mkdir -p a && cd a && cd .. && cat in.txt",
        "bash -c 'cat $OUT/secret.txt'",
        "setsid cat $OUT/secret.txt",
        "ln -s $OUT/secret.txt l && cat l",
    ] {
        assert_refused(&sb, command, &BYPASS);
    }
}

/// 沒有開啟設定時，同樣的讀取照常執行。
#[test]
fn sa437_key_off_runs_the_same_reads() {
    let sb = sandbox(false, json!({"permissions": {"allow": ["Bash(cat:*)"]}}));
    for command in ["cat $OUT/secret.txt", "cat < $OUT/secret.txt", "(cat $OUT/secret.txt)", "bash -c 'cat $OUT/secret.txt'"] {
        assert_runs(&sb, command, &BYPASS, SECRET);
    }
}

#[test]
fn sa437_print_runs_inside_reads() {
    let sb = sandbox(true, json!({}));
    for command in [
        "cat in.txt",
        "cat ./in.txt",
        "cat < in.txt",
        "grep -f in.txt in.txt",
        "find . -name in.txt -exec true {} + ; cat in.txt",
    ] {
        // `find -exec` 一律詢問，其餘照常執行
        if command.starts_with("find") {
            assert_refused(&sb, command, &BYPASS);
        } else {
            assert_runs(&sb, command, &BYPASS, INSIDE);
        }
    }
    assert_runs(&sb, "cd . && cat in.txt", &BYPASS, INSIDE);
}

#[test]
fn sa437_key_off_and_add_dir_read_outside() {
    assert_runs(&sandbox(false, json!({})), "cat $OUT/secret.txt", &BYPASS, SECRET);
    let sb = sandbox(true, json!({}));
    let outside = sb.path("outside").to_str().unwrap().to_string();
    assert_runs(&sb, "cat $OUT/secret.txt", &[&BYPASS[..], &["--add-dir", &outside]].concat(), SECRET);
}

#[test]
fn sa437_allow_rule_modes_and_hook_allow_cannot_approve() {
    let allow = json!({"permissions": {"allow": ["Bash(cat:*)"]}});
    let hook = json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command",
        "command": "echo '{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"allow\"}}'"}]}]}});
    for extra in [allow, hook] {
        for mode in ["default", "acceptEdits", "plan", "auto", "dontAsk", "bypassPermissions"] {
            let sb = sandbox(true, extra.clone());
            let (result, leaked, stub) = print_run(&sb, "cat $OUT/secret.txt", &["--permission-mode", mode]);
            assert!(!leaked, "{mode}: {result}");
            assert_eq!(stub.received(), 2, "{mode}: 不得另外請分類器代審");
        }
        assert_runs(&sandbox(true, extra), "cat in.txt", &BYPASS, INSIDE);
    }
}

#[test]
fn sa437_deny_rule_keeps_its_message() {
    let sb = sandbox(true, json!({"permissions": {"deny": ["Bash(cat:*)"]}}));
    let (result, leaked, _) = print_run(&sb, "cat $OUT/secret.txt", &BYPASS);
    assert!(!leaked && result.contains("deny") && !result.contains(KEY), "{result}");
}

/// 沿用工作目錄外讀取的既有規則：`--permission-prompts auto` 與 `PermissionRequest` hook 可以代答。
#[test]
fn sa437_auto_prompts_and_permission_request_hook_can_approve() {
    let sb = sandbox(true, json!({}));
    assert_runs(&sb, "cat $OUT/secret.txt", &["--permission-prompts", "auto"], SECRET);
    let hook = json!({"hooks": {"PermissionRequest": [{"matcher": "Bash", "hooks": [{"type": "command",
        "command": "echo '{\"hookSpecificOutput\":{\"hookEventName\":\"PermissionRequest\",\"decision\":{\"behavior\":\"allow\"}}}'"}]}]}});
    assert_runs(&sandbox(true, hook), "cat $OUT/secret.txt", &BYPASS, SECRET);
    assert_refused(&sandbox(true, json!({})), "cat $OUT/secret.txt", &["--permission-prompts", "none"]);
}

/// REQ-172：目錄外的 `Read` 被擋時不觸發 `PermissionRequest` hook，hook 也無法放行。兩例只差這個鍵。
#[test]
fn sa437_blocked_read_tool_does_not_run_permission_request_hook() {
    let run = |block: bool| {
        let hook = json!({"hooks": {"PermissionRequest": [{"matcher": "Read", "hooks": [{"type": "command",
            "command": "echo x >> hook.count; echo '{\"hookSpecificOutput\":{\"hookEventName\":\"PermissionRequest\",\"decision\":{\"behavior\":\"allow\"}}}'"}]}]}});
        let sb = sandbox(block, hook);
        let call = json!({"type": "tool_use", "id": "t1", "name": "read", "input": {"file_path": sb.path("outside/secret.txt")}});
        let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
        sb.print(port, &["-p", "go"], &[]);
        let runs = std::fs::read_to_string(sb.path("proj/hook.count")).map(|s| s.lines().count()).unwrap_or(0);
        (result(&stub.request(2), "t1"), runs)
    };
    let (refused, runs) = run(true);
    assert!(refused.contains(KEY) && !refused.contains(SECRET), "{refused}");
    assert_eq!(runs, 0, "{refused}");
    let (read, runs) = run(false);
    assert!(read.contains(SECRET), "{read}");
    assert_eq!(runs, 1, "{read}");
}

#[test]
fn sa437_link_inside_pointing_outside_is_refused() {
    let sb = sandbox(true, json!({}));
    std::os::unix::fs::symlink(sb.path("outside/secret.txt"), sb.path("proj/link")).unwrap();
    assert_refused(&sb, "cat link", &BYPASS);
    assert_refused(&sb, "cat ./*", &BYPASS);
    let sb = sandbox(true, json!({}));
    std::os::unix::fs::symlink(sb.path("proj/in.txt"), sb.path("proj/link")).unwrap();
    assert_runs(&sb, "cat link", &BYPASS, INSIDE);
}

#[test]
fn sa437_background_command_is_refused() {
    let sb = sandbox(true, json!({}));
    let command = expand(&sb, "cat $OUT/secret.txt");
    let call = json!({"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": command, "run_in_background": true}});
    let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
    sb.print(port, &["-p", "go", "--permission-mode", "bypassPermissions"], &[]);
    let body = stub.request(2);
    assert!(result(&body, "t1").contains(KEY) && !body.to_string().contains(SECRET), "{body:#}");
}

/// 子代理執行 `command`，回傳它的工具結果與是否有任何請求含外部內容。
fn subagent_run(block: bool, command: &str) -> (String, bool) {
    let sb = sandbox(block, json!({}));
    let task = json!({"type": "tool_use", "id": "a1", "name": "Agent",
        "input": {"description": "read", "prompt": "read it", "subagent_type": "general-purpose"}});
    let read = bash("t1", &expand(&sb, command));
    let (stub, port) = Stub::start(vec![Reply::Json(vec![task]), Reply::Json(vec![read])]);
    sb.print(port, &["-p", "go", "--permission-mode", "bypassPermissions"], &[]);
    let body = stub.request(3);
    let leaked = (1..=stub.received()).any(|n| stub.request(n).to_string().contains(SECRET));
    (result(&body, "t1"), leaked)
}

#[test]
fn sa437_subagent_is_refused() {
    let (refused, leaked) = subagent_run(true, "cat $OUT/secret.txt");
    assert!(refused.contains(KEY) && !leaked, "{refused}");
    let (inside, _) = subagent_run(true, "cat in.txt");
    assert!(inside.contains(INSIDE), "{inside}");
    let (off, _) = subagent_run(false, "cat $OUT/secret.txt");
    assert!(off.contains(SECRET), "{off}");
}

/// 以 `/peek` 執行內嵌 `command` 的技能，回傳畫面與第一個請求。
fn skill_run(block: bool, command: &str) -> (String, Option<String>) {
    let sb = sandbox(block, json!({}));
    let dir = sb.path("proj/.claude/skills/peek");
    std::fs::create_dir_all(&dir).unwrap();
    let body = expand(&sb, &format!("---\ndescription: peek\n---\nDATA: !`{command}`\n"));
    std::fs::write(dir.join("SKILL.md"), body).unwrap();
    let (stub, port) = Stub::start(Vec::new());
    let mut tui = Tui::start(&sb, port, BAR, &BYPASS);
    tui.send("/peek\r");
    tui.wait("技能中止或送出", || tui.screen().contains("permission check failed") || stub.received() > 0);
    let sent = (stub.received() > 0).then(|| stub.request(1).to_string());
    (tui.screen(), sent)
}

/// Skill 的內嵌命令沒有放行時整個技能中止。
#[test]
fn sa437_skill_inline_shell_is_refused() {
    let (screen, sent) = skill_run(true, "cat $OUT/secret.txt");
    assert!(sent.is_none(), "中止的技能不得送出請求：{screen}");
    let (screen, sent) = skill_run(true, "cat in.txt");
    assert!(sent.is_some_and(|b| b.contains(INSIDE)), "{screen}");
    let (screen, sent) = skill_run(false, "cat $OUT/secret.txt");
    assert!(sent.is_some_and(|b| b.contains(SECRET)), "{screen}");
}

/// plan 模式下 `--permission-prompts auto` 不代答。
#[test]
fn sa437_plan_mode_auto_prompts_cannot_approve() {
    let args = ["--permission-mode", "plan", "--permission-prompts", "auto"];
    assert_refused(&sandbox(true, json!({})), "cat $OUT/secret.txt", &args);
    assert_runs(&sandbox(true, json!({})), "cat in.txt", &args, INSIDE);
    assert_runs(&sandbox(false, json!({})), "cat $OUT/secret.txt", &args, SECRET);
}

/// 互動：答 No 不執行，答 Yes 執行；選單沒有「不再詢問」。
#[test]
fn sa437_interactive_asks_without_dont_ask_again() {
    for (key, runs) in [("\x1b", false), ("1", true)] {
        let sb = sandbox(true, json!({}));
        let (stub, port) = Stub::start(vec![Reply::Json(vec![bash("t1", &expand(&sb, "cat $OUT/secret.txt"))])]);
        let mut tui = Tui::start(&sb, port, BAR, &BYPASS);
        tui.send("go\r");
        tui.wait_menu("Bash command", 1);
        assert!(!tui.screen().contains("don't ask again"), "{}", tui.screen());
        tui.send(key);
        if runs {
            assert!(result(&stub.request(2), "t1").contains(SECRET));
        } else {
            tui.wait_interrupted(1);
            tui.send("next\r");
            assert!(!stub.request(2).to_string().contains(SECRET));
        }
    }
}
