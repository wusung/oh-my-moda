//! D-198（REQ-308 FR-308-01～09）：模型工作中按 Enter，訊息離開輸入列並列為排隊。
//!
//! 以 tmux 的畫面內容與 127.0.0.1 stub 收到的請求判定；沒有 tmux 時印出略過原因。
#![cfg(unix)]

use crate::d198_support::*;
use std::time::{Duration, Instant};
use crate::d198_support;

const SIZE: (u16, u16) = (100, 30);

/// 開啟 ommd 並送出第一則訊息 `go`（回覆尚未放行）。
macro_rules! busy {
    ($stub:expr, $size:expr, $args:expr) => {{
        let Some(screen) = Screen::start(&$stub, $size, $args) else { return };
        screen.go(&$stub);
        screen
    }};
}

/// 等到共 `n` 個請求且閒置，並確認沒有多送。
fn settled(stub: &Stub, screen: &Screen, n: usize, input: &str) -> Vec<String> {
    stub.request(n, screen);
    let rows = screen.wait_idle(input);
    std::thread::sleep(Duration::from_millis(300)); // 多送的請求也要抓到
    assert_eq!(stub.count(), n, "請求數不符：\n{}", rows.join("\n"));
    screen.wait_idle(input)
}

/// AC-308-01、02：兩則訊息列在進度列上方，草稿留在輸入列；回合結束後合成一個請求。
#[test]
fn ac01_ac02_queue_then_one_request_with_two_blocks() {
    let stub = Stub::start(vec![text("FIRST"), text("SECOND")]);
    let screen = busy!(stub, SIZE, "");
    screen.enqueue("hell world", &["❯ hell world"]);
    screen.enqueue("second msg", &["❯ hell world", "❯ second msg"]);
    screen.typed("draft");
    let rows = screen.wait_input("draft");
    let bar = Bar::parse(&rows).unwrap();
    assert_eq!(bar.queue, ["❯ hell world", "❯ second msg"]);
    assert!(bar.busy() && rows[rows.len() - 7] == QUEUED, "Queued 緊鄰進度列：\n{}", rows.join("\n"));
    println!("--- 工作中有排隊 ---\n{}", rows.join("\n"));

    stub.release(1);
    assert_eq!(last_user(&stub.request(2, &screen)), ["hell world", "second msg"]);
    screen.wait_input("draft");
    stub.release(2);
    settled(&stub, &screen, 2, "draft");
    let all = screen.history();
    for line in ["❯ go", "❯ hell world", "❯ second msg"] {
        assert_lines(&all, line, 1);
    }
    assert_lines(&all, QUEUED, 0);
}

/// NFR-308-01：按 Enter 到畫面更新。負載會拉長單次時間，取五次中最短的一次。
#[test]
fn enter_updates_the_screen_quickly() {
    let stub = Stub::start(vec![]);
    let screen = busy!(stub, SIZE, "");
    let mut best = Duration::MAX;
    for i in 0..5 {
        let message = format!("quick{i}");
        screen.typed(&message);
        screen.wait_input(&message);
        let start = Instant::now();
        screen.key("Enter");
        screen.wait("排入", |r| {
            Bar::parse(r).is_some_and(|b| b.queue.last() == Some(&format!("❯ {message}")) && b.input == [HINT])
        });
        best = best.min(start.elapsed());
    }
    println!("最短 {best:?}（含 tmux 送鍵與擷取）");
    assert!(best < Duration::from_millis(200), "{best:?}");
}

/// AC-308-03：灰色提示文字不是輸入內容。
#[test]
fn ac03_hint_is_not_input() {
    let stub = Stub::start(vec![]);
    let screen = busy!(stub, SIZE, "");
    screen.key("Enter"); // 空白輸入不排入
    screen.typed("   ");
    screen.key("Enter");
    screen.enqueue("m1", &["❯ m1"]);
    screen.wait_input(HINT);
    screen.key("Enter");
    screen.typed("a");
    let rows = screen.wait_input("a");
    assert_eq!(Bar::parse(&rows).unwrap().queue, ["❯ m1"], "空的 Enter 不得新增項目");
    screen.key("BSpace");
    screen.wait_input(HINT);
    stub.release(2);
    assert_eq!(last_user(&stub.request(2, &screen)), ["m1"]);
    settled(&stub, &screen, 2, "");
}

