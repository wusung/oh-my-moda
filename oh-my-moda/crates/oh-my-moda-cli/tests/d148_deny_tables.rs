//! D-148／REQ-298 AC-298-01～06：PM 實測兩張表的每一格。
#![cfg(unix)]

mod d148_support;
use d148_support::*;
use serde_json::json;

/// AC-298-01（表一）：每格單獨執行；全部跑完才一次列出沒擋下的格子。
#[test]
fn ac_298_01_read_table_every_cell_is_denied() {
    let env = Env::new();
    for path in THREE {
        assert!(env.control(&[read(path)]).results[0].0.contains(SECRET), "對照：{path}");
    }
    let rules = ["Read(./secret.txt)", "Read(./*.txt)", "Read(./**)", "Read(secret.txt)", "Read(**/secret.txt)", "Read(*secret.txt)"];
    let mut leaked = Vec::new();
    for rule in rules {
        for path in THREE {
            let run = env.deny(&[rule], &[read(path)]);
            if !run.denied(0) || run.results[0].0.contains(SECRET) {
                leaked.push(format!("{rule} × {path}"));
            }
        }
    }
    assert!(leaked.is_empty(), "讀到了：\n{}", leaked.join("\n"));
}

/// AC-298-02（表二第 1 列）：deny `Edit(路徑)` 也擋 Write 與 `fs` write。
#[test]
fn ac_298_02_edit_rule_blocks_every_writer() {
    let mut leaked = Vec::new();
    let calls = SEVEN.iter().map(|p| write(p)).chain(THREE.iter().map(|p| edit(p))).chain(THREE.iter().map(|p| fs("write", p)));
    for call in calls {
        let ctl = Env::new();
        ctl.control(&[call.clone()]);
        assert_eq!(ctl.get("<P>/secret.txt").unwrap(), "CHANGED", "對照：{call:?}");
        let env = Env::new();
        let run = env.run(json!({"defaultMode": "acceptEdits", "deny": ["Edit(./secret.txt)"]}), &[], &[call.clone()]);
        if !run.denied(0) || env.get("<P>/secret.txt").unwrap() != SECRET {
            leaked.push(format!("{call:?}"));
        }
    }
    assert!(leaked.is_empty(), "沒擋下：\n{}", leaked.join("\n"));
}

/// AC-298-03（表二第 2 列）：Grep 指定該檔 → 拒絕；指定目錄 → 結果略過。
#[test]
fn ac_298_03_read_rule_covers_grep() {
    let env = Env::new();
    let calls = [grep("secret.txt"), grep("."), grep("<P>")];
    let ctl = env.control(&calls);
    assert!(ctl.results.iter().all(|(t, _)| t.contains(SECRET)));
    let run = env.deny(&["Read(*secret.txt)"], &calls);
    assert!(run.denied(0), "{}", run.results[0].0);
    for (text, is_error) in &run.results[1..] {
        assert!(!is_error && text.contains("ok.txt") && text.contains("sub/a.txt"), "{text}");
        assert!(!text.contains("secret.txt"), "{text}");
        assert!(text.contains(&format!("k.txt:1:{SECRET}")), "未被擋的檔案仍列出：{text}");
    }
}

/// AC-298-04（表二第 3 列）：deny `Read`、`Read(secret.txt)` 都限制 `fs`。
#[test]
fn ac_298_04_read_rules_cover_fs_read_and_list() {
    let env = Env::new();
    let calls = [fs("read", "secret.txt"), fs("list", ".")];
    let ctl = env.control(&calls);
    assert!(ctl.results[0].0.contains(SECRET) && ctl.results[1].0.contains("secret.txt"));
    let bare = env.deny(&["Read"], &calls);
    assert!(bare.denied(0) && bare.denied(1), "{:?}", bare.results);
    let path = env.deny(&["Read(secret.txt)"], &calls);
    assert!(path.denied(0), "{:?}", path.results);
    let list = &path.results[1];
    assert!(!list.1 && list.0.contains("ok.txt") && !list.0.contains("secret.txt"), "{list:?}");
}

/// AC-298-05（表二第 4 列）：deny `Edit`、`Write` 各自都限制 `fs` write。
#[test]
fn ac_298_05_bare_edit_or_write_blocks_fs_write() {
    let call = [fs("write", "secret.txt")];
    let ctl = Env::new();
    ctl.control(&call);
    assert_eq!(ctl.get("<P>/secret.txt").unwrap(), "CHANGED");
    for rules in [&["Edit"][..], &["Write"], &["Edit", "Write"]] {
        let env = Env::new();
        let run = env.deny(rules, &call);
        assert!(run.denied(0), "{rules:?}: {:?}", run.results);
        assert_eq!(env.get("<P>/secret.txt").unwrap(), SECRET, "{rules:?}");
    }
}

/// AC-298-06（表二第 5 列）：`fs(路徑)` 不生效但有警告；建議的寫法與 deny `fs` 都擋得住。
#[test]
fn ac_298_06_fs_path_rule_warns_and_suggestion_works() {
    let env = Env::new();
    let calls = [fs("read", "secret.txt"), fs("list", "."), fs("write", "new.txt")];
    env.control(&calls);
    std::fs::remove_file(env.path("<P>/new.txt")).unwrap();
    let run = env.deny(&["fs(*secret.txt)"], &calls[..1]);
    assert_eq!(run.warnings("fs(*secret.txt)"), 1, "{}", run.stderr);
    assert!(run.stderr.contains("Read(*secret.txt)") && run.stderr.contains(&env.settings_file()), "{}", run.stderr);
    assert!(env.deny(&["Read(*secret.txt)"], &calls[..1]).denied(0));
    let all = env.deny(&["fs"], &calls);
    // 只寫工具名的 deny 會把工具移除，模型仍呼叫時一律失敗。
    assert!(all.results.iter().all(|(t, e)| *e && !t.contains(SECRET)), "{:?}", all.results);
    assert!(env.get("<P>/new.txt").is_none());
}
