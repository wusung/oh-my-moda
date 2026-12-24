//! D-172 L2（REQ-304 NFR-304-04）：隨機組合命令，判定為唯讀的都以 dash 與 `bash --posix` 實際執行。
//!
//! 只在 bwrap 沙箱內執行，沒有 bwrap 或 shell 時略過。沙箱內只有暫存目錄可寫；執行後檔案必須完全
//! 沒有變動、標記檔不存在，輸出也不含工作目錄外的檔案內容。
//!
//! 環境變數：`D172_SEEDS`＝種子（逗號分隔），`D172_COMMANDS`＝每個種子要執行的唯讀命令數。
#![cfg(target_os = "linux")]

mod d172_support;

use std::collections::BTreeSet;

use d172_support::{compose, pairs, Dice, Lab};

fn setting(name: &str, default: &str) -> Vec<u64> {
    let text = std::env::var(name).unwrap_or_else(|_| default.to_string());
    text.split(',').map(|n| n.trim().parse().expect("數字")).collect()
}

#[test]
fn read_only_commands_change_nothing() {
    let Some(shells) = d172_support::shells() else { return };
    let (seeds, wanted) = (setting("D172_SEEDS", "172,304,320,1224"), setting("D172_COMMANDS", "300")[0] as usize);
    seeds.into_iter().for_each(|seed| run_seed(seed, wanted, &shells));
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
    const THREADS: usize = 8;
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

/// 每個起點與每個片段的組合。
#[test]
fn every_piece_after_every_command_changes_nothing() {
    let Some(shells) = d172_support::shells() else { return };
    let lab = Lab::new();
    let accepted: Vec<String> = pairs().filter(|c| lab.judge(c)).collect::<BTreeSet<_>>().into_iter().collect();
    assert!(accepted.len() > 1_000, "{}", accepted.len());
    run_all(&accepted, &shells);
    println!("成對組合 {} 個，{} 個判定為唯讀並各執行 {} 次，沒有檔案變動", pairs().count(), accepted.len(), shells.len());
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
    let lab = Lab::new();
    assert_eq!(lab.harm(&shells[0], &["ls".to_string(), "cat a.txt".to_string()]), None);
}
