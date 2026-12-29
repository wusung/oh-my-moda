use super::*;

async fn frames(mut wire: &[u8]) -> Vec<Frame> {
    let mut out = Vec::new();
    loop {
        let frame = read_frame(&mut wire).await.unwrap();
        let done = frame == Frame::Disconnected;
        out.push(frame);
        if done {
            return out;
        }
    }
}

fn text(s: &str) -> Frame {
    Frame::Text(s.to_string())
}

#[tokio::test]
async fn multi_line_reply_round_trips() {
    let mut wire = Vec::new();
    write_text(&mut wire, "a\n\nb\n").await.unwrap();
    write_end(&mut wire, true).await.unwrap();
    assert_eq!(frames(&wire).await, [text("a"), text(""), text("b"), Frame::End { ok: true }, Frame::Disconnected]);
}

/// 內容剛好等於結束標示時，不得被當成回覆結束。
#[tokio::test]
async fn content_equal_to_end_marks_is_escaped() {
    let mut wire = Vec::new();
    write_text(&mut wire, "\u{4}\n\u{4}error\n\u{4}\u{4}").await.unwrap();
    write_end(&mut wire, false).await.unwrap();
    let expected = [text("\u{4}"), text("\u{4}error"), text("\u{4}\u{4}"), Frame::End { ok: false }, Frame::Disconnected];
    assert_eq!(frames(&wire).await, expected);
}

/// 接管通知不會與內容行混淆。
#[tokio::test]
async fn takeover_notice_is_not_content() {
    let mut wire = Vec::new();
    write_text(&mut wire, "\u{4}taken-over").await.unwrap();
    write_taken_over(&mut wire).await.unwrap();
    assert_eq!(frames(&wire).await, [text("\u{4}taken-over"), Frame::TakenOver, Frame::Disconnected]);
}

#[tokio::test]
async fn truncated_reply_has_no_end() {
    assert_eq!(frames(b"partial").await, [text("partial"), Frame::Disconnected]);
}