/// AC-308-04：↑ 取回全部訊息，排在草稿前；之後按 Enter 成為一則。
#[test]
fn ac04_up_recalls_everything() {
    let stub = Stub::start(vec![]);
    for up in ["\x1b[A", "\x1bOA"] {
        let base = stub.count();
        let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
        screen.typed("go");
        screen.key("Enter");
        stub.request(base + 1, &screen);
        screen.enqueue("m1", &["❯ m1"]);
        screen.enqueue("m2", &["❯ m1", "❯ m2"]);
        screen.typed("dr");
        screen.wait_input("dr");
        screen.typed(up);
        let rows = screen.wait("取回", |r| Bar::parse(r).is_some_and(|b| b.input == ["m1", "m2", "dr"]));
        assert!(Bar::parse(&rows).unwrap().queue.is_empty());
        stub.release(base + 1);
        screen.wait("回合結束", |r| Bar::parse(r).is_some_and(|b| !b.busy() && b.input == ["m1", "m2", "dr"]));
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(stub.count(), base + 1, "取回後不得自動送出");
        screen.key("Enter");
        assert_eq!(last_user(&stub.request(base + 2, &screen)), ["m1\nm2\ndr"]);
        stub.release(base + 2);
        settled(&stub, &screen, base + 2, "");
    }
}

/// FR-308-05：取回的內容可用 Backspace 修改、長貼上保持折疊；工作中按 Enter 再成為一則。
#[test]
fn recalled_text_is_editable_and_requeued_as_one() {
    let stub = Stub::start(vec![]);
    let screen = busy!(stub, SIZE, "");
    screen.enqueue("/stickers", &["❯ /stickers"]);
    screen.paste("p1\np2\np3\np4\np5");
    screen.wait_input("[Pasted text #1 +5 lines]");
    screen.key("Enter");
    screen.wait_queue(&["❯ /stickers", "❯ [Pasted text #1 +5 lines]"]);
    screen.key("Up");
    screen.wait("取回", |r| Bar::parse(r).is_some_and(|b| b.input == ["/stickers", "[Pasted text #1 +5 lines]"]));
    screen.key("BSpace");
    screen.wait("整段刪除", |r| Bar::parse(r).is_some_and(|b| b.input == ["/stickers", ""]));
    screen.key("BSpace");
    screen.wait_input("/stickers");
    screen.key("C-u");
    screen.wait_input("");
    screen.enqueue("x1", &["❯ x1"]);
    screen.enqueue("x2", &["❯ x1", "❯ x2"]);
    screen.key("Up");
    screen.wait("再取回", |r| Bar::parse(r).is_some_and(|b| b.input == ["x1", "x2"]));
    screen.key("Enter");
    screen.wait_queue(&["❯ x1", "  x2"]);
    stub.release(2);
    assert_eq!(last_user(&stub.request(2, &screen)), ["x1\nx2"]);
    settled(&stub, &screen, 2, "");
}

/// FR-308-05：`!` 命令只有在輸入列為空且沒有其他項目時才取回。
#[test]
fn bang_command_recall_exception() {
    let stub = Stub::start(vec![]);
    let screen = busy!(stub, SIZE, "");
    screen.enqueue("m1", &["❯ m1"]);
    screen.enqueue("!echo hi", &["❯ m1", "❯ !echo hi"]);
    screen.key("Up");
    screen.wait_input("m1");
    screen.wait_queue(&["❯ !echo hi"]);
    screen.key("Up"); // 輸入列有字：留在佇列
    screen.typed("x");
    screen.wait_input("m1x");
    screen.wait_queue(&["❯ !echo hi"]);
    screen.key("C-u");
    screen.wait_input(HINT);
    screen.key("Up");
    screen.wait_input("!echo hi");
}

