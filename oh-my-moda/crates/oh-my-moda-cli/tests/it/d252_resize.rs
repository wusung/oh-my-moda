//! D-252（REQ-207 FR-207-14、REQ-315 AC-315-12）：終端縮放後，底部區在 1 秒內完整恢復。
//!
//! 四個時段（回合中、詢問中、回合剛結束、閒置中）各測「縮到放不下再放大」與「一直放得下、只改大小」。
//! 在 PTY 上執行真正的 ommd，以模擬終端判定畫面，不依賴 tmux。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d214_support::Term;
use crate::d217_support::stub::bash;
use crate::d217_support::{Sandbox, ASK};
use crate::d252_support::*;
use std::time::Duration;
use crate::d217_support;
use crate::d252_support;
use crate::d214_support;

/// 縮到放不下（欄或列）再放大，以及一直放得下、只改大小。最後都比開始時大或一樣大。
const PATHS: [&[(u16, u16)]; 5] = [
    &[(80, 9), (100, 30)],
    &[(15, 30), (120, 40)],
    &[(70, 24), (120, 36)],
    &[(100, 20)],
    &[(130, 30)],
];

fn gated(n: usize) -> Vec<Reply> {
    (0..n).map(|i| Reply::Stream(vec![Step::Gate, Step::Text(format!("ANS-{i}"))])).collect()
}

/// 依序改變大小；放不下時等底部區移除，放得下時等它完整恢復。
fn walk(term: &mut Term, path: &[(u16, u16)], want: &Want) {
    for size in path {
        if fits(*size) {
            resize(term, *size);
            recovers(term, *size, want);
        } else {
            shrink(term, *size);
        }
    }
}

/// 回合中：不必等回合結束就恢復，草稿與排隊訊息都在，之後照常送出。
#[test]
fn during_a_turn() {
    each(PATHS, |path| {
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(gated(2));
        let mut term = Term::start(&sb, port, SIZE, &[]);
        submit(&mut term, "go");
        term.wait("進度列", |s| !d214_support::idle(s));
        term.send("q1\r");
        recovers(&term, SIZE, &Want { queue: &["❯ q1"], input: HINT, busy: true });
        term.send("dr草稿");
        let want = Want { queue: &["❯ q1"], input: "dr草稿", busy: true };
        recovers(&term, SIZE, &want);
        walk(&mut term, path, &want);
        stub.release();
        term.wait("第一則回覆", |s| s.all().iter().any(|l| l == "● ANS-0"));
        stub.release();
        term.wait_done(2);
        recovers(&term, *path.last().unwrap(), &Want::idle("dr草稿"));
        assert_eq!(sent(&stub), ["go", "q1"]);
        assert_no_residue(&term);
    });
}

/// 回合中縮到放不下之後打的字：放大後草稿只在輸入列出現一次，完整的行各自排入。
#[test]
fn typing_while_too_small() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(gated(2));
    let mut term = Term::start(&sb, port, SIZE, &[]);
    submit(&mut term, "go");
    term.wait("進度列", |s| !d214_support::idle(s));
    term.send("x");
    recovers(&term, SIZE, &Want { queue: &[], input: "x", busy: true });
    shrink(&mut term, (80, 9));
    term.wait("改由終端回顯的草稿", |s| s.lines()[s.cursor().0] == "x");
    std::thread::sleep(Duration::from_millis(200)); // 下一個監看週期才開啟回顯
    for line in ["a1\r", "b1\r", "dr"] {
        term.send(line);
        let echoed = if line == "a1\r" { "xa1" } else { line.trim_end() };
        term.wait(echoed, |s| s.lines().iter().any(|l| l == echoed));
    }
    resize(&mut term, (100, 30));
    let want = Want { queue: &["❯ xa1", "❯ b1"], input: "dr", busy: true };
    recovers(&term, (100, 30), &want);
    assert!(!term.screen().all().iter().any(|l| l == "dr"), "回顯的草稿已收回");
    stub.release();
    stub.release();
    term.wait_done(2);
    recovers(&term, (100, 30), &Want::idle("dr"));
    assert_eq!(sent(&stub), ["go", "xa1", "b1"]);
}

/// 回合開始時終端就放不下：放大後同樣恢復，回覆只印一次。
#[test]
fn a_turn_that_started_too_small() {
    let sb = Sandbox::new();
    let steps = vec![Step::Gate, Step::Text("前半".into()), Step::Gate, Step::Text("後半".into())];
    for grow_mid_reply in [false, true] {
        let (stub, port) = Stub::start(vec![Reply::Stream(steps.clone())]);
        let mut term = Term::start(&sb, port, (80, 9), &[]);
        term.send("go\r");
        term.wait("動畫", |s| s.lines().iter().any(|l| l.contains("Thinking")));
        if grow_mid_reply {
            stub.release();
            std::thread::sleep(Duration::from_millis(300)); // 逐行模式不顯示收到一半的文字，沒有畫面可等
        }
        resize(&mut term, (100, 30));
        term.wait_bar_only((100, 30), &Want { queue: &[], input: "", busy: true });
        term.wait("動畫已移到進度列", |s| !s.lines().iter().any(|l| l.contains("Thinking")));
        stub.release();
        stub.release();
        term.wait_done(1);
        let all = d214_support::flat(&term.screen().all());
        assert_eq!((all.matches("前半").count(), all.matches("●前半後半").count()), (1, 1), "{all}");
    }
}

