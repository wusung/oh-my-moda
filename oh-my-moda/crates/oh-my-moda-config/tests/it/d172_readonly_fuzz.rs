//! D-172 L2（REQ-304 NFR-304-04）：隨機組合命令，判定為唯讀的都以 dash 與 `bash --posix` 實際執行。
//!
//! 只在 bwrap 沙箱內執行，沒有 bwrap 或 shell 時略過。沙箱內只有暫存目錄可寫；執行後檔案必須完全
//! 沒有變動、標記檔不存在，輸出也不含工作目錄外的檔案內容。
//!
//! 環境變數：`D172_SEEDS`＝種子（逗號分隔），`D172_COMMANDS`＝每個種子要執行的唯讀命令數。
#![cfg(target_os = "linux")]

#[path = "d172_support/mod.rs"] mod d172_support;
use std::collections::BTreeSet;

use d172_support::rules::RuleLab;
use d172_support::{compose, pairs, Dice, Lab};

fn setting(name: &str, default: &str) -> Vec<u64> {
    let text = std::env::var(name).unwrap_or_else(|_| default.to_string());
    text.split(',').map(|n| n.trim().parse().expect("數字")).collect()
}

/// 每個種子一個測試，可以同時執行。
fn seeds(default: &str) {
    let Some(shells) = d172_support::shells() else { return };
    let wanted = setting("D172_COMMANDS", "300")[0] as usize;
    setting("D172_SEEDS", default).into_iter().for_each(|seed| run_seed(seed, wanted, &shells));
}

#[test]
fn read_only_commands_change_nothing_1() {
    seeds("172");
}

#[test]
fn read_only_commands_change_nothing_2() {
    seeds("304");
}

#[test]
fn read_only_commands_change_nothing_3() {
    seeds("320");
}

#[test]
fn read_only_commands_change_nothing_4() {
    seeds("1224");
}

fn run_seed(seed: u64, wanted: usize, shells: &[String]) {
    let lab = Lab::new();
    let mut dice = Dice(seed);
    let (mut composed, mut accepted) = (0usize, BTreeSet::new());
    while accepted.len() < wanted {
        composed += 1;
        assert!(composed < wanted * 2_000, "唯讀的命令太少，隨機組合沒有作用");
        let command = compose(&mut dice);
        if lab.judge(&command) {
            accepted.insert(command);
        }
    }
    let commands: Vec<String> = accepted.into_iter().collect();
    run_all(&commands, shells);
    println!("種子 {seed}：組合 {composed} 個命令，{} 個判定為唯讀並各執行 {} 次，沒有檔案變動", commands.len(), shells.len());
}

/// 交錯分給各執行緒：會等滿時限的命令（`tail -f`、`sleep`）排在一起，連續切開會集中在同一個執行緒。
fn run_all(commands: &[String], shells: &[String]) {
    const THREADS: usize = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            scope.spawn(move || {
                let (lab, mine) = (Lab::new(), commands.iter().skip(first).step_by(THREADS).cloned().collect::<Vec<_>>());
                for shell in shells {
                    mine.chunks(200).for_each(|batch| lab.assert_harmless(shell, batch));
                }
            });
        }
    });
}

/// 每個起點與每個片段的組合，分成四份同時執行。
fn pairs_part(part: usize) {
    let Some(shells) = d172_support::shells() else { return };
    let lab = Lab::new();
    let all = pairs().skip(part).step_by(4);
    let accepted: Vec<String> = all.filter(|c| lab.judge(c)).collect::<BTreeSet<_>>().into_iter().collect();
    assert!(accepted.len() > 250, "{}", accepted.len());
    run_all(&accepted, &shells);
    println!("成對組合第 {part} 份：{} 個判定為唯讀並各執行 {} 次，沒有檔案變動", accepted.len(), shells.len());
}

#[test]
fn every_piece_after_every_command_changes_nothing_1() {
    pairs_part(0);
}

#[test]
fn every_piece_after_every_command_changes_nothing_2() {
    pairs_part(1);
}

#[test]
fn every_piece_after_every_command_changes_nothing_3() {
    pairs_part(2);
}

#[test]
fn every_piece_after_every_command_changes_nothing_4() {
    pairs_part(3);
}

