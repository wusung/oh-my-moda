use super::*;
use crate::render::assistant_reply;

const SAMPLE: &str = "# 標題\n一段 **粗體** 與 `程式碼`\n第二行\n\n- 甲\n  - 乙\n1. 丙\n\n> 引用\n\n```rust\nfn x() {}\n```\n\n| a | b |\n|---|---|\n| 1 | `2` |\n\n結尾，沒有換行";

/// 分段送入，途中不時取出已確定的列；回傳寫進對話區的全部內容。
fn written(pieces: &[&str], reply: Option<&str>) -> String {
    let mut live = Live::new();
    let mut out = String::new();
    for (i, piece) in pieces.iter().enumerate() {
        live.push(piece);
        if i % 3 == 0 {
            out.push_str(&live.take_rows());
        }
    }
    let complete = reply.is_some_and(|reply| live.complete(reply));
    out + &live.close(complete)
}

fn chars(text: &str) -> Vec<&str> {
    text.split_inclusive(|_| true).collect()
}

#[test]
fn pieces_add_up_to_the_one_shot_block() {
    for text in [SAMPLE, "\n\n前面有空行", "結尾有空行\n\n\n", "一行", "\x1b[2J文字\x1b]0;t\x07"] {
        let whole = format!("\n{}\n\n", assistant_reply(text));
        assert_eq!(written(&chars(text), Some(text)), whole, "{text:?}");
        assert_eq!(written(&[text], Some(text)), whole, "{text:?}");
        assert_eq!(written(&chars(text), None), whole, "中斷時也轉成正式的列：{text:?}");
    }
}

#[test]
fn missing_tail_is_added_and_other_text_is_not_reported_as_shown() {
    let mut live = Live::new();
    live.push("前半");
    assert!(live.complete("前半與後半"));
    assert_eq!(live.close(true), format!("\n{}\n\n", assistant_reply("前半與後半")));

    let mut live = Live::new();
    live.push("甲");
    assert!(!live.complete("乙"));
}

#[test]
fn blank_reply_shows_nothing() {
    let mut live = Live::new();
    live.push(" \n\n ");
    live.refresh(Instant::now());
    assert!(live.preview.is_empty(), "{:?}", live.preview);
    assert!(!live.complete(" \n\n "));
    assert_eq!(live.close(false), "");
}

#[test]
fn preview_keeps_a_minimum_interval_and_follows_the_width() {
    let (mut live, start) = (Live::new(), Instant::now());
    live.push("**未關閉");
    live.refresh(start);
    assert_eq!(live.preview, ["", "● **未關閉"].map(|r| r.replace('●', oh_my_moda_agent::bullet_glyph())));
    live.push("**");
    live.refresh(start + REFRESH / 2);
    assert!(live.preview[1].contains("**"), "間隔內不重新排版");
    live.refresh(start + REFRESH);
    assert!(!live.preview[1].contains("**"), "{:?}", live.preview);

    live.resize(40);
    live.push(&"長".repeat(500));
    live.refresh(start + REFRESH * 2);
    assert!(live.preview[0].is_empty() && live.preview.len() > 20, "{:?}", live.preview);
    assert!(live.preview[2..].iter().all(|r| r.starts_with("  長")), "{:?}", live.preview);
}

#[test]
fn confirmed_rows_leave_the_preview_at_once() {
    let (mut live, start) = (Live::new(), Instant::now());
    live.push("第一段");
    live.refresh(start);
    live.push("\n\n第二段");
    live.refresh(start); // 間隔未到也要更新
    assert!(!live.preview.concat().contains("第一段"), "{:?}", live.preview);
    assert!(live.take_rows().contains("第一段"));
}

/// AC-168-35：started 為 false 時，暫時區內的文字應被丟棄，不應進入 rows。
#[test]
fn unstarted_text_is_not_in_rows() {
    let mut live = Live::new();
    live.push("部分文字");
    assert!(live.take_rows().is_empty());
}

/// AC-168-35：第一次 take_rows 之後，started 為 true。
#[test]
fn take_rows_sets_started() {
    let mut live = Live::new();
    live.push("第一列\n\n");
    let _first = live.take_rows();
    // 第二次 push 後的 take_rows 應不再以 \n 開頭（started 已為 true）
    live.push("第二列\n\n");
    let second = live.take_rows();
    assert!(!second.starts_with("\n●"), "started 已為 true，不應再加 bullet：{second:?}");
}