/// 詢問中、輸入列有草稿。一直放得下時選單與草稿都恢復；縮到放不下時改用文字詢問（FR-316-27），
/// 放大後詢問與打到一半的答案留在原處。草稿不會變成答案。
#[test]
fn while_asking() {
    each(PATHS, |path| {
        let sb = Sandbox::new();
        let tool = Reply::Stream(vec![Step::Gate, Step::Tool(bash("t1", "touch made"))]);
        let (stub, port) = Stub::start(vec![tool, gated(1).remove(0)]);
        let mut term = Term::start(&sb, port, SIZE, &[]);
        submit(&mut term, "go");
        term.wait("進度列", |s| !d214_support::idle(s));
        term.send("dr");
        recovers(&term, SIZE, &Want { queue: &[], input: "dr", busy: true });
        stub.release();
        menu_recovers(&term, SIZE, "dr");
        let asked = |s: &d214_support::screen::Screen, tail: &str| s.lines().iter().any(|l| *l == format!("{ASK}{tail}").trim_end());
        let mut in_text = false;
        for size in path {
            if !fits(*size) {
                shrink(&mut term, *size);
                term.wait("文字詢問", |s| d214_support::flat(&s.all()).contains(&ASK.replace(' ', "")));
                term.send("y");
                in_text = true;
                continue;
            }
            resize(&mut term, *size);
            if in_text {
                recovers(&term, *size, &Want { queue: &[], input: "dr", busy: true });
                assert!(asked(&term.screen(), "y"), "{}", dump(&term));
            } else {
                menu_recovers(&term, *size, "dr");
            }
        }
        std::thread::sleep(Duration::from_millis(300));
        assert!(!sb.ran("made"));
        if in_text {
            term.send("\r");
        } else {
            term.send("\x7f\x7f"); // 清空草稿
            // 冷卻自程式真正清空草稿時起算（stdin_gate/menu.rs COOLDOWN 500 ms）；看到輸入列已空，清空必已發生，
            // 之後再等 500 ms 才能保證冷卻已過。不依賴送出後的固定時間。
            term.wait("草稿已清空", |s| s.lines().iter().any(|l| l == "❯"));
            std::thread::sleep(Duration::from_millis(500));
            assert!(!sb.ran("made"));
            term.send("1");
        }
        stub.release();
        term.wait_done(1);
        assert!(sb.ran("made"));
        recovers(&term, *path.last().unwrap(), &Want::idle(if in_text { "dr" } else { "" }));
        assert_no_residue(&term);
    });
}

/// 回合剛結束、提示框出現前後：以不同的間隔縮放。不含縮到 15 欄：100 ms 內大幅縮窄再放大時，折行會把
/// 對話區的游標推出畫面，程式無法得知底部區移到哪裡。
#[test]
fn as_the_turn_ends() {
    each([0u64, 5, 15, 40, 80, 120], |delay| {
        for path in PATHS.into_iter().filter(|path| path[0].0 >= 20) {
            let sb = Sandbox::new();
            let (stub, port) = Stub::start(gated(1));
            let mut term = Term::start(&sb, port, SIZE, &[]);
            submit(&mut term, "go");
            term.wait("進度列", |s| !d214_support::idle(s));
            term.send("dr");
            recovers(&term, SIZE, &Want { queue: &[], input: "dr", busy: true });
            stub.release();
            for size in path {
                std::thread::sleep(Duration::from_millis(delay));
                resize(&mut term, *size);
            }
            term.wait("完成列", |s| s.all().iter().any(|l| l.contains(" · done ")));
            recovers(&term, *path.last().unwrap(), &Want::idle("dr"));
        }
    });
}

/// 閒置中（未滿 3 個回合）。3 個回合之後見 `d211_idle_resize.rs`。
#[test]
fn while_idle() {
    each(PATHS, |path| {
        let sb = Sandbox::new();
        let (_stub, port) = Stub::start(Vec::new());
        let mut term = Term::start(&sb, port, SIZE, &[]);
        recovers(&term, SIZE, &Want::idle(""));
        term.send("dr草稿");
        recovers(&term, SIZE, &Want::idle("dr草稿"));
        walk(&mut term, path, &Want::idle("dr草稿"));
        assert_no_residue(&term);
    });
}

