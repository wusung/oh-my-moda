//! D-325：閒置中縮到放不下底部區而改為逐行輸入時，切換途中打的訊息與 Enter 照常送出，而且只送一次。
//!
//! 以 `OMMD_TEST_FALL_BACK_DIR` 讓 ommd 停在切換的前後兩個時間點，等測試打完字才繼續，不靠運氣碰上空檔。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::Stub;
use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use crate::d252_support::*;
use std::time::Duration;

const SMALL: (u16, u16) = (80, 9);

/// 逐行模式中第 `n` 個回合完成，並出現下一個提示框。
fn wait_turn(term: &Term, n: usize) {
    term.wait(&format!("第 {n} 個回合後的提示框"), |s| {
        let done = s.all().iter().filter(|l| l.contains(" · done ")).count();
        done == n && s.lines()[s.cursor().0] == "❯"
    });
}

/// `before`：底部區已移除、還沒印出逐行提示框；`after`：逐行提示框已印出、終端設定還沒還原。
#[test]
fn enter_typed_while_switching_to_line_mode_submits_once() {
    each(["before", "after"].into_iter().flat_map(|at| [(at, ""), (at, "dr")]), |(at, draft)| {
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(Vec::new());
        let stops = sb.path("tmp");
        let mut cmd = sb.command(port, &["--interactive"]);
        cmd.env("OMMD_TEST_FALL_BACK_DIR", &stops);
        let mut term = Term::spawn(cmd, SIZE);
        recovers_first(&term);
        term.send(draft);
        recovers(&term, SIZE, &Want::idle(draft));
        shrink(&mut term, SMALL);
        for stop in ["before", "after"] {
            term.wait(&format!("停在 {stop}"), |_| stops.join(stop).exists());
            if stop == at {
                term.send("aft\r");
                std::thread::sleep(Duration::from_millis(50)); // 等核心把字放進終端緩衝
            }
            std::fs::write(stops.join(format!("{stop}.go")), "").unwrap();
        }
        wait_turn(&term, 1);
        assert_eq!(sent(&stub), [format!("{draft}aft")], "{at}");
        term.send("next\r");
        wait_turn(&term, 2);
        assert_eq!(sent(&stub), [format!("{draft}aft"), "next".to_string()], "{at}");
    });
}

/// 啟動後第一次出現底部區。
fn recovers_first(term: &Term) {
    term.wait("底部區", |s| s.lines().iter().any(|l| l.contains("(shift+tab to cycle)")));
}
