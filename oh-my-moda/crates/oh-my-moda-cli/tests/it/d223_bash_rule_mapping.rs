//! D-223／REQ-298 FR-298-10「規則對應」、AC-298-53：Bash 的每個目標適用 `Read(路徑)`、`Edit(路徑)` 的哪一種。
//!
//! 一律使用 127.0.0.1 stub、假 token 與暫存目錄；以磁碟結果判定，會改檔的命令只碰該目錄內的檔案。
#![cfg(unix)]

use crate::d148_support::*;
use serde_json::{json, Value};
use crate::d148_support;

const READ: &str = "Read(secret.txt)";
const EDIT: &str = "Edit(secret.txt)";

/// （命令, 受 `Read` 限制, 受 `Edit` 限制）；目標都是 `secret.txt`，每個命令執行後都會改變磁碟內容。
type Row = (&'static str, bool, bool);

const WRITE_ONLY: &[Row] = &[
    ("echo x > secret.txt", false, true),
    ("echo x >> secret.txt", false, true),
    ("echo x | tee secret.txt", false, true),
    ("rm secret.txt && touch secret.txt", false, true),
    ("rm secret.txt", false, true),
    ("cp ok.txt secret.txt", false, true),
    ("mv ok.txt secret.txt", false, true),
    ("sort -o secret.txt ok.txt", false, true),
];

const READ_AND_WRITE: &[Row] = &[
    ("cp secret.txt new.txt", true, true),
    ("mv secret.txt new.txt", true, true),
    ("sed -i s/TOP/LOW/ secret.txt", true, true),
    ("sort -r -o secret.txt secret.txt && echo x > new.txt", true, true),
];

const READ_AND_LINKS: &[Row] = &[
    ("cat secret.txt > new.txt", true, false),
    ("head -n 5 secret.txt > new.txt", true, false),
    ("cat < secret.txt > new.txt", true, false),
    ("ln secret.txt new.txt", true, false),
    ("ln -f ok.txt secret.txt", false, true),
    ("ln -s secret.txt new.txt", false, false),
];

/// 複合命令、管線、子 shell。
const COMPOUND: &[Row] = &[
    ("true; (echo x > secret.txt)", false, true),
    ("cat ok.txt | tee secret.txt", false, true),
    ("cd sub && cp ../secret.txt ../new.txt", true, true),
    ("(cd sub; cat ../secret.txt) | tee new.txt", true, false),
];

fn disk(env: &Env) -> [Option<String>; 3] {
    ["<P>/secret.txt", "<P>/new.txt", "<P>/ok.txt"].map(|p| env.get(p))
}

/// 以 bypassPermissions 執行一個命令；回傳（結果, 執行前的磁碟, 執行後的磁碟）。
fn run(rules: Value, command: &str) -> (Run, [Option<String>; 3], [Option<String>; 3]) {
    let env = Env::new();
    let before = disk(&env);
    let mut rules = rules;
    rules["defaultMode"] = json!("bypassPermissions");
    let run = env.run(rules, &[], &[("bash", json!({ "command": command }))]);
    let after = disk(&env);
    (run, before, after)
}

/// AC-298-53 與對應表的每一格；deny 與 ask 相同（`-p` 沒有人能核准，ask 即拒絕）。
fn check(rows: &[Row]) {
    for (command, read, edit) in rows {
        let (plain, before, expected) = run(json!({}), command);
        assert!(!plain.results[0].1, "對照組應成功：{command}：{:?}", plain.results[0]);
        assert_ne!(before, expected, "對照組應改變磁碟：{command}");
        for (rule, blocked) in [(READ, *read), (EDIT, *edit)] {
            for list in ["deny", "ask"] {
                let (run, _, after) = run(json!({ list: [rule] }), command);
                assert_eq!(run.denied(0), blocked, "{list} {rule}：{command}：{:?}", run.results[0]);
                assert_eq!(after, if blocked { before.clone() } else { expected.clone() }, "{list} {rule}：{command}");
            }
        }
    }
}

#[test]
fn ac_298_53_write_only_targets_obey_edit() {
    check(WRITE_ONLY);
}

#[test]
fn ac_298_53_copied_and_edited_files_obey_both() {
    check(READ_AND_WRITE);
}

#[test]
fn ac_298_53_read_sources_and_links() {
    check(READ_AND_LINKS);
}

#[test]
fn ac_298_53_compound_commands() {
    check(COMPOUND);
}

/// `touch` 只改時間，另以修改時間判定。
#[test]
fn touch_obeys_only_edit() {
    let cases = [
        (json!({}), false),
        (json!({"deny": [READ]}), false),
        (json!({"deny": [EDIT]}), true),
        (json!({"ask": [READ]}), false),
        (json!({"ask": [EDIT]}), true),
    ];
    for (rules, blocked) in cases {
        let env = Env::new();
        let time = || std::fs::metadata(env.path("<P>/secret.txt")).unwrap().modified().unwrap();
        let before = time();
        let mut permissions = rules.clone();
        permissions["defaultMode"] = json!("bypassPermissions");
        let run = env.run(permissions, &[], &[("bash", json!({"command": "touch -d 2001-01-01 secret.txt"}))]);
        assert_eq!(run.denied(0), blocked, "{rules}：{:?}", run.results[0]);
        assert_eq!(time() == before, blocked, "{rules}");
    }
}

/// 常見操作：deny `Read(.env)` 時仍可由範本建立或覆寫 `.env`，但不能讀出來。
#[test]
fn copying_a_template_over_a_read_denied_file_works() {
    for existing in [false, true] {
        let env = Env::new();
        env.put("<P>/.env.example", "KEY=example");
        if existing {
            env.put("<P>/.env", SECRET);
        }
        let calls = ["cp .env.example .env", "cat .env"].map(|c| ("bash", json!({ "command": c })));
        let run = env.deny(&["Read(.env)"], &calls);
        assert!(!run.results[0].1, "{:?}", run.results[0]);
        assert_eq!(env.get("<P>/.env").unwrap(), "KEY=example");
        assert!(run.denied(1), "{:?}", run.results[1]);
    }
}

/// 檔案工具不變：deny `Read(路徑)` 仍擋 Write、Edit。
#[test]
fn file_tools_are_still_blocked_by_read_deny() {
    let calls = [
        ("write", json!({"path": "secret.txt", "content": "x"})),
        ("edit", json!({"path": "secret.txt", "old_string": "TOP", "new_string": "LOW"})),
    ];
    let env = Env::new();
    let run = env.deny(&[READ], &calls);
    assert!(run.denied(0) && run.denied(1), "{:?}", run.results);
    assert_eq!(env.get("<P>/secret.txt").unwrap(), SECRET);
}