/// AC-308-05：Esc 與 Ctrl+C 中斷目前回合後立即送出佇列；草稿保留。再按一次可中斷新的回合。
#[test]
fn ac05_interrupt_sends_the_queue() {
    for key in ["Escape", "C-c"] {
        let stub = Stub::start(vec![]);
        let screen = busy!(stub, SIZE, "");
        screen.enqueue("m1", &["❯ m1"]);
        screen.enqueue("m2", &["❯ m1", "❯ m2"]);
        screen.typed("draft");
        screen.wait_input("draft");
        screen.key(key);
        // 被中斷的 `go` 沒有回覆，與中斷說明（D-217）、後面兩則同屬一則 user 訊息。
        assert_eq!(last_user(&stub.request(2, &screen)), ["go", "[Request interrupted by user]", "m1", "m2"], "{key}");
        let rows = screen.wait_input("draft");
        assert!(Bar::parse(&rows).unwrap().queue.is_empty(), "{key}");
        assert!(rows.iter().any(|l| l.contains("Interrupted")), "{key}：\n{}", rows.join("\n"));
        screen.wait("新的回合", |r| Bar::parse(r).is_some_and(|b| b.busy()));
        screen.key(key);
        screen.wait("第二次中斷", |r| r.iter().filter(|l| l.contains("Interrupted")).count() == 2);
        settled(&stub, &screen, 2, "draft");
    }
}

/// AC-308-06（Q6）：訊息、`!`、訊息各成一個回合。
#[test]
fn ac06_bang_splits_the_batch() {
    let stub = Stub::start(vec![]);
    let screen = busy!(stub, SIZE, "");
    screen.enqueue("m1", &["❯ m1"]);
    screen.enqueue("!echo hi", &["❯ m1", "❯ !echo hi"]);
    screen.enqueue("m3", &["❯ m1", "❯ !echo hi", "❯ m3"]);
    stub.release(4);
    assert_eq!(last_user(&stub.request(2, &screen)), ["m1"]);
    assert_eq!(last_user(&stub.request(3, &screen)), ["!echo hi"]);
    assert_eq!(last_user(&stub.request(4, &screen)), ["m3"]);
    settled(&stub, &screen, 4, "");
}

/// AC-308-06（Q8）：`/clear` 之後的訊息以新會話送出。
#[test]
fn ac06_clear_then_message_starts_fresh() {
    let stub = Stub::start(vec![]);
    let screen = busy!(stub, SIZE, "");
    screen.enqueue("/clear", &["❯ /clear"]);
    screen.enqueue("after", &["❯ /clear", "❯ after"]);
    stub.release(2);
    assert_eq!(all_user(&stub.request(2, &screen)), ["after"]);
    settled(&stub, &screen, 2, "");
}

/// J4：`/exit` 之後的項目不送出，並說明還有幾則。
#[test]
fn exit_reports_unsent_items() {
    let stub = Stub::start(vec![]);
    let screen = busy!(stub, SIZE, "");
    screen.enqueue("/exit", &["❯ /exit"]);
    screen.enqueue("late one", &["❯ /exit", "❯ late one"]);
    screen.enqueue("late two", &["❯ /exit", "❯ late one", "❯ late two"]);
    stub.release(9);
    let rows = screen.wait("離開", |r| r.iter().any(|l| l == "EXITED"));
    assert_lines(&rows, "2 queued messages were not sent.", 1);
    assert_eq!(stub.count(), 1);
}

/// J4：goal 進行中排入的訊息先處理，之後才評估是否接續；只有命令時 goal 仍會接續。
#[test]
fn goal_waits_for_the_queue() {
    let stub = Stub::with_verdicts(vec![], vec!["Not yet met：還差一步", "Met：完成"]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.typed("/goal reach it");
    screen.key("Enter");
    stub.request(1, &screen);
    screen.enqueue("note", &["❯ note"]);
    stub.release(1);
    assert_eq!(last_user(&stub.request(2, &screen)), ["note"], "先送使用者的訊息");
    assert_eq!(stub.evaluations(), 0, "處理佇列之前不評估");
    screen.enqueue("/stickers", &["❯ /stickers"]);
    stub.release(2);
    let next = last_user(&stub.request(3, &screen));
    assert!(next[0].contains("目標尚未達成"), "命令處理完後接續 goal：{next:?}");
    stub.release(3);
    settled(&stub, &screen, 3, "");
    assert_eq!(stub.evaluations(), 2);
}
