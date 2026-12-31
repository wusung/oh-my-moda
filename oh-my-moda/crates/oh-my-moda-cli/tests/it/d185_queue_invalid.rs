//! D-185（SA-303 續做，lead 審查）：回合中排入的一批全是不合法 UTF-8 時，警告並丟棄，
//! 其後的 `/` 命令仍須自動執行（不得停在佇列等使用者再按鍵）。對照組：第一行改為合法文字。
#![cfg(unix)]

use super::d198_support::{text, Bar, Screen, Stub};

const SIZE: (u16, u16) = (100, 30);
const WARNING: &str = "ommd: input discarded: line is not valid UTF-8";

/// 回合中排入兩則：第一則為不合法位元組（`ff`）或合法文字，第二則為 `/stickers`。回合結束後不再按鍵。
fn queued_then_command(first_invalid: bool) {
    let stub = Stub::start(vec![text("first")]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.go(&stub);
    if first_invalid {
        screen.tmux(&["send-keys", "-H", "ff"]);
    } else {
        screen.typed("ok-line");
    }
    screen.key("Enter");
    screen.typed("/stickers");
    screen.key("Enter");
    screen.wait("排入兩則", |r| Bar::parse(r).is_some_and(|b| b.queue.len() == 2));

    stub.release(2);
    // 命令不在佇列、回合與命令都已處理完，才會回到閒置。
    let rows = screen.wait_idle("");
    let bar = Bar::parse(&rows).expect("閒置時底部區應可解析");
    assert!(bar.queue.is_empty(), "結束後排隊區應為空：{:?}", bar.queue);
    let history = screen.history();
    assert_eq!(history.iter().filter(|l| l.contains(WARNING)).count(), usize::from(first_invalid), "{}", history.join("\n"));
    assert_eq!(history.iter().filter(|l| l.as_str() == "❯ /stickers").count(), 1, "/stickers 應自動執行一次：\n{}", history.join("\n"));
    assert_eq!(stub.count(), if first_invalid { 1 } else { 2 }, "模型請求數");
}

#[test]
fn d185_invalid_batch_does_not_block_following_command() {
    queued_then_command(true);
}

#[test]
fn d185_control_valid_batch_then_command_runs() {
    queued_then_command(false);
}
