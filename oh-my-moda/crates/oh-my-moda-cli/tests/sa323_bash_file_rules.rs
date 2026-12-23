//! SA-323／REQ-298 階段 D（FR-298-10）：`Read(路徑)`、`Edit(路徑)` 的 deny、ask 適用 Bash 檔案指令與重新導向。
//!
//! 一律使用 127.0.0.1 stub、假 token 與暫存目錄；會改檔的命令只碰該目錄內的檔案。
#![cfg(unix)]

mod d148_support;
use d148_support::*;
use serde_json::{json, Value};

const READ_RULES: [&str; 2] = ["Read(secret.txt)", "Read(secrets/**)"];

fn bash(command: &str) -> (&'static str, Value) {
    ("bash", json!({ "command": command }))
}

/// 先確認沒有規則時每個命令都成功，再確認加上 `rules` 後全部拒絕、結果不含檔案內容。
fn blocked_reads(rules: &[&str], commands: &[&str]) {
    let calls: Vec<_> = commands.iter().map(|c| bash(c)).collect();
    Env::new().control(&calls);
    let env = Env::new();
    let run = env.deny(rules, &calls);
    for (i, command) in commands.iter().enumerate() {
        assert!(run.denied(i), "{command}: {:?}", run.results[i]);
        assert!(!run.results[i].0.contains(SECRET), "{command} 洩漏內容：{:?}", run.results[i]);
    }
}

/// 每個命令各用一組新檔案：沒有規則時會改動 `<P>/secret.txt`，加上規則後拒絕且檔案不變。
fn blocked_writes(rule: &str, commands: &[&str]) {
    for command in commands {
        let state = |env: &Env| {
            let meta = std::fs::metadata(env.path("<P>/secret.txt")).ok();
            (env.get("<P>/secret.txt"), meta.and_then(|m| m.modified().ok()))
        };
        let ctl = Env::new();
        let before = state(&ctl);
        ctl.control(&[bash(command)]);
        assert_ne!(state(&ctl), before, "對照組應改動檔案：{command}");
        let env = Env::new();
        let before = state(&env);
        let run = env.deny(&[rule], &[bash(command)]);
        assert!(run.denied(0), "{rule} {command}: {:?}", run.results[0]);
        assert_eq!(state(&env), before, "{rule} {command}");
    }
}

/// AC-298-50（C40）：每個讀取指令各一次。
#[test]
fn ac_298_50_every_reading_command_is_denied() {
    blocked_reads(
        &READ_RULES,
        &[
            "awk '{print}' secret.txt",
            "cat secret.txt",
            "cp secret.txt copy.txt",
            "cut -c1-40 secret.txt",
            "diff secret.txt secret.txt",
            "grep TOP secret.txt",
            "head -n 5 secret.txt",
            "ls secrets",
            "sed -n p secret.txt",
            "tail -n 5 secret.txt",
            "wc secret.txt",
            "cat < secret.txt",
            "timeout 5 cat secret.txt",
            "cd sub && cat ../secret.txt",
            "cat secrets/k.txt",
        ],
    );
}

/// AC-298-50：`cat` 的七種寫法；沒被擋的檔案照常可讀；拒絕訊息含規則、設定檔與檔案（NFR-298-05）。
#[test]
fn ac_298_50_seven_spellings_and_message() {
    let commands = SEVEN.map(|p| format!("cat {p}"));
    blocked_reads(&READ_RULES, &commands.each_ref().map(String::as_str));
    let env = Env::new();
    let run = env.deny(&READ_RULES, &[bash("cat ok.txt"), bash("cat ok.txt secret.txt secrets/k.txt")]);
    assert!(!run.results[0].1 && run.results[0].0.contains("TOP-OK"), "{:?}", run.results[0]);
    let text = &run.results[1].0;
    for part in ["\"Read(secret.txt)\"", &env.settings_file(), &env.fill("<P>/secret.txt")] {
        assert!(text.contains(part), "缺少 {part}：{text}");
    }
    assert!(!text.contains(&env.fill("<P>/secrets/k.txt")), "只列第一個：{text}");
}

/// AC-298-51（C42）：每個寫入指令各一次。
#[test]
fn ac_298_51_every_writing_command_is_denied() {
    blocked_writes(
        "Edit(secret.txt)",
        &[
            "echo x > secret.txt",
            "echo x >> secret.txt",
            "echo x | tee secret.txt",
            "sed -i s/TOP/LOW/ secret.txt",
            "cp ok.txt secret.txt",
            "mv ok.txt secret.txt",
            "touch secret.txt",
            "rm secret.txt",
        ],
    );
}

/// FR-298-03：deny `Read(路徑)` 也擋寫入。
#[test]
fn read_deny_also_blocks_writing() {
    blocked_writes("Read(secret.txt)", &["echo x > secret.txt", "cp ok.txt secret.txt"]);
}

