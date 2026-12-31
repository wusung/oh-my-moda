//! D-198（REQ-308）：核准詢問、貼上、版面、縮放、上限與時間點重疊。
//!
//! 主要流程在 `d198_queue.rs`。
#![cfg(unix)]

use crate::d198_support::*;

/// D-199：排隊訊息在工作中送出時的說明前綴（FR-308-10）。
const NOTE: &str = "（以下是使用者在工作中送來的新訊息，請在繼續時處理）";
use std::time::Duration;
use crate::d198_support;

const SIZE: (u16, u16) = (100, 30);
/// 選單的第一個選項；有草稿時沒有游標。
const ASK: &str = " 1. Yes";

fn asking(rows: &[String]) -> bool {
    rows.iter().any(|l| l.contains(ASK))
}

fn ran(screen: &Screen) -> bool {
    screen.home.path().join("work/ran").exists()
}

/// AC-308-07：先排入的 `y` 不是答案、留在佇列；詢問看得到；之後的 `y` 才核准。
#[test]
fn ac07_queued_yes_never_answers() {
    let stub = Stub::start(vec![bash("t1", "touch ran")]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.go(&stub);
    screen.enqueue("y", &["❯ y"]);
    screen.typed("dr");
    screen.wait_input("dr");
    stub.release(1);
    let rows = screen.wait("詢問", asking);
    std::thread::sleep(Duration::from_millis(300));
    assert!(!ran(&screen) && asking(&screen.rows()), "仍在等待");
    let at = |row: &str| rows.iter().rposition(|l| l.trim_end() == row).unwrap_or_else(|| panic!("{row}\n{}", rows.join("\n")));
    assert!(at("❯ y") < at(" Do you want to proceed?"), "排隊區在選單之上：\n{}", rows.join("\n"));
    println!("--- 等待核准時有排隊 ---\n{}", screen.rows().join("\n"));
    // 有草稿時按鍵屬於草稿；清空後才回答。
    screen.key("C-u");
    screen.wait("可以回答", |r| r.iter().any(|l| l.contains("❯ 1. Yes")));
    std::thread::sleep(Duration::from_millis(600));
    screen.key("1");
    // D-199：排隊的 y 在工具結束後隨結果送出（同一回合），不回答詢問。
    let second = stub.request(2, &screen);
    assert!(ran(&screen), "詢問後的 1 才核准");
    assert_eq!(last_user(&second), [format!("{NOTE}\ny")]);
    screen.wait_queue(&[]);
    stub.release(2);
    screen.wait_idle("");
}

/// FR-308-07：小終端上排隊很多則時，詢問仍看得到。
#[test]
fn prompt_is_visible_on_a_small_screen() {
    let stub = Stub::start(vec![bash("t1", "touch ran")]);
    let Some(screen) = Screen::start(&stub, (80, 14), "") else { return };
    screen.go(&stub);
    for i in 0..6 {
        screen.typed(&format!("item{i}"));
        screen.wait_input(&format!("item{i}"));
        screen.key("Enter");
        screen.wait_input(HINT);
    }
    stub.release(1);
    screen.wait("詢問", asking);
    std::thread::sleep(Duration::from_millis(300));
    screen.key("C-d"); // 只拒絕這一次
    // D-199：六則排隊訊息隨拒絕結果送出，各為獨立文字區塊。
    let sent = last_user(&stub.request(2, &screen));
    assert_eq!(sent, (0..6).map(|i| format!("{NOTE}\nitem{i}")).collect::<Vec<_>>());
    assert!(!ran(&screen));
}

/// AC-308-08：貼上的換行不排入；按 Enter 成為一則，送出完整內容。
#[test]
fn ac08_paste_is_one_item() {
    let stub = Stub::start(vec![]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.go(&stub);
    screen.typed("see ");
    screen.paste("p1\np2\np3\np4\np5");
    let rows = screen.wait_input("see [Pasted text #1 +5 lines]");
    assert!(Bar::parse(&rows).unwrap().queue.is_empty());
    screen.key("Enter");
    screen.wait_queue(&["❯ see [Pasted text #1 +5 lines]"]);
    stub.release(2);
    assert_eq!(last_user(&stub.request(2, &screen)), ["see p1\np2\np3\np4\np5"]);
    screen.wait_idle("");
    assert_lines(&screen.history(), "❯ see [Pasted text #1 +5 lines]", 1);
}

/// D-199（FR-201-04）：工作中送出的長貼上，模型收到全文，對話區只顯示佔位符；編號與回合結束後的貼上連續。
#[test]
fn long_paste_sent_mid_turn_is_folded_on_screen() {
    let stub = Stub::start(vec![bash("t1", "echo tool-done")]);
    let Some(screen) = Screen::start(&stub, SIZE, "--allowedTools \"Bash(echo *)\"") else { return };
    screen.go(&stub);
    screen.typed("see ");
    screen.paste("p1\np2\np3\np4\np5");
    screen.wait_input("see [Pasted text #1 +5 lines]");
    screen.key("Enter");
    screen.wait_queue(&["❯ see [Pasted text #1 +5 lines]"]);
    stub.release(1);
    assert_eq!(last_user(&stub.request(2, &screen)), [format!("{NOTE}\nsee p1\np2\np3\np4\np5")]);
    screen.wait_queue(&[]);
    screen.paste("q1\nq2\nq3\nq4");
    screen.key("Enter");
    screen.wait_queue(&["❯ [Pasted text #2 +4 lines]"]);
    stub.release(3);
    assert_eq!(last_user(&stub.request(3, &screen)), ["q1\nq2\nq3\nq4"]);
    screen.wait_idle("");
    let history = screen.history();
    assert_lines(&history, "❯ see [Pasted text #1 +5 lines]", 1);
    assert_lines(&history, "❯ [Pasted text #2 +4 lines]", 1);
}

/// AC-308-06（D-199）：工具執行中依序排入 `/clear`、`after` → `after` 不隨工具結果送出，由新會話處理。
#[test]
fn message_after_clear_waits_for_the_new_session() {
    let stub = Stub::start(vec![bash("t1", "echo tool-done")]);
    let Some(screen) = Screen::start(&stub, SIZE, "--allowedTools \"Bash(echo *)\"") else { return };
    screen.go(&stub);
    screen.enqueue("before", &["❯ before"]);
    screen.enqueue("/clear", &["❯ before", "❯ /clear"]);
    screen.enqueue("after", &["❯ before", "❯ /clear", "❯ after"]);
    stub.release(1);
    assert_eq!(last_user(&stub.request(2, &screen)), [format!("{NOTE}\nbefore")]);
    screen.wait_queue(&["❯ /clear", "❯ after"]);
    stub.release(3);
    assert_eq!(all_user(&stub.request(3, &screen)), ["after"]);
    screen.wait_idle("");
}

/// 沒有 bracketed paste 標記的整批多行：與閒置時相同，視為一則；含 `/` 命令時逐行。
#[test]
fn unmarked_burst_is_one_item() {
    let stub = Stub::start(vec![]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.go(&stub);
    screen.tmux(&["set-buffer", "b1\nb1\nb2\n"]);
    screen.tmux(&["paste-buffer", "-r"]);
    screen.wait_queue(&["❯ b1", "  b1", "  b2"]);
    screen.tmux(&["set-buffer", "c1\n/stickers\n"]);
    screen.tmux(&["paste-buffer", "-r"]);
    screen.wait_queue(&["❯ b1", "  b1", "  b2", "❯ c1", "❯ /stickers"]);
    stub.release(2);
    assert_eq!(last_user(&stub.request(2, &screen)), ["b1\nb1\nb2", "c1"]);
    screen.wait_idle("");
}

/// AC-308-09：80×14 排入 10 則（含 300 字與中文）：底部區完整、省略數正確，縮放後重排，全部送出。
#[test]
fn ac09_many_items_on_a_short_terminal() {
    let stub = Stub::start(vec![]);
    let Some(screen) = Screen::start(&stub, (80, 14), "") else { return };
    screen.go(&stub);
    let long = "中文字".repeat(100);
    let messages: Vec<String> =
        (0..10).map(|i| if i == 4 { long.clone() } else { format!("第{i}則 item") }).collect();
    for (i, message) in messages.iter().enumerate() {
        screen.typed(message);
        let tail: String = message.chars().skip(message.chars().count() - 3).collect();
        screen.wait("輸入", |r| Bar::parse(r).is_some_and(|b| b.input.concat().ends_with(&tail)));
        screen.key("Enter");
        screen.wait_input(HINT);
        if i == 4 {
            let rows = screen.wait("長訊息", |r| Bar::parse(r).is_some_and(|b| b.queue.len() == 3));
            assert!(Bar::parse(&rows).unwrap().queue[2].ends_with('…'), "放不下的長訊息以 … 結尾：\n{}", rows.join("\n"));
        }
    }
    let expected = ["  … +8 more queued", "❯ 第8則 item", "❯ 第9則 item"];
    let rows = screen.wait_queue(&expected);
    assert_eq!((rows.len(), Bar::parse(&rows).unwrap().above.len()), (14, 4), "對話區保留 4 列");
    println!("--- 高度不足 80x14 ---\n{}", rows.join("\n"));

    screen.resize(60, 14);
    let rows = screen.wait_queue(&expected);
    assert_eq!(rows.iter().filter(|l| l.contains("第9則")).count(), 1, "沒有殘影：\n{}", rows.join("\n"));
    screen.resize(60, 32);
    let rows = screen.wait("放大後全部列出", |r| Bar::parse(r).is_some_and(|b| b.queue.len() == 9 + 11));
    let bar = Bar::parse(&rows).unwrap();
    assert_eq!((bar.queue[0].as_str(), bar.queue[19].as_str()), ("❯ 第0則 item", "❯ 第9則 item"));
    assert!(bar.queue[5].starts_with("  文字中"), "折行縮排兩格：\n{}", rows.join("\n"));

    stub.release(2);
    assert_eq!(last_user(&stub.request(2, &screen)), messages);
    screen.wait_idle("");
}

/// AC-308-10：放不下底部區時維持逐行行為，兩行都送達。
#[test]
fn ac10_small_terminal_keeps_line_mode() {
    let stub = Stub::start(vec![]);
    let Some(screen) = Screen::start(&stub, (80, 9), "") else { return };
    screen.go(&stub);
    for line in ["one", "two"] {
        screen.typed(line);
        screen.key("Enter");
        // 進度動畫會重畫同一列、蓋掉回顯，不能等回顯；間隔一個監看週期以上，兩行才不是同時到達。
        std::thread::sleep(Duration::from_millis(300));
    }
    stub.release(3);
    assert_eq!(all_user(&stub.request(3, &screen)), ["go", "one", "two"]);
}

/// FR-308-09：回合中縮到放不下：已排入的先送，之後打的行與草稿都不遺失、不重複。
#[test]
fn shrinking_below_the_threshold_keeps_everything() {
    let stub = Stub::start(vec![]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.go(&stub);
    screen.enqueue("q1", &["❯ q1"]);
    screen.typed("dr");
    screen.wait_input("dr");
    screen.resize(80, 9);
    screen.wait("底部區已移除", |r| r.len() == 9 && !r.iter().any(|l| l.contains("shift+tab")));
    screen.typed("aft"); // 縮小後到下一個監看週期才恢復回顯，不等回顯
    screen.key("Enter");
    stub.release(1);
    // 回合結束前就讀到 `draft` 時與 `q1` 一起送出，否則成為下一回合；兩種都沒有遺失或重複。
    let last = if last_user(&stub.request(2, &screen)) == ["q1"] {
        stub.release(2);
        3
    } else {
        2
    };
    assert_eq!(all_user(&stub.request(last, &screen)), ["go", "q1", "draft"]);
    screen.resize(100, 30); // 回合中放大，下一次提示框恢復底部區
    stub.release(last);
    screen.wait_idle_after_fallback("");
    assert_eq!(stub.count(), last);
}

/// FR-308-09：回合中由放不下放大到放得下。
#[test]
fn growing_above_the_threshold_keeps_everything() {
    let stub = Stub::start(vec![]);
    let Some(screen) = Screen::start(&stub, (80, 9), "") else { return };
    screen.go(&stub);
    // 逐行模式的進度動畫會重畫同一列、蓋掉回顯，因此不等回顯；以送出的請求與最後的草稿判定。
    screen.typed("a1");
    screen.key("Enter");
    screen.resize(100, 30);
    screen.typed("b1");
    screen.key("Enter");
    screen.typed("dr");
    stub.release(9);
    assert_eq!(last_user(&stub.request(2, &screen)), ["a1", "b1"]);
    screen.wait_idle_after_fallback("dr");
    assert_eq!(stub.count(), 2);
}

/// NFR-308-02：超過上限不排入，內容留在輸入列並提示；佇列原有內容不受影響。
#[test]
fn over_the_limit_stays_in_the_input_row() {
    let stub = Stub::start(vec![]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.go(&stub);
    let big = "0123456789\n".repeat(3600); // 約 39 KB，兩份超過 64 KB
    // NFR-201-03：每次貼上各自唯一編號，同內容的第二次貼上是 #2（不共用 #1）。
    let folded = "[Pasted text #1 +3600 lines]";
    let folded2 = "[Pasted text #2 +3600 lines]";
    screen.paste(&big);
    screen.wait_input(folded);
    screen.key("Enter");
    screen.wait_queue(&[&format!("❯ {folded}")]);
    screen.paste(&big);
    screen.wait_input(folded2);
    screen.key("Enter");
    let rows = screen.wait("提示", |r| r.iter().any(|l| l.contains("Message queue is full")));
    let bar = Bar::parse(&rows).unwrap();
    assert_eq!((bar.queue, bar.input), (vec![format!("❯ {folded}")], vec![folded2.to_string()]));
    screen.key("BSpace");
    screen.wait_input(HINT);
    assert!(!screen.rows().iter().any(|l| l.contains("Message queue is full")), "繼續輸入後提示消失");
    stub.release(2);
    assert_eq!(last_user(&stub.request(2, &screen)), [big.trim_end()]);
    screen.wait_idle("");
}

/// J2：Enter 與回合結束同時發生：每則恰好送出一次、順序不變。
#[test]
fn enter_racing_the_end_of_a_turn() {
    let stub = Stub::start(vec![]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.go(&stub);
    let mut expected = vec!["go".to_string()];
    for i in 0..15u64 {
        let message = format!("race{i}");
        let busy_at = stub.count();
        screen.typed(&message);
        screen.wait_input(&message);
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(i * 3 % 20));
                stub.release(busy_at);
            });
            screen.key("Enter");
        });
        expected.push(message);
        stub.request(busy_at + 1, &screen);
        screen.wait("輸入列已清空", |r| Bar::parse(r).is_some_and(|b| b.queue.is_empty() && b.input == [""]));
    }
    stub.release(usize::MAX);
    screen.wait_idle("");
    assert_eq!(all_user(&stub.request(stub.count(), &screen)), expected);
}

/// J2：Enter 與核准詢問同時出現：訊息不得核准命令；沒有被當成無效答案的話，恰好送出一次。
#[test]
fn enter_racing_a_prompt() {
    for i in 0..6u64 {
        let stub = Stub::start(vec![bash("t1", "touch ran")]);
        let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
        screen.go(&stub);
        screen.typed("racing");
        screen.wait_input("racing");
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(i * 7 % 30));
                stub.release(1);
            });
            screen.key("Enter");
        });
        screen.wait("詢問", asking);
        std::thread::sleep(Duration::from_millis(200));
        assert!(!ran(&screen));
        // 詢問先出現時，Enter 把草稿排入佇列；兩種順序輸入列都已清空，隔半秒後才接受回答。
        std::thread::sleep(Duration::from_millis(500));
        screen.key("C-d");
        stub.request(2, &screen);
        stub.release(9);
        let rows = screen.wait("回合結束", |r| Bar::parse(r).is_some_and(|b| !b.busy() && b.queue.is_empty()));
        if Bar::parse(&rows).unwrap().input == ["racing"] {
            screen.key("Enter");
        }
        screen.wait_idle("");
        // 草稿可能在 `wait_idle` 返回後才開始新回合（回顯已出現、請求尚未送出）：等到有請求含 racing 才讀取。
        let delivered = |n: usize| (1..=n).any(|k| all_user(&stub.request(k, &screen)).iter().any(|t| t.ends_with("racing")));
        let start = std::time::Instant::now();
        while !delivered(stub.count()) {
            assert!(start.elapsed() < WAIT, "racing 未送出；請求數 {}", stub.count());
            std::thread::sleep(Duration::from_millis(10));
        }
        let sent = all_user(&stub.request(stub.count(), &screen));
        // 與提示同時到達的 Enter 屬啟動前的單獨回合（alone），仍於回合結束送出，不走工作中送達。
        assert_eq!(sent.iter().filter(|t| *t == "racing" || t.ends_with("\nracing")).count(), 1, "{sent:?}");
        assert!(!ran(&screen));
    }
}

