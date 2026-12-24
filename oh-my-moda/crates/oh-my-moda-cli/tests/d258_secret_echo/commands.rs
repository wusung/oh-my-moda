//! 獨立子命令：`ommd auth login`、`ommd setup-token`。

use crate::term::{Term, KEY, KEY_PROMPT, LIST};

const SETUP_PROMPT: &str = "長效憑證（輸入不";

/// 終端輸出暫停時，行程停在第一次印出文字的地方。此時回顯必須已經關閉。
/// 先印提示才關閉回顯的程式會一直停在回顯開啟的狀態，所以不靠時間差就能分辨。
#[track_caller]
fn stopped_before_first_output(args: &[&str]) -> Term {
    let mut t = Term::start_with_output_stopped(args);
    t.until("印出任何文字之前關閉回顯", |t| !t.echo());
    assert_eq!(t.text(), "", "檢查之前不應有輸出");
    t.resume_output();
    t
}

#[test]
fn auth_login_hides_input_before_the_list() {
    let mut t = stopped_before_first_output(&["auth", "login"]);
    t.wait_after(0, LIST);
    assert!(!t.echo(), "清單出現時回顯應已關閉");
    let shown = t.send_and_wait("1\n", KEY_PROMPT);
    assert!(!t.echo(), "金鑰提示出現時回顯應已關閉");
    assert!(shown.starts_with("moda\n"), "選擇後應印出提供者名稱：{shown}");
    t.send(&format!("{KEY}\n"));
    assert_eq!(t.exit(), 0);
    assert_eq!(t.saved_key().as_deref(), Some(KEY));
    t.assert_key_not_shown();
    t.assert_restored();
}

#[test]
fn auth_login_with_provider_hides_input_before_the_prompt() {
    let mut t = stopped_before_first_output(&["auth", "login", "--provider", "moda"]);
    t.wait_after(0, KEY_PROMPT);
    assert!(!t.echo());
    t.send(&format!("{KEY}\n"));
    assert_eq!(t.exit(), 0);
    assert_eq!(t.saved_key().as_deref(), Some(KEY));
    t.assert_key_not_shown();
    t.assert_restored();
}

#[test]
fn setup_token_hides_input_before_the_prompt() {
    let mut t = stopped_before_first_output(&["setup-token"]);
    t.wait_after(0, SETUP_PROMPT);
    assert!(!t.echo());
    t.send(&format!("{KEY}\n"));
    assert_eq!(t.exit(), 0);
    assert_eq!(t.saved("token.json").unwrap()["token"], KEY);
    t.assert_key_not_shown();
    t.assert_restored();
}

#[test]
fn choice_and_key_pasted_together_log_in_without_showing_the_key() {
    let mut t = Term::start(&["auth", "login"], None);
    t.wait_after(0, LIST);
    t.send(&format!("1\n{KEY}\n"));
    assert_eq!(t.exit(), 0);
    t.assert_key_not_shown();
    assert_eq!(t.saved_key().as_deref(), Some(KEY));
    t.assert_restored();
}

/// 無效的選擇可能就是金鑰：不顯示；其後的內容不留給 shell。
#[test]
fn invalid_choice_cancels_and_leaves_nothing_for_the_shell() {
    for input in [format!("{KEY}\n"), format!("9\n{KEY}\n"), format!("9\n{KEY}")] {
        let mut t = Term::start(&["auth", "login"], None);
        t.wait_after(0, LIST);
        t.send(&input);
        assert_eq!(t.exit(), 1);
        t.assert_key_not_shown();
        assert!(t.text().contains("無效的提供者選擇"), "{}", t.text());
        t.assert_restored();
        assert_eq!(t.left_for_shell(), "", "不得留給 shell");
        assert!(t.saved_key().is_none());
    }
}

/// 分成幾次送達的貼上（經 SSH 或終端機分段）也要全部丟棄。
#[test]
fn the_rest_of_a_paste_arriving_late_is_discarded() {
    let mut t = Term::start(&["auth", "login"], None);
    t.wait_after(0, LIST);
    t.send("9\n");
    for part in KEY.as_bytes().chunks(8) {
        std::thread::sleep(std::time::Duration::from_millis(5));
        t.send(std::str::from_utf8(part).unwrap());
    }
    assert_eq!(t.exit(), 1);
    t.assert_key_not_shown();
    assert_eq!(t.left_for_shell(), "", "不得留給 shell");
}

#[test]
fn blank_input_cancels_and_leaves_nothing_for_the_shell() {
    let cases: [(&[&str], &str, String); 3] = [
        (&["auth", "login"], LIST, format!("1\n\n{KEY}\n")),
        (&["auth", "login", "--provider", "moda"], KEY_PROMPT, format!("\n{KEY}\n")),
        (&["setup-token"], SETUP_PROMPT, format!("\n{KEY}\n")),
    ];
    for (args, prompt, input) in cases {
        let mut t = Term::start(args, None);
        t.wait_after(0, prompt);
        t.send(&input);
        assert_eq!(t.exit(), 1, "{args:?}");
        t.assert_key_not_shown();
        t.assert_restored();
        assert_eq!(t.left_for_shell(), "", "{args:?} 不得留給 shell");
    }
}

/// 憑證讀完之後才失敗，同樣不留下其後的輸入。
#[test]
fn a_rejected_setup_token_leaves_nothing_for_the_shell() {
    let mut t = Term::start_with_endpoint_down(&["setup-token"]);
    t.wait_after(0, SETUP_PROMPT);
    t.send(&format!("{KEY}\n{KEY}\n"));
    assert_eq!(t.exit(), 1);
    assert!(t.text().contains("憑證無效"), "{}", t.text());
    assert!(t.saved("token.json").is_none());
    t.assert_key_not_shown();
    t.assert_restored();
    assert_eq!(t.left_for_shell(), "", "不得留給 shell");
}

#[test]
fn ctrl_c_cancels_with_the_terminal_restored() {
    let cases: [(&[&str], &str); 3] =
        [(&["auth", "login"], LIST), (&["auth", "login", "--provider", "moda"], KEY_PROMPT), (&["setup-token"], SETUP_PROMPT)];
    for (args, prompt) in cases {
        let mut t = Term::start(args, None);
        t.wait_after(0, prompt);
        t.send(&format!("\x03{KEY}\n"));
        assert_eq!(t.exit(), 130, "{args:?}");
        t.assert_restored();
        t.assert_key_not_shown();
        assert_eq!(t.left_for_shell(), "", "{args:?} 不得留給 shell");
        assert!(t.saved_key().is_none() && t.saved("token.json").is_none());
    }
}

#[test]
fn input_stays_hidden_after_suspend_and_resume() {
    let mut t = Term::start(&["auth", "login", "--provider", "moda"], None);
    t.wait_after(0, KEY_PROMPT);
    t.suspend_and_resume();
    t.send(&format!("{KEY}\n"));
    assert_eq!(t.exit(), 0);
    assert_eq!(t.saved_key().as_deref(), Some(KEY));
    t.assert_key_not_shown();
    t.assert_restored();
}

/// 被訊號終止時也要還原終端，並丟棄還沒讀的內容。
#[test]
fn a_terminating_signal_restores_the_terminal() {
    for signal in [libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT] {
        let mut t = Term::start(&["auth", "login"], None);
        t.wait_after(0, LIST);
        t.send(KEY);
        t.signal(signal);
        assert_eq!(t.exit(), 128 + signal);
        t.assert_restored();
        t.assert_key_not_shown();
        assert_eq!(t.left_for_shell(), "", "不得留給 shell");
    }
}
