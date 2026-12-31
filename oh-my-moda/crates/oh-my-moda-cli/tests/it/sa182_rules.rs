//! SA-182（REQ-182）：規則檔 `.claude/rules/`。以送給模型的請求判斷。
//!
//! 樣式、frontmatter 與連結的窮舉在 config 的 `path_rules::globs` 與 agent 的 `claude_md::rules` 單元測試。
#![cfg(target_os = "linux")]

use crate::d114_support;
use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{Value, json};
use std::os::unix::fs::symlink;

const PROMPT: &str = "SA182-PROMPT";
const SCOPED: &str = "---\npaths: [\"src/api/**/*.ts\"]\n---\nAPI-RULE\n";

fn sandbox(files: &[(&str, &str)]) -> Sandbox {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("proj/.git")).unwrap();
    for (rel, text) in files {
        write(&sb, rel, text);
    }
    sb
}

fn write(sb: &Sandbox, rel: &str, text: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn call(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

fn read(id: &str, path: &str) -> Value {
    call(id, "read", json!({"path": path}))
}

/// 執行 `ommd -p`，模型依序回覆 `replies`；回傳各次請求。
#[track_caller]
fn print(sb: &Sandbox, replies: Vec<Vec<Value>>, args: &[&str]) -> Vec<Value> {
    let total = replies.len() + 1;
    let (stub, port) = Stub::start(replies.into_iter().map(Reply::Json).collect());
    assert!(sb.print(port, &[&["-p", PROMPT, "--permission-mode", "bypassPermissions"], args].concat(), &[]), "{args:?}");
    (1..=total).map(|n| stub.request(n)).collect()
}

/// `text` 在請求中出現的次數，含系統提示。
fn count(request: &Value, text: &str) -> usize {
    request.to_string().matches(text).count()
}

/// AC-182-01、02、10 之外的啟動載入：順序、標記，以及有 `paths` 的規則不在其中。
#[test]
fn sa182_unconditional_rules_are_sent_at_launch() {
    let sb = sandbox(&[
        ("home/.claude/AGENTS.md", "USER-AGENTS"),
        ("proj/.claude/AGENTS.md", "PROJ-AGENTS"),
        ("home/.claude/rules/z.md", "USER-RULE"),
        ("proj/.claude/rules/sub/a.md", "PROJ-RULE @../../../inc.md"),
        ("proj/inc.md", "PROJ-IMPORT"),
        ("proj/.claude/rules/api.md", SCOPED),
    ]);
    let sent = print(&sb, vec![], &[])[0].to_string();
    let order = ["USER-AGENTS", "PROJ-AGENTS", "USER-RULE", "PROJ-RULE", "PROJ-IMPORT"];
    let found: Vec<usize> = order.iter().map(|t| sent.find(t).unwrap_or_else(|| panic!("沒有 {t}：{sent}"))).collect();
    assert!(found.is_sorted(), "{found:?}");
    assert!(sent.contains(&format!("<!-- project rule: {} -->", sb.path("proj/.claude/rules/sub/a.md").display())), "{sent}");
    assert!(!sent.contains("API-RULE"), "{sent}");
}

/// AC-182-03、04：碰到符合的檔案才送出，每個會話一次；恢復會話時不重複。
#[test]
fn sa182_scoped_rules_follow_matching_files() {
    let cases = [
        ("read", json!({"path": "src/api/x.ts"}), 1),
        ("read", json!({"path": "src/api/missing.ts"}), 1),
        ("read", json!({"path": "src/other/z.ts"}), 0),
        ("write", json!({"path": "src/api/y.ts", "content": "y"}), 1),
        ("write", json!({"path": "src/other/y.ts", "content": "y"}), 0),
        ("edit", json!({"path": "src/api/x.ts", "old_string": "x", "new_string": "y"}), 1),
        ("edit", json!({"path": "src/api/x.ts", "old_string": "nope", "new_string": "y"}), 0),
        ("grep", json!({"pattern": "x", "path": "src/api/x.ts"}), 0),
    ];
    for (tool, input, expected) in cases {
        let sb = sandbox(&[("proj/.claude/rules/api.md", SCOPED), ("proj/src/api/x.ts", "x\n"), ("proj/src/other/z.ts", "z\n")]);
        let sent = print(&sb, vec![vec![call("t1", tool, input.clone())]], &[]);
        assert_eq!((count(&sent[0], "API-RULE"), count(&sent[1], "API-RULE")), (0, expected), "{tool} {input}");
        assert_complete(&sent[1]);
    }
}

#[test]
fn sa182_scoped_rules_are_sent_once_per_conversation() {
    let sb = sandbox(&[("proj/.claude/rules/api.md", SCOPED), ("proj/src/api/x.ts", "x\n"), ("proj/src/api/y.ts", "y\n")]);
    let two = vec![read("t1", "src/api/x.ts"), read("t2", "src/api/y.ts")];
    let sent = print(&sb, vec![two, vec![read("t3", "src/api/x.ts")]], &[]);
    let counts: Vec<usize> = sent.iter().map(|r| count(r, "API-RULE")).collect();
    assert_eq!(counts, [0, 1, 1]);
    assert_complete(&sent[2]);
    let resumed = print(&sb, vec![vec![read("t4", "src/api/y.ts")]], &["--continue"]);
    assert_eq!((count(&resumed[0], "API-RULE"), count(&resumed[1], "API-RULE")), (1, 1));
}

/// AC-182-12：壓縮後規則不在對話中，再碰到檔案時重新送出。
#[test]
fn sa182_scoped_rules_return_after_compaction() {
    let sb = sandbox(&[("proj/.claude/rules/api.md", SCOPED), ("proj/src/api/x.ts", "x\n")]);
    let again = |id: &str| Reply::Sse(vec![read(id, "src/api/x.ts")]);
    let end = |t: &str| Reply::Sse(vec![text(t)]);
    let (stub, port) = Stub::start(vec![again("t1"), end("FIRST-END"), end("<summary>SUMMARY</summary>"), again("t2"), end("SECOND-END")]);
    let mut tui = Tui::start(&sb, port, BAR, &["--permission-mode", "bypassPermissions"]);
    let idle = |tui: &Tui, shown: &str| {
        tui.wait(&format!("{shown} 與閒置的輸入區"), || {
            let screen = tui.screen();
            screen.contains(shown) && screen.contains("shift+tab") && !screen.contains("esc to interrupt")
        });
    };
    idle(&tui, "shift+tab");
    tui.send("one\r");
    assert_eq!(count(&stub.request(2), "API-RULE"), 1);
    idle(&tui, "FIRST-END");
    tui.send("/compact\r");
    stub.request(3);
    idle(&tui, "Compacted");
    tui.send("two\r");
    assert_eq!(count(&stub.request(4), "API-RULE"), 0);
    assert_eq!(count(&stub.request(5), "API-RULE"), 1);
    idle(&tui, "SECOND-END");
    tui.send("/exit\r");
    tui.wait_exit();
}

/// AC-182-09：`--setting-sources` 沒有列出的層不載入；`--bare`、`--safe-mode` 都不載入。
#[test]
fn sa182_layers_can_be_excluded() {
    let cases: [(&[&str], [usize; 3]); 5] = [
        (&[], [1, 1, 1]),
        (&["--setting-sources", "user"], [1, 0, 0]),
        (&["--setting-sources", "project,local"], [0, 1, 1]),
        (&["--bare"], [0, 0, 0]),
        (&["--safe-mode"], [0, 0, 0]),
    ];
    for (args, expected) in cases {
        let sb = sandbox(&[
            ("home/.claude/rules/u.md", "USER-RULE"),
            ("proj/.claude/rules/p.md", "PROJ-RULE"),
            ("proj/.claude/rules/api.md", SCOPED),
            ("proj/src/api/x.ts", "x\n"),
        ]);
        let sent = print(&sb, vec![vec![read("t1", "src/api/x.ts")]], args);
        assert_eq!(["USER-RULE", "PROJ-RULE", "API-RULE"].map(|t| count(&sent[1], t)), expected, "{args:?}");
    }
}

/// AC-182-11：專案外的規則要由使用者層或 managed 核准；帶 `paths` 的一律不載入。
#[test]
fn sa182_external_project_rules_need_approval() {
    let cases = [
        (None, "", 0),
        (Some("home/.ommd/settings.json"), "out/x.md", 1),
        (Some("home/.ommd/settings.json"), "out/", 1),
        (Some("managed.json"), "out/", 1),
        (Some("proj/.claude/settings.json"), "out/", 0),
    ];
    for (file, entry, expected) in cases {
        let sb = sandbox(&[("out/x.md", "OUTSIDE-RULE"), ("out/s.md", SCOPED), ("proj/.claude/rules/p.md", "PROJ-RULE"), ("proj/src/api/x.ts", "x\n")]);
        for name in ["x.md", "s.md"] {
            symlink(sb.path("out").join(name), sb.path("proj/.claude/rules").join(name)).unwrap();
        }
        if let Some(file) = file {
            let entry = format!("{}/{entry}", sb.path("").display().to_string().trim_end_matches('/'));
            write(&sb, file, &json!({"trustedExternalRules": [entry]}).to_string());
        }
        let sent = print(&sb, vec![vec![read("t1", "src/api/x.ts")]], &[]);
        let counts = ["PROJ-RULE", "OUTSIDE-RULE", "API-RULE"].map(|t| count(&sent[1], t));
        assert_eq!(counts, [1, expected, 0], "{file:?} {entry}");
    }
}

/// 未受信任的資料夾：`-p` 照常載入兩層規則，與 `AGENTS.md` 及 Claude Code 相同。
#[test]
fn sa182_print_mode_loads_rules_in_untrusted_folders() {
    let sb = d114_support::Sandbox::new();
    sb.write("home/.claude/rules/u.md", "USER-RULE");
    sb.write("proj/.claude/rules/p.md", "PROJ-RULE");
    let run = sb.run(&["-p", PROMPT]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let sent = sb.requests().join("\n");
    assert!(sent.contains("USER-RULE") && sent.contains("PROJ-RULE"), "{sent}");
}

/// FR-182-12：每個檔案一行，不含內容。
#[test]
fn sa182_debug_log_lists_each_rule() {
    let sb = sandbox(&[
        ("proj/.claude/rules/p.md", "PROJ-RULE"),
        ("proj/.claude/rules/broken.md", "---\npaths:\n  - **/*.ts\n---\nBROKEN-RULE"),
        ("proj/.claude/rules/api.md", SCOPED),
        ("proj/src/api/x.ts", "x\n"),
        ("out/x.md", "OUTSIDE-RULE"),
    ]);
    symlink(sb.path("out/x.md"), sb.path("proj/.claude/rules/x.md")).unwrap();
    let file = sb.path("debug.log");
    print(&sb, vec![vec![read("t1", "src/api/x.ts")]], &["--debug=rules", "--debug-file", file.to_str().unwrap()]);
    let log = std::fs::read_to_string(file).unwrap();
    let on_demand = format!("(on-demand:{})", sb.path("proj/src/api/x.ts").display());
    for (outcome, name) in [("(launch)", "/p.md"), ("(frontmatter-error", "/broken.md"), ("(launch)", "/broken.md"), (on_demand.as_str(), "/api.md"), ("(external-unapproved)", "/x.md")] {
        assert!(log.lines().any(|line| line.contains(outcome) && line.ends_with(name)), "{outcome} {name}：{log}");
    }
    assert!(!log.contains("-RULE"), "{log}");
}

fn bash(id: &str, command: &str) -> Value {
    call(id, "bash", json!({"command": command}))
}

/// `f`、`g` 各有 12 行（都含 `x`）與自己的規則。
fn two_files() -> Sandbox {
    let lines = "x\n".repeat(12);
    sandbox(&[
        ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
        ("proj/.claude/rules/g.md", "---\npaths: [\"g\"]\n---\nG-RULE"),
        ("proj/f", &lines),
        ("proj/g", &lines),
    ])
}

/// `F-RULE`、`G-RULE` 在請求中的次數。
fn both(request: &Value) -> [usize; 2] {
    ["F-RULE", "G-RULE"].map(|rule| count(request, rule))
}

/// AC-182-05：計入讀取的命令；寫法的窮舉在 config 的 `shell_reads` 單元測試。
#[test]
fn sa182_bash_reads_attach_rules() {
    let cases = [
        ("cat f", [1, 0]),
        ("head -n 5 f", [1, 0]),
        ("head --lines=5 f", [1, 0]),
        ("sed -n '1,5p' f", [1, 0]),
        ("sed -n 12p f", [1, 0]),
        ("grep -n x f", [1, 0]),
        ("FOO=bar cat f", [1, 0]),
        ("cat \"$PWD/f\"", [0, 0]),
        ("cat f; echo x", [1, 0]),
        ("cat f && cat g", [1, 1]),
        ("(cat f; { cat g; })", [1, 1]),
    ];
    for (command, expected) in cases {
        let sent = print(&two_files(), vec![vec![bash("t1", command)]], &[]);
        assert_eq!((both(&sent[0]), both(&sent[1])), ([0, 0], expected), "{command}");
        assert_complete(&sent[1]);
    }
}

/// AC-182-05：不計入的命令。對照：同一個會話接著執行 `cat g`，G 的規則會出現。
#[test]
fn sa182_other_bash_commands_do_not_attach_rules() {
    let mut cases: Vec<Value> = ["less f", "cat f | head", "cat f; false", "grep nomatch f", "sed -n '100,200p' f", "sed -n 13p f", "! cat f", "time cat f", "cat f & cat g"]
        .map(|command| json!({"command": command}))
        .into();
    cases.push(json!({"command": "cat f", "run_in_background": true}));
    for input in cases {
        let sent = print(&two_files(), vec![vec![call("t1", "bash", input.clone())], vec![bash("t2", "cat g")]], &[]);
        assert_eq!((both(&sent[1]), both(&sent[2])), ([0, 0], [0, 1]), "{input}");
    }
}

/// Bash 工具每次都在會話目錄執行，前一次的 `cd` 不影響相對路徑。
#[test]
fn sa182_bash_reads_use_the_session_directory() {
    let sb = two_files();
    write(&sb, "proj/.claude/rules/sub.md", "---\npaths: [\"sub/f\"]\n---\nSUB-RULE");
    write(&sb, "proj/sub/f", "x\n");
    let sent = print(&sb, vec![vec![bash("t1", "cd sub")], vec![bash("t2", "cat f")], vec![bash("t3", "cat sub/f")]], &[]);
    let counts: Vec<_> = sent.iter().map(|r| (count(r, "F-RULE"), count(r, "SUB-RULE"))).collect();
    assert_eq!(counts, [(0, 0), (0, 0), (1, 0), (1, 1)]);
}

/// 不論由哪個工具觸發，每個會話只附上一次。
#[test]
fn sa182_bash_and_read_share_the_once_per_conversation_limit() {
    let sent = print(&two_files(), vec![vec![read("t1", "f")], vec![bash("t2", "cat f")], vec![bash("t3", "cat g")]], &[]);
    assert_eq!(sent.iter().map(both).collect::<Vec<_>>(), [[0, 0], [1, 0], [1, 0], [1, 1]]);
}

/// FR-182-04 第 8 項：每次判定一行，不含命令內容。
#[test]
fn sa182_bash_decisions_are_in_the_debug_log() {
    let sb = two_files();
    let file = sb.path("debug.log");
    let commands = ["cat f # SECRET-NOTE", "less f", "grep nomatch f"];
    let replies = commands.iter().enumerate().map(|(i, c)| vec![bash(&format!("t{i}"), c)]).collect();
    print(&sb, replies, &["--debug=rules", "--debug-file", file.to_str().unwrap()]);
    let log = std::fs::read_to_string(file).unwrap();
    let found = |tail: &str| log.lines().filter(|line| line.ends_with(tail)).count();
    let matched = format!("bash-read-match {}", sb.path("proj/f").display());
    for tail in [matched.as_str(), "bash-read-nomatch unsupported-command", "bash-read-nomatch exit-status"] {
        assert_eq!(found(tail), 1, "{tail}：{log}");
    }
    assert!(!log.contains("SECRET-NOTE") && !log.contains("less f"), "{log}");
}

/// 有沒有規則不影響權限：放行與拒絕的工具結果都相同。
#[test]
fn sa182_rules_do_not_change_bash_permissions() {
    let results = |sb: &Sandbox| {
        let replies = [vec![bash("t1", "cat f")], vec![bash("t2", "touch made")]];
        let (stub, port) = Stub::start(replies.into_iter().map(Reply::Json).collect());
        sb.print(port, &["-p", PROMPT], &[]);
        assert!(!sb.ran("made"), "預設模式不可執行 touch");
        let last = stub.request(3);
        let blocks = last["messages"].as_array().unwrap().iter().filter_map(|m| m["content"].as_array()).flatten();
        let results: Vec<String> = blocks.filter(|b| b["type"] == "tool_result").map(|b| b["content"].to_string()).collect();
        assert_eq!(results.len(), 2, "{last:#}");
        (count(&last, "F-RULE"), results.join("\n").replace(&sb.path("").display().to_string(), "ROOT/"))
    };
    let (with, without) = (two_files(), two_files());
    std::fs::remove_dir_all(without.path("proj/.claude/rules")).unwrap();
    let (with, without) = (results(&with), results(&without));
    assert_eq!((with.0, without.0), (1, 0), "規則只在其中一邊");
    assert_eq!(with.1, without.1);
}
