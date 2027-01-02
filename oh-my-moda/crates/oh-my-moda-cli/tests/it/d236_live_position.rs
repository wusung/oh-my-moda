//! D-236（REQ-315 FR-315-07「位置」，AC-315-17）：即時顯示的回覆緊接在使用者訊息下方。
//!
//! 在 PTY 上執行真正的 ommd，以模擬終端判定每次重繪後的畫面與捲動紀錄。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d214_support::*;
use crate::d217_support::stub::bash;
use crate::d217_support::{Sandbox, CTRL_C, ESC, MENU_HINT};
use std::time::Duration;
use crate::d217_support;
use crate::d214_support;

pub(crate) fn text(t: &str) -> Step {
    Step::Text(t.to_string())
}

/// 沒有換行的長文字：第 `from` 到 `to` 段，每段 23 欄，段號不重複。
pub(crate) fn pieces(from: usize, to: usize) -> String {
    (from..to).map(|i| format!("第{i:02}段，慢慢輸出文字。")).collect()
}

/// 每一批文字送出前都等測試放行；最後再等一次才結束。
pub(crate) fn gated(parts: &[String]) -> Reply {
    Reply::Stream(parts.iter().flat_map(|p| [Step::Gate, text(p)]).chain([Step::Gate]).collect())
}

fn dump(screen: &Screen) -> String {
    screen.all().join("\n")
}

/// 回覆在畫面上的位置。
#[derive(Debug, PartialEq, Clone, Copy)]
struct Place {
    /// 回覆第一列的列號。
    first: usize,
    /// 使用者訊息與回覆第一列之間的空白列。
    above: usize,
    /// 回覆最後一列與進度列（上分隔線的上一列）之間的空白列。
    below: usize,
}

/// 最後一則使用者訊息 `asked` 之後、以 `● ` 開頭的回覆。
fn place(screen: &Screen, asked: &str) -> Place {
    let lines = screen.lines();
    let user = lines.iter().rposition(|l| l == asked).unwrap_or_else(|| panic!("沒有 {asked}\n{}", dump(screen)));
    let first = user + lines[user..].iter().position(|l| l.starts_with("● ")).unwrap_or_else(|| panic!("沒有回覆\n{}", dump(screen)));
    let progress = lines.iter().position(|l| is_divider(l)).unwrap() - 1;
    let last = (first..progress).rev().find(|i| !lines[*i].is_empty()).unwrap();
    assert!(lines[user + 1..first].iter().all(String::is_empty), "{}", dump(screen));
    Place { first, above: first - user - 1, below: progress - last - 1 }
}

/// 等游標停在輸入列。回合剛結束到提示框出現之間終端會回顯，這時送出的字會在對話區多佔一列。
fn wait_prompt(term: &Term) {
    term.wait("提示框", |s| {
        let (lines, (row, _)) = (s.lines(), s.cursor());
        lines[row].starts_with('❯') && is_divider(&lines[row - 1])
    });
}

fn submit(term: &mut Term, message: &str) {
    wait_prompt(term);
    term.send(&format!("{message}\r"));
}

/// 啟動後對話區至少有 `need` 列空白的終端高度，不小於 `rows`。啟動訊息的列數隨環境而異（例如沒有 bwrap 的警告）。
fn height_for(rows: u16, need: usize) -> u16 {
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(Vec::new());
    let term = Term::start(&sb, port, (100, rows), &[]);
    wait_prompt(&term);
    let lines = term.screen().lines();
    let progress = lines.iter().position(|l| is_divider(l)).unwrap() - 1;
    let free = lines[..progress].iter().rev().take_while(|l| l.is_empty()).count();
    rows + need.saturating_sub(free) as u16
}

fn wait_text(term: &Term, needle: &str) {
    term.wait(needle, |s| flat(&s.lines()).contains(needle));
}

/// 畫面與捲動紀錄中，第 0 到 `n` 段各出現一次而且順序正確，底部區只有一份。
fn assert_clean(term: &Term, n: usize, case: &str) {
    let screen = term.screen();
    let (lines, all) = (screen.all(), flat(&screen.all()));
    let at: Vec<usize> = (0..n)
        .map(|i| {
            let needle = format!("第{i:02}段");
            assert_eq!(all.matches(&needle).count(), 1, "{case} {needle}\n{}", dump(&screen));
            all.find(&needle).unwrap()
        })
        .collect();
    assert!(at.is_sorted(), "{case}\n{}", dump(&screen));
    assert_eq!(lines.iter().filter(|l| is_divider(l)).count(), 2, "{case}\n{}", dump(&screen));
    assert_eq!(lines.iter().filter(|l| is_mode_row(l)).count(), 1, "{case}\n{}", dump(&screen));
    assert!(!lines.iter().any(|l| l.contains('↓')), "進度列殘影 {case}\n{}", dump(&screen));
}

