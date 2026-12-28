//! SA-329（REQ-301 AC-301-13，pty）：互動模式引用不附的檔案時，畫面有一行說明，訊息照常送出。
#![cfg(unix)]

use crate::d114_support::pty::{Pty, ENTER};
use crate::d114_support::*;

/// 送出一則訊息，等到請求含該訊息。
fn send_and_wait(sb: &Sandbox, pty: &mut Pty, message: &str) {
    let before = sb.requests().len();
    pty.send(message.as_bytes());
    pty.send(ENTER);
    wait_for("訊息送出", || sb.requests()[before..].iter().any(|r| r.contains(message)));
}

#[test]
fn ac13_missing_reference_shows_one_line_and_the_message_is_sent() {
    let mut sb = Sandbox::new();
    sb.trust(&["proj"]);
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_dialog(DIALOG);
    pty.choose_yes();
    pty.wait_text(READY);
    send_and_wait(&sb, &mut pty, "see @nofile.txt end");
    pty.wait_until("說明列", |screen| screen.contains("nofile.txt was not attached"));
    let shown = pty.text();
    assert_eq!(shown.matches("nofile.txt was not attached").count(), 1, "{shown}");
}

#[test]
fn ac13_denied_and_missing_deny_path_explain_the_same() {
    let mut sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", r#"{"permissions":{"deny":["Read(./sec.txt)","Read(./ghost.txt)"]}}"#);
    sb.write("proj/sec.txt", "hidden body");
    sb.trust(&["proj"]);
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_dialog(DIALOG);
    pty.choose_yes();
    pty.wait_text(READY);
    send_and_wait(&sb, &mut pty, "look @sec.txt and @ghost.txt done");
    pty.wait_until("兩行說明", |screen| screen.matches("was not attached").count() >= 2);
    let shown = pty.text();
    assert_eq!(shown.matches("not allowed by permission settings").count(), 2, "{shown}");
    assert!(!shown.contains("hidden body"), "{shown}");
}