/// L5：連續快速縮放後停止。最後的大小與開始時相同，中間的變化可能全部落在兩次檢查之間。
/// 回合中不經過 15 欄，理由同 [`as_the_turn_ends`]；閒置時游標在底部區內，不受影響。
#[test]
fn a_burst_of_resizes() {
    let cases = [(false, 0u64), (false, 3), (false, 25), (true, 0), (true, 3), (true, 25)];
    each(cases, |(busy, gap)| {
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(gated(1));
        let mut term = Term::start(&sb, port, SIZE, &[]);
        recovers(&term, SIZE, &Want::idle(""));
        if busy {
            submit(&mut term, "go");
            term.wait("進度列", |s| !d214_support::idle(s));
        }
        term.send("dr");
        let want = Want { queue: &[], input: "dr", busy };
        recovers(&term, SIZE, &want);
        let narrow = if busy { (40, 24) } else { (15, 30) };
        resize(&mut term, (100, 24));
        for i in 0..20 {
            term.resize([(80, 9), (120, 40), (60, 14), narrow, (100, 12)][i % 5]);
            std::thread::sleep(Duration::from_millis(gap));
        }
        term.resize(SIZE);
        recovers(&term, SIZE, &want);
        assert_no_residue(&term);
        if busy {
            stub.release();
            term.wait_done(1);
            recovers(&term, SIZE, &Want::idle("dr"));
        }
    });
}

/// 縮小後立刻放回原來的大小：大小沒有變，但終端已刪掉游標下方的列、取消捲動區域。
#[test]
fn back_to_the_same_size_at_once() {
    for busy in [false, true] {
        let sb = Sandbox::new();
        let (_stub, port) = Stub::start(gated(1));
        let mut term = Term::start(&sb, port, SIZE, &[]);
        recovers(&term, SIZE, &Want::idle(""));
        if busy {
            submit(&mut term, "go");
            term.wait("進度列", |s| !d214_support::idle(s));
        }
        resize(&mut term, (100, 12));
        term.resize(SIZE);
        recovers(&term, SIZE, &Want { queue: &[], input: "", busy });
    }
}

/// 縮放後，背景連線失敗的 MCP 伺服器經 `terminal_output::print` 印失敗訊息：沒有殘字，每台恰好一列。
#[test]
fn output_from_another_thread_right_after_a_resize() {
    each([(120, 36), (100, 40), (100, 22), (130, 30)], |size| {
        let sb = Sandbox::new();
        let trigger = sb.path("tmp/trigger");
        let script = "while [ ! -e \"$1\" ]; do sleep 0.01; done; sleep \"$2\"; exit 1";
        let servers: serde_json::Map<String, serde_json::Value> = (0..40)
            .map(|i| {
                let delay = format!("{:.3}", f64::from(i) * 0.015);
                (format!("ev{i:02}"), serde_json::json!({"command": "sh", "args": ["-c", script, "sh", trigger, delay]}))
            })
            .collect();
        let config = serde_json::json!({"mcpServers": servers});
        let path = sb.path("mcp.json");
        std::fs::write(&path, config.to_string()).unwrap();
        let part = |i: usize| format!("第{i:02}段，慢慢輸出文字。");
        // 先有一段已確定的文字：暫時區的第一列才是文字而不是空白列，疊字看得出來。
        let first = format!("開頭段落\n\n{}", (0..12).map(part).collect::<String>());
        let (stub, port) = Stub::start(vec![Reply::Stream(vec![Step::Text(first), Step::Gate, Step::Text(part(12))])]);
        let mut term = Term::start(&sb, port, SIZE, &["--mcp-config", path.to_str().unwrap()]);
        submit(&mut term, "go");
        term.wait("第一批文字", |s| d214_support::flat(&s.lines()).contains("第11段"));
        std::fs::write(&trigger, "").unwrap();
        term.wait("第一個失敗訊息", |s| s.all().iter().any(|l| l.contains("failed to start")));
        term.resize(size); // 失敗訊息持續印出，等不到輸出的空檔
        term.wait("最後的失敗訊息", |s| {
            (0..40).all(|i| s.all().iter().any(|l| l.starts_with(&format!("ommd: MCP server 'ev{i:02}' failed to start"))))
        });
        recovers(&term, size, &Want { queue: &[], input: "", busy: true });
        stub.release();
        term.wait_done(1);
        assert_no_residue(&term);
        let all = term.screen().all();
        for i in 0..40 {
            let prefix = format!("ommd: MCP server 'ev{i:02}' failed to start");
            let count = all.iter().filter(|l| l.starts_with(&prefix)).count();
            assert_eq!(count, 1, "ev{i:02} 應恰有一列失敗訊息：{prefix}\n{}", dump(&term));
        }
        for i in 0..13 {
            assert_eq!(d214_support::flat(&all).matches(&format!("第{i:02}段")).count(), 1, "第{i:02}段\n{}", dump(&term));
        }
    });
}