/// L1（AC-315-17）：兩種高度、前兩個回合，串流中三次與完成後一次，回覆都在同一列。
#[test]
fn reply_stays_below_the_user_message() {
    // 完成列也要放得下，否則完成時會自然捲動（見下一項測試）。一個回合佔訊息、回覆、完成列與各自下方的空白列，
    // 最後加上游標所在的一列：回覆 2 列時共 2 × 7 + 1 列，8 列時共 2 × 13 + 1 列。
    for (rows, ends, need) in [(30, [2, 5, 8], 15), (60, [3, 9, 30], 27)] {
        let rows = height_for(rows, need);
        let parts = [pieces(0, ends[0]), pieces(ends[0], ends[1]), pieces(ends[1], ends[2])];
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(vec![gated(&parts), gated(&parts)]);
        let mut term = Term::start(&sb, port, (100, rows), &[]);
        for (turn, asked) in ["first", "second"].iter().enumerate() {
            submit(&mut term, asked);
            let mut seen = Vec::new();
            for last in ends.map(|end| format!("第{:02}段", end - 1)) {
                stub.release();
                term.wait(&last, |s| {
                    let lines = s.lines();
                    let user = lines.iter().rposition(|l| *l == format!("❯ {asked}"));
                    user.is_some_and(|u| flat(&lines[u..]).contains(&last))
                });
                seen.push(place(&term.screen(), &format!("❯ {asked}")));
            }
            let live = dump(&term.screen());
            stub.release();
            term.wait_done(turn + 1);
            let done = place(&term.screen(), &format!("❯ {asked}"));
            for at in &seen {
                let screens = format!("串流中：\n{live}\n完成後：\n{}", dump(&term.screen()));
                let case = format!("{rows} 列，{asked}：{seen:?}，完成後 {done:?}\n{screens}");
                assert_eq!((at.above, at.first), (1, done.first), "{case}");
                assert!(at.below >= 1, "{case}");
            }
        }
    }
}

/// 先印 `n` 列的回覆，讓對話區剩下指定的空間。
fn filler(n: usize) -> Reply {
    Reply::Whole((0..n).map(|i| format!("- 填{i:02}\n")).collect())
}

/// 先填 `fill` 列，再顯示長到超過剩餘空間的回覆；回傳第一次顯示時回覆下方的空白列。
fn overflow(fill: usize) -> usize {
    let parts: Vec<String> = (0..10).map(|i| pieces(i * 4, i * 4 + 4)).collect();
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![filler(fill), gated(&parts)]);
    let mut term = Term::start(&sb, port, (100, 30), &[]);
    submit(&mut term, "first");
    term.wait_done(1);
    submit(&mut term, "second");
    let mut seen = Vec::new();
    for i in 0..parts.len() {
        stub.release();
        wait_text(&term, &format!("第{:02}段", i * 4 + 3));
        let at = place(&term.screen(), "❯ second");
        assert_eq!(at.above, 1, "{fill} {i} {at:?}\n{}", dump(&term.screen()));
        assert!(at.below >= 1, "{fill} {i} {at:?}\n{}", dump(&term.screen()));
        seen.push(at);
    }
    assert!(seen.is_sorted_by(|a, b| a.first >= b.first), "只能自然往上捲 {seen:?}");
    stub.release();
    term.wait_done(2);
    assert_clean(&term, 40, &format!("填 {fill} 列"));
    assert_eq!(place(&term.screen(), "❯ second").above, 1);
    seen[0].below
}

/// L2：對話區剩 0～3 列、已滿，回覆長到超過剩餘空間：每次重繪都緊接在使用者訊息下方，紀錄沒有重複。
#[test]
fn a_nearly_full_dialogue_scrolls_without_residue() {
    // 啟動訊息的列數隨環境而異：先量出只填 1 列時的剩餘空間，再決定各要填幾列。
    let room = overflow(1);
    assert!(room > 3, "剩餘空間只有 {room} 列，無法涵蓋剩 3 列的情況");
    // 依序剩 3、2、1、0 列與早已填滿；回覆與進度列之間固定留一列，所以後兩項也是 1。
    let rooms = [room - 2, room - 1, room, room + 1, room + 20].map(overflow);
    assert_eq!(rooms, [3, 2, 1, 1, 1], "只填 1 列時剩 {room} 列");
}

