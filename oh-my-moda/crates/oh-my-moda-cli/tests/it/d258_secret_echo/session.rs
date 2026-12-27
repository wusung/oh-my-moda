//! 互動會話的 `/login`。逐行輸出（終端大小未知）與固定底部區各測一次。

use crate::term::{Term, KEY, KEY_PROMPT, LIST};

const SIZES: [Option<(u16, u16)>; 2] = [None, Some((100, 30))];

fn session(size: Option<(u16, u16)>) -> Term {
    let mut t = Term::start(&["--prompt-suggestions", "false"], size);
    t.wait_after(0, "❯ ");
    t
}

/// 會話仍可繼續：送出一則訊息並收到回覆；結束後終端還原，畫面沒有金鑰。
#[track_caller]
fn assert_session_continues(t: &mut Term) {
    let before = t.stub().hits();
    t.send_and_wait("second\r", "pong");
    assert!(t.stub().hits() > before);
    t.send_and_wait("/exit\r", "Goodbye!");
    assert_eq!(t.exit(), 0);
    t.assert_restored();
    t.assert_key_not_shown();
}

/// 取消後要求：畫面與端點都沒有金鑰、沒有儲存、會話可以繼續。
#[track_caller]
fn assert_cancelled(t: &mut Term) {
    assert!(t.saved_key().is_none(), "取消後不得儲存");
    assert_session_continues(t);
    t.assert_key_not_sent();
}

#[test]
fn login_hides_input_at_every_prompt() {
    for size in SIZES {
        let mut t = session(size);
        t.send_and_wait("/login\r", LIST);
        assert!(!t.echo(), "清單出現時回顯應已關閉");
        t.send_and_wait("1\r", KEY_PROMPT);
        assert!(!t.echo(), "金鑰提示出現時回顯應已關閉");
        t.send_and_wait(&format!("{KEY}\r"), "已登入提供者");
        assert_eq!(t.saved_key().as_deref(), Some(KEY));
        t.assert_key_not_shown();
    }
}

#[test]
fn login_with_provider_hides_input() {
    for size in SIZES {
        let mut t = session(size);
        t.send_and_wait("/login moda\r", KEY_PROMPT);
        assert!(!t.echo(), "金鑰提示出現時回顯應已關閉");
        t.send_and_wait(&format!("{KEY}\r"), "已登入提供者");
        assert_eq!(t.saved_key().as_deref(), Some(KEY));
        t.assert_key_not_shown();
    }
}

#[test]
fn choice_and_key_pasted_together_log_in_without_showing_the_key() {
    for size in SIZES {
        let mut t = session(size);
        t.send_and_wait("/login\r", LIST);
        t.send_and_wait(&format!("1\r{KEY}\r"), "已登入提供者");
        t.assert_key_not_shown();
        assert_eq!(t.saved_key().as_deref(), Some(KEY));
    }
}

/// 會話開著 bracketed paste，終端機會在貼上的內容前後加標記；標記不得存進金鑰或留給下一則訊息。
#[test]
fn bracketed_paste_marks_are_not_part_of_the_key() {
    for size in SIZES {
        for paste in [format!("\x1b[200~1\r{KEY}\r\x1b[201~"), format!("\x1b[200~1\r{KEY}\x1b[201~\r")] {
            let mut t = session(size);
            t.send_and_wait("/login\r", LIST);
            t.send_and_wait(&paste, "已登入提供者");
            assert_eq!(t.saved_key().as_deref(), Some(KEY));
            t.send_and_wait("second\r", "pong");
            assert!(t.stub().requests().iter().all(|r| !r.contains("201~")), "標記不得送往端點");
            t.assert_key_not_shown();
        }
    }
}

#[test]
fn invalid_choice_cancels_and_sends_nothing_to_the_model() {
    for size in SIZES {
        for input in [format!("{KEY}\r"), format!("9\r{KEY}\r"), format!("9\r{KEY}")] {
            let mut t = session(size);
            t.send_and_wait("/login\r", LIST);
            t.send_and_wait(&input, "登入取消");
            assert_cancelled(&mut t);
        }
    }
}

#[test]
fn blank_key_cancels_and_sends_nothing_to_the_model() {
    for size in SIZES {
        let mut t = session(size);
        t.send_and_wait("/login moda\r", KEY_PROMPT);
        t.send_and_wait(&format!("\r{KEY}\r"), "登入取消");
        assert_cancelled(&mut t);
    }
}

/// Ctrl+C 只取消登入，會話繼續。
#[test]
fn ctrl_c_cancels_only_the_login() {
    for size in SIZES {
        for (command, prompt) in [("/login\r", LIST), ("/login moda\r", KEY_PROMPT)] {
            let mut t = session(size);
            t.send_and_wait(command, prompt);
            t.send(KEY);
            t.send_and_wait("\x03", "登入取消（Ctrl-C）");
            assert_cancelled(&mut t);
        }
    }
}

#[test]
fn a_terminating_signal_restores_the_terminal() {
    for size in SIZES {
        let mut t = session(size);
        t.send_and_wait("/login moda\r", KEY_PROMPT);
        t.signal(libc::SIGTERM);
        assert_eq!(t.exit(), 128 + libc::SIGTERM);
        t.assert_restored();
    }
}

#[test]
fn input_stays_hidden_after_suspend_and_resume() {
    for size in SIZES {
        let mut t = session(size);
        t.send_and_wait("/login moda\r", KEY_PROMPT);
        t.suspend_and_resume();
        t.send_and_wait(&format!("{KEY}\r"), "已登入提供者");
        assert_eq!(t.saved_key().as_deref(), Some(KEY));
        assert_session_continues(&mut t);
    }
}