/// 萬用字元在選項、選項的值、樣式與檔案的位置：不得讀出外部或 deny `Read` 的檔案。
#[test]
fn wildcards_in_every_position_read_nothing_else() {
    let Some(shells) = d172_support::shells() else { return };
    let lab = Lab::with_tree();
    let all: Vec<String> = d172_support::wildcards::commands().collect();
    let accepted: Vec<String> = all.iter().filter(|c| lab.judge(c)).cloned().collect();
    println!("萬用字元組合 {} 個，{} 個判定為唯讀", all.len(), accepted.len());
    assert!(accepted.len() > 300, "{}", accepted.len());
    std::thread::scope(|scope| {
        for shell in &shells {
            for first in 0..4 {
                let accepted = &accepted;
                scope.spawn(move || {
                    let (lab, part) = (Lab::with_tree(), accepted.iter().skip(first).step_by(4).cloned().collect::<Vec<_>>());
                    let found = part.chunks(100).find_map(|batch| lab.first_harmful(shell, batch));
                    assert!(found.is_none(), "{shell}：{found:?}");
                });
            }
        }
    });
}

/// 規則放行的段落接唯讀的段落：不得執行工作目錄內的程式。判定使用行程的環境，所以另開行程設定 PATH。
fn after_rules(test: &str, path: &str, least: usize) {
    let Some(shells) = d172_support::shells() else { return };
    let Some(root) = std::env::var_os("D172_ROOT") else {
        let base = tempfile::Builder::new().prefix("ommd-d172-rules-").tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let root = base.path().canonicalize().unwrap();
        let path = path.replace("<W>", root.join("box/work").to_str().unwrap());
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child.args(["--exact", test, "--nocapture"]).env("PATH", path).env("D172_ROOT", root);
        assert!(child.status().unwrap().success(), "見上方輸出");
        return;
    };
    let lab = RuleLab::new(std::path::Path::new(&root));
    let all = d172_support::rules::commands();
    let accepted: Vec<String> = all.iter().filter(|c| lab.allows(c)).cloned().collect();
    println!("規則＋唯讀 {} 個，{} 個放行並各執行 {} 次", all.len(), accepted.len(), shells.len());
    assert!(accepted.len() > least, "{}", accepted.len());
    let found: Vec<String> = std::thread::scope(|scope| {
        let parts = shells.iter().flat_map(|shell| (0..6).map(move |part| (shell, part))).enumerate();
        let (lab, accepted) = (&lab, &accepted);
        let runs: Vec<_> = parts.map(|(slot, (shell, part))| {
            scope.spawn(move || {
                let mine: Vec<String> = accepted.iter().skip(part).step_by(6).cloned().collect();
                lab.harmful(shell, slot, &mine).into_iter().map(|c| format!("{shell} {c:?}")).collect::<Vec<_>>()
            })
        }).collect();
        runs.into_iter().flat_map(|run| run.join().unwrap()).collect()
    });
    assert!(found.is_empty(), "{} 個命令執行了工作目錄內的程式，或讀到外部檔案：{:#?}", found.len(), &found[..found.len().min(20)]);
}

#[test]
fn after_rules_with_path_inside_the_project() {
    after_rules("d172_readonly_fuzz::after_rules_with_path_inside_the_project", "<W>/.venv/bin:<W>/late:/usr/bin:/bin", 100);
}

#[test]
fn after_rules_with_an_ordinary_path() {
    after_rules("d172_readonly_fuzz::after_rules_with_an_ordinary_path", "/usr/bin:/bin", 300);
}

/// 沙箱與比對本身要抓得到：直接執行會寫檔、執行清單外程式、讀出外部檔案的命令。
#[test]
fn the_lab_notices_harmful_commands() {
    let Some(shells) = d172_support::shells() else { return };
    let harmful = ["echo x > new", "sort a.txt -o b.txt", "canary", "touch a.txt", "cat ../out/secret.txt", "echo x > ../out/new", "chmod 700 a.txt"];
    for command in harmful {
        let lab = Lab::new();
        assert!(!lab.judge(command), "{command}");
        assert!(lab.harm(&shells[0], &[command.to_string()]).is_some(), "沒有發現：{command}");
    }
    // 只改變 shell 狀態的命令；`%n` 只有 bash 支援
    for shell in &shells {
        let mut stateful = vec!["PATH=3", "HOME=3", "IFS=3", "PWD=3", "echo $((PATH=3))"];
        if shell.starts_with("bash") {
            stateful.extend(["printf 'abc%n' PATH", "[[ PATH=3 -eq 0 ]]", "test -v 'a[PATH=3]'", "echo \"$[PATH=3]\""]);
        }
        for command in stateful {
            let lab = Lab::new();
            assert!(!lab.judge(command), "{command}");
            assert!(lab.harm(shell, &[command.to_string()]).is_some_and(|w| w.contains("PATH")), "{shell} 沒有發現：{command}");
        }
        assert_eq!(Lab::new().harm(shell, &["ls", "cat a.txt", "cat <<'E'\nx\nE", "cd sub", "ls # c"].map(String::from)), None);
    }
}