/// L3：文字 → 工具 → 文字 → 核准詢問；加上排隊訊息與多列草稿。各段都緊接在前一段內容下方。
#[test]
fn tools_prompts_queue_and_drafts_keep_the_position() {
    let sb = Sandbox::new();
    sb.settings(serde_json::json!({"permissions": {"allow": ["Bash(echo hi)"]}}));
    let (stub, port) = Stub::start(vec![
        Reply::Stream(vec![Step::Gate, text(&pieces(0, 6)), Step::Gate, Step::Tool(bash("t1", "echo hi"))]),
        Reply::Stream(vec![text(&pieces(6, 12)), Step::Gate, Step::Tool(bash("t2", "touch made"))]),
        Reply::Stream(vec![text(&pieces(12, 18)), Step::Gate]),
    ]);
    let mut term = Term::start(&sb, port, (100, 40), &[]);
    term.send("go\r");
    stub.release();
    wait_text(&term, "第05段");
    let before = place(&term.screen(), "❯ go");
    term.send("queued\r");
    term.wait("排隊訊息", |s| s.lines().iter().any(|l| l.contains("❯ queued")));
    let draft = "草稿".repeat(60);
    term.send(&draft);
    term.wait("多列草稿", |s| flat(&s.lines()).contains(&draft));
    let after = place(&term.screen(), "❯ go");
    assert_eq!((after.first, after.above), (before.first, 1), "底部區變高\n{}", dump(&term.screen()));
    // Ctrl+U 只刪一個畫面列（FR-335-03）；草稿三列。
    term.send(&"\x15".repeat(3));
    term.wait("清掉草稿", |s| !flat(&s.lines()).contains("草稿"));
    assert_eq!(place(&term.screen(), "❯ go").first, before.first);
    stub.release();
    wait_text(&term, "第11段");
    let row = |needle: &str| {
        let lines = term.screen().lines();
        lines.iter().position(|l| l.contains(needle)).unwrap_or_else(|| panic!("{needle}\n{}", lines.join("\n")))
    };
    let second = row("● 第06段");
    let tool = row("● Bash(echo hi)");
    let gap = term.screen().lines()[tool..second].to_vec();
    assert!(gap.last().unwrap().is_empty() && !gap[gap.len() - 2].is_empty(), "{gap:?}");
    stub.release();
    term.wait("核准詢問", |s| s.lines().iter().any(|l| l == MENU_HINT));
    std::thread::sleep(Duration::from_millis(300)); // 詢問期間不得再有輸出
    assert_eq!(row("● 第06段"), second, "{}", dump(&term.screen()));
    assert!(row("● Bash(touch made)") > second);
    term.send("1");
    wait_text(&term, "第17段");
    stub.release();
    // D-199：排隊訊息在第一個工具結束後隨結果送出，與後續回覆同屬一個回合。
    term.wait_done(1);
    assert_clean(&term, 18, "工具與詢問");
    assert!(sb.ran("made"));
}

/// L4：串流中按 Esc、Ctrl+C 或斷線：文字留在原來的列，下方接中斷列或錯誤列。
#[test]
fn interrupts_keep_the_text_in_place() {
    for (key, row) in [(ESC, "Interrupted · "), (CTRL_C, "Interrupted · "), ("", "ommd: ")] {
        let last = if key.is_empty() { Step::Cut } else { Step::Stall };
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(vec![Reply::Stream(vec![text(&pieces(0, 9)), Step::Gate, last])]);
        let mut term = Term::start(&sb, port, (100, 30), &[]);
        term.send("go\r");
        wait_text(&term, "第08段");
        let before = place(&term.screen(), "❯ go");
        stub.release();
        term.send(key);
        let shown = |s: &Screen| {
            let lines = s.lines();
            let user = lines.iter().position(|l| l == "❯ go")?;
            Some(user + lines[user..].iter().position(|l| l.starts_with(row))?)
        };
        term.wait(row, |s| shown(s).is_some() && idle(s));
        let after = place(&term.screen(), "❯ go");
        assert_eq!((before.above, before.first), (1, after.first), "{key:?}\n{}", dump(&term.screen()));
        assert_clean(&term, 9, &format!("{key:?}"));
    }
}

