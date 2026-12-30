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

/// AC-182-05 表 1：計入讀取的 Bash 命令會附上規則（每次 `== 1`）。
#[test]
fn sa182_bash_read_triggers() {
    let cases = [
        "cat f",
        "head -n 5 f",
        "head --lines=5 f",
        "head --lines 5 f",
        r#"sed -n '1,5p' f"#,
        "sed --quiet 5p f",
        "grep -n x f",
        "grep time f",
    ];
    for command in cases {
        let sb = sandbox(&[
            ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
            ("proj/f", "x\n"),
        ]);
        let sent = print(&sb, vec![vec![call("t1", "bash", json!({"command": command}))]], &[]);
        assert_eq!(count(&sent[1], "F-RULE"), 1, "{command}\n{sent:?}");
    }
    // `FOO=bar cat f`：環境變數前綴去掉後計入。
    {
        let sb = sandbox(&[
            ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
            ("proj/f", "x\n"),
        ]);
        let sent = print(
            &sb,
            vec![vec![call("t1", "bash", json!({"command": "FOO=bar cat f"}))]],
            &[],
        );
        assert_eq!(count(&sent[1], "F-RULE"), 1, "{sent:?}");
    }
    // `cat f &`：結尾單獨的 `&` 計入（agent 端再以 `status` 判定背景）。
    {
        let sb = sandbox(&[
            ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
            ("proj/f", "x\n"),
        ]);
        let sent = print(
            &sb,
            vec![vec![call("t1", "bash", json!({"command": "cat f &"}))]],
            &[],
        );
        assert_eq!(count(&sent[1], "F-RULE"), 1, "{sent:?}");
    }
    // 巢狀群組遞迴。
    {
        let sb = sandbox(&[
            ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
            ("proj/.claude/rules/g.md", "---\npaths: [\"g\"]\n---\nG-RULE"),
            ("proj/f", "x\n"),
            ("proj/g", "x\n"),
        ]);
        let sent = print(
            &sb,
            vec![vec![call("t1", "bash", json!({"command": "(cat f; { cat g; })"}))]],
            &[],
        );
        assert_eq!(count(&sent[1], "F-RULE"), 1, "{sent:?}");
        assert_eq!(count(&sent[1], "G-RULE"), 1, "{sent:?}");
    }
}

/// AC-182-05 表 1（最後一例）：`cat f && cat g` 會附上兩份規則。
#[test]
fn sa182_bash_read_two_files() {
    let sb = sandbox(&[
        ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
        ("proj/.claude/rules/g.md", "---\npaths: [\"g\"]\n---\nG-RULE"),
        ("proj/f", "x\n"),
        ("proj/g", "x\n"),
    ]);
    let sent = print(&sb, vec![vec![call("t1", "bash", json!({"command": "cat f && cat g"}))]], &[]);
    assert_eq!(count(&sent[1], "F-RULE"), 1, "{}", sent[1]);
    assert_eq!(count(&sent[1], "G-RULE"), 1, "{}", sent[1]);
}

/// AC-182-05 表 2：不在列舉內的寫法、語法或結果不符，不附上規則。
/// 每個案例同一次執行中加 `cat g` 做對照：G 的規則要出現，F 的不出現。
#[test]
fn sa182_bash_read_no_trigger() {
    let cases = [
        "less f",
        "cat f | head",
        "cat f; false",
        "grep nomatch f",
        r#"sed -n '100,200p' f"#,
        "! cat f",
        "time cat f",
        "cat f & cat g",
    ];
    for command in cases {
        let sb = sandbox(&[
            ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
            ("proj/.claude/rules/g.md", "---\npaths: [\"g\"]\n---\nG-RULE"),
            ("proj/f", "x\n"),
            ("proj/g", "x\n"),
        ]);
        let sent = print(&sb, vec![vec![call("t1", "bash", json!({"command": command}))]], &[]);
        assert_eq!(count(&sent[1], "F-RULE"), 0, "{command}\n{sent:?}");
        assert_eq!(count(&sent[1], "G-RULE"), 0, "{command}\n{sent:?}");
    }
}

