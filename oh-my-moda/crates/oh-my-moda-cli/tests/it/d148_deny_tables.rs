//! D-148／REQ-298 AC-298-01～06：PM 實測兩張表的每一格。
#![cfg(unix)]

use crate::d148_support::*;
use serde_json::json;
use crate::d148_support;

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

/// AC-298-02（表二第 1 列）：deny `Edit(路徑)` 也擋 Write。
#[test]
fn ac_298_02_edit_rule_blocks_every_writer() {
    let mut leaked = Vec::new();
    let calls = SEVEN.iter().map(|p| write(p)).chain(THREE.iter().map(|p| edit(p)));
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

/// AC-298-06（表二第 5 列）：`fs(路徑)` 不生效但有警告，建議的寫法擋得住。
/// `fs` 工具已移除（D-182），AC-298-04、05 與本條的 `fs` 呼叫改由 `d182_remove_fs_tool.rs` 驗證。
#[test]
fn ac_298_06_fs_path_rule_warns_and_suggestion_works() {
    let env = Env::new();
    let calls = [read("secret.txt")];
    let run = env.deny(&["fs(*secret.txt)"], &calls);
    assert_eq!(run.warnings("fs(*secret.txt)"), 1, "{}", run.stderr);
    assert!(run.stderr.contains("Read(*secret.txt)") && run.stderr.contains(&env.settings_file()), "{}", run.stderr);
    assert!(!run.results[0].1, "不換算成其他工具的規則：{:?}", run.results);
    assert!(env.deny(&["Read(*secret.txt)"], &calls).denied(0));
}