/// L4：串流中變寬、變窄、變高、變矮：回覆仍緊接在使用者訊息下方，沒有殘影。
#[test]
fn resizing_keeps_the_position() {
    for size in [(140, 30), (70, 30), (100, 45), (100, 22), (60, 24)] {
        let parts = [pieces(0, 10), pieces(10, 12), pieces(12, 30)];
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(vec![gated(&parts)]);
        let mut term = Term::start(&sb, port, (100, 30), &[]);
        term.send("go\r");
        stub.release();
        wait_text(&term, "第09段");
        term.resize(size);
        term.wait("縮放後的底部區", |s| {
            s.lines().iter().filter(|l| l.chars().count() == size.0 as usize && is_divider(l)).count() == 2
        });
        stub.release();
        wait_text(&term, "第11段");
        let at = place(&term.screen(), "❯ go");
        assert!(at.above == 1 && at.below >= 1, "{size:?} {at:?}\n{}", dump(&term.screen()));
        (0..2).for_each(|_| stub.release());
        term.wait_done(1);
        assert_clean(&term, 30, &format!("{size:?}"));
    }
}

/// L4：長段落串流中把終端縮到一半寬，折行後超過畫面高度：捲動紀錄沒有底部區的殘影，文字沒有遺失。
#[test]
fn narrowing_a_long_paragraph_leaves_no_bar_behind() {
    for rows in [24, 30, 60] {
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(vec![gated(&[pieces(0, 60)])]);
        let mut term = Term::start(&sb, port, (100, rows), &[]);
        term.send("go\r");
        stub.release();
        wait_text(&term, "第59段");
        term.resize((50, rows));
        term.wait("縮放後的底部區", |s| {
            s.lines().iter().filter(|l| l.chars().count() == 50 && is_divider(l)).count() == 2
        });
        stub.release();
        term.wait_done(1);
        let screen = term.screen();
        let lines = screen.all();
        let all = flat(&lines);
        assert_eq!(lines.iter().filter(|l| is_divider(l)).count(), 2, "{rows}\n{}", dump(&screen));
        assert_eq!(lines.iter().filter(|l| is_mode_row(l)).count(), 1, "{rows}\n{}", dump(&screen));
        assert!((0..60).all(|i| all.contains(&format!("第{i:02}段"))), "{rows}\n{}", dump(&screen));
    }
}

/// L5：寬字元與 emoji 落在折行處，每一種偏移都與完成後的列數、列號相同。
#[test]
fn wide_characters_at_the_wrap_are_counted() {
    for shift in 0..4 {
        let body = format!("{}{}", "a".repeat(shift), "寬字🙂é👍x".repeat(40));
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(vec![Reply::Stream(vec![text(&body), text("結尾"), Step::Gate])]);
        let mut term = Term::start(&sb, port, (61, 40), &[]);
        term.send("go\r");
        wait_text(&term, "結尾");
        let rows = |s: &Screen| {
            let at = place(s, "❯ go");
            let lines = s.lines();
            (at.first, at.above, lines[at.first..].iter().take_while(|l| !l.is_empty()).cloned().collect::<Vec<_>>())
        };
        let live = rows(&term.screen());
        stub.release();
        term.wait_done(1);
        assert_eq!(live, rows(&term.screen()), "{shift}\n{}", dump(&term.screen()));
        assert_eq!(live.1, 1);
    }
}

/// 串流中其他執行緒印到 stderr（`--debug` 的偵錯行）：插在暫時區之前，回覆沒有殘影或重複。
#[test]
fn concurrent_output_does_not_overlap_the_reply() {
    let parts: Vec<String> = (0..6).map(|i| pieces(i * 4, i * 4 + 4)).collect();
    let mut steps = vec![text("開頭段落\n\n")];
    steps.extend(parts.iter().flat_map(|p| [text(p), Step::Pause(250)]));
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(vec![Reply::Stream(steps)]);
    let mut term = Term::start(&sb, port, (100, 40), &["--debug"]);
    term.send("go\r");
    term.wait_done(1);
    let screen = term.screen();
    let all = screen.all();
    assert!(all.iter().any(|l| l.contains("[DEBUG]")), "{}", dump(&screen));
    for i in 0..24 {
        let needle = format!("第{i:02}段");
        assert_eq!(flat(&all).matches(&needle).count(), 1, "{needle}\n{}", dump(&screen));
    }
}