/// J2：Enter 與縮放跨過門檻同時發生。
#[test]
fn enter_racing_a_resize() {
    for i in 0..6u64 {
        let stub = Stub::start(vec![]);
        let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
        screen.go(&stub);
        screen.typed("racing");
        screen.wait_input("racing");
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(i * 7 % 30));
                screen.resize(80, 9);
            });
            screen.key("Enter");
        });
        screen.wait("縮小", |r| r.len() == 9 && !r.iter().any(|l| l.contains("shift+tab")));
        stub.release(9);
        stub.request(2, &screen);
        screen.resize(100, 30);
        screen.wait_idle_after_fallback("");
        assert_eq!(all_user(&stub.request(stub.count(), &screen)), ["go", "racing"]);
    }
}

/// J3：一起送出的訊息在會話紀錄中各為一則；`--resume` 後的歷史與順序相同。
#[test]
fn resume_keeps_separate_messages() {
    let stub = Stub::start(vec![]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.go(&stub);
    screen.enqueue("m1", &["❯ m1"]);
    screen.enqueue("m2", &["❯ m1", "❯ m2"]);
    stub.release(2);
    let before = stub.request(2, &screen)["messages"].clone();
    screen.wait_idle("");
    let home = screen.home.clone();
    drop(screen);
    let sessions = std::fs::read_dir(home.path().join("sessions")).unwrap().flatten();
    let name = sessions.map(|e| e.file_name().into_string().unwrap()).find(|n| n.ends_with(".messages.jsonl")).unwrap();
    let id = name.trim_end_matches(".messages.jsonl");
    let Some(screen) = Screen::start_in(home, &stub, SIZE, &format!("--resume {id}")) else { return };
    screen.typed("again");
    screen.key("Enter");
    let after = stub.request(3, &screen)["messages"].clone();
    let n = before.as_array().unwrap().len();
    assert_eq!(after.as_array().unwrap()[..n], before.as_array().unwrap()[..], "歷史相同");
    assert_eq!(last_user(&serde_json::json!({ "messages": after })), ["again"]);
}