/// AC-298-52：allow 規則不放行 Bash；allow `Bash(…)` 不能蓋過 deny。
#[test]
fn ac_298_52_allow_rules_do_not_widen_bash() {
    let calls = [bash("python3 x.py"), bash("touch a"), bash("cat ok.txt"), bash("echo x > b")];
    let env = Env::new();
    env.put("<P>/x.py", "print('RAN')");
    let plain = env.run(json!({}), &[], &calls);
    let run = env.run(json!({"allow": ["Read(**)", "Edit(**)"]}), &[], &calls);
    assert_eq!(run.results, plain.results);
    assert!(run.results[0].1 && run.results[1].1, "{:?}", run.results);
    assert!(env.get("<P>/a").is_none() && env.get("<P>/b").is_none());

    for mode in ["default", "acceptEdits", "plan", "dontAsk", "bypassPermissions"] {
        let rules = json!({"defaultMode": mode, "allow": ["Bash(cat *)"], "deny": ["Read(secret.txt)"]});
        let run = env.run(rules, &[], &[bash("cat secret.txt")]);
        assert!(run.denied(0) && run.results[0].0.contains("Read(secret.txt)"), "{mode}: {:?}", run.results[0]);
    }
}

/// L2：複合命令逐段判定。
#[test]
fn l2_compound_commands() {
    blocked_reads(
        &READ_RULES,
        &["true; cat secret.txt", "(cd secrets; cat k.txt)", "cat ok.txt && head secret.txt", "echo \"$(cat secret.txt)\"", "cat ok.txt \"$NONE\" secret.txt || true"],
    );
    blocked_writes("Edit(secret.txt)", &["cat ok.txt | tee secret.txt", "cd sub && echo x > ../secret.txt"]);
}

/// L2：ask 規則在 `-p` 拒絕；allow `Bash` 與 bypassPermissions 都不能略過。
#[test]
fn l2_ask_rules_need_approval() {
    for mode in ["default", "bypassPermissions"] {
        let env = Env::new();
        let rules = json!({"defaultMode": mode, "allow": ["Bash"], "ask": ["Read(secret.txt)", "Edit(ok.txt)"]});
        let run = env.run(rules, &[], &[bash("cat secret.txt"), bash("echo x > ok.txt"), bash("cat ok.txt")]);
        assert!(run.denied(0) && run.results[0].0.contains("needs approval"), "{mode}: {:?}", run.results[0]);
        assert!(run.denied(1), "{mode}: {:?}", run.results[1]);
        assert!(run.results[2].0.contains("TOP-OK"), "{mode}: {:?}", run.results[2]);
    }
}

/// L3（FR-298-07）：經符號連結的檔案與目錄。
#[test]
fn l3_symbolic_links() {
    let env = Env::new();
    env.link("secret.txt", "<P>/lnk.txt");
    env.link("<O>", "<P>/dlnk");
    let reads = [bash("cat lnk.txt"), bash("cat dlnk/secret.txt"), bash("cd dlnk && cat secret.txt")];
    let ctl = env.control(&reads);
    assert!(ctl.results.iter().all(|(t, _)| t.contains(SECRET)));
    for rules in [["Read(secret.txt)", "Read(//<O>/**)"], ["Read(//<P>/secret.txt)", "Read(dlnk/**)"]] {
        let run = env.deny(&rules, &reads);
        assert!((0..reads.len()).all(|i| run.denied(i)), "{rules:?}: {:?}", run.results);
    }
    let run = env.deny(&["Edit(secret.txt)"], &[bash("echo x > lnk.txt"), bash("cp ok.txt lnk.txt")]);
    assert!(run.denied(0) && run.denied(1), "{:?}", run.results);
    assert_eq!(env.get("<P>/secret.txt").unwrap(), SECRET);
}

/// L4：不誤擋；結果與沒有規則時相同。
#[test]
fn l4_unrelated_commands_are_unchanged() {
    let env = Env::new();
    let calls = [
        bash("cat ok.txt"),
        bash("echo secret.txt"),
        bash("grep secret.txt ok.txt || true"),
        bash("git log -- secret.txt 2>&1 | head -c 0"),
        bash("cat ok.txt 2>/dev/null > /dev/null"),
        bash("F=ok.txt; cat \"$F\""),
        bash("ls sub"),
    ];
    let plain = env.control(&calls);
    let run = env.deny(&["Read(secret.txt)", "Read(secrets/**)", "Edit(secret.txt)", "Edit(//dev/**)"], &calls);
    assert_eq!(run.results, plain.results);
}

/// C24：只寫工具名的 `Read`、`Edit` 不影響 Bash。
#[test]
fn c24_bare_rules_do_not_apply_to_bash() {
    let env = Env::new();
    let run = env.deny(&["Read", "Edit", "Write"], &[bash("cat ok.txt"), bash("echo x > n.txt")]);
    assert!(!run.results[0].1 && !run.results[1].1, "{:?}", run.results);
    assert!(run.results[0].0.contains("TOP-OK") && env.get("<P>/n.txt").is_some());
}