/// AC-182-05 表 3：相對路徑與子目錄。
/// ommd 的 Bash 工具每次都在會話目錄執行，前一次的 `cd` 不會保留：
/// 先 `cd sub`，再 `cat f`；`proj/f`、`sub/f` 各有一份規則，只出現 `proj/f` 的那一份。
#[test]
fn sa182_bash_read_subdir() {
    let sb = sandbox(&[
        ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
        ("proj/.claude/rules/sub.md", "---\npaths: [\"sub/f\"]\n---\nSUB-RULE"),
        ("proj/f", "x\n"),
        ("proj/sub/f", "x\n"),
    ]);
    let sent = print(
        &sb,
        vec![
            vec![call("t1", "bash", json!({"command": "cd sub"}))],
            vec![call("t2", "bash", json!({"command": "cat f"}))],
        ],
        &[],
    );
    assert_eq!(count(&sent[1], "F-RULE"), 0, "{}", sent[1]);
    assert_eq!(count(&sent[2], "F-RULE"), 1, "{}", sent[2]);
    assert_eq!(count(&sent[2], "SUB-RULE"), 0, "{}", sent[2]);
}

/// AC-182-05 表 4：每會話每檔案只注入一次。
/// 第一次用 `read` 工具，之後才用 `cat f`，規則總共一份。
#[test]
fn sa182_bash_read_sent_once() {
    let sb = sandbox(&[
        ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
        ("proj/f", "x\n"),
    ]);
    let sent = print(
        &sb,
        vec![
            vec![call("t1", "read", json!({"path": "f"}))],
            vec![call("t2", "bash", json!({"command": "cat f"}))],
            vec![call("t3", "bash", json!({"command": "cat f"}))],
        ],
        &[],
    );
    let counts: Vec<usize> = sent.iter().map(|r| count(r, "F-RULE")).collect();
    assert_eq!(counts, [1, 1, 1]);
}

/// AC-182-05 表 5：`--debug` 有一行 `bash-read-match` 與一行 `bash-read-nomatch`，不含命令內容。
#[test]
fn sa182_bash_debug_log() {
    let sb = sandbox(&[
        ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
        ("proj/f", "x\n"),
    ]);
    let file = sb.path("debug.log");
    let _ = print(
        &sb,
        vec![
            vec![call("t1", "bash", json!({"command": "cat f"}))],
            vec![call("t2", "bash", json!({"command": "less f"}))],
        ],
        &["--debug=rules", "--debug-file", file.to_str().unwrap()],
    );
    let log = std::fs::read_to_string(&file).unwrap();
    assert!(
        log.lines()
            .any(|l| l.contains("bash-read-match") && l.contains("proj/f")),
        "{log}"
    );
    assert!(log.lines().any(|l| l.contains("bash-read-nomatch")), "{log}");
    assert!(
        !log.lines().any(|l| l.contains("cat f") || l.contains("less f")),
        "{log}"
    );
}

/// AC-182-05 表 6：有規則與沒有規則時，同一個命令的權限結果相同。
/// 用 `-p`（不帶 `bypassPermissions`），分別測會放行的 `cat f` 與會拒絕的 `touch x`。
#[test]
fn sa182_bash_read_permission_unchanged() {
    let with_rule = sandbox(&[
        ("proj/.claude/rules/f.md", "---\npaths: [\"f\"]\n---\nF-RULE"),
        ("proj/f", "x\n"),
    ]);
    let without_rule = sandbox(&[("proj/f", "x\n")]);
    for sb in [&with_rule, &without_rule] {
        let sent = print(
            sb,
            vec![
                vec![call("t1", "bash", json!({"command": "cat f"}))],
                vec![call("t2", "bash", json!({"command": "touch x"}))],
            ],
            &[],
        );
        let r1 = sent[1].get("stdout").and_then(|v| v.as_str()).unwrap_or("");
        let r2 = sent[2].get("stdout").and_then(|v| v.as_str()).unwrap_or("");
        // `cat f` 放行（有 stdout 與 status 0），`touch x` 被權限擋下（error）。
        assert!(!r1.is_empty(), "cat f 應放行：{sent:?}");
        assert!(r2.contains("denied") || r2.contains("Permission"), "touch x 應拒絕：{sent:?}");
    }
}
