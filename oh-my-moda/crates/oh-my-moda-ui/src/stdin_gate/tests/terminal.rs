//! D-149：以真實 PTY 當 stdin 驗證詢問只採用顯示之後的輸入。
//!
//! 需要自己的 fd 0 與全域暫存區，因此每個情境以子行程重新執行本檔的 `child`。
//! 時序以同步點固定：先輸入的字等到終端回顯（已進入輸入緩衝）才詢問，
//! 答案在 `show`（印出詢問）內送出。

use super::*;
use super::cancel;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::FromRawFd;
use std::process::{Command, Stdio};

mod approval_menu;

const CHILD: &str = "stdin_gate::tests::terminal::child";
const SCENARIO: &str = "D149_SCENARIO";

fn run_child(scenario: &str, stdin: Stdio) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([CHILD, "--exact", "--ignored", "--nocapture"])
        .env(SCENARIO, scenario)
        .stdin(stdin)
        .spawn()
        .unwrap();
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > Duration::from_secs(50) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{scenario}：詢問沒有結束");
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    assert!(status.success(), "{scenario}：{status}");
}

/// fd 0 換成 PTY 從端；測試由主端打字。
struct Keyboard(File);

impl Keyboard {
    fn attach() -> Self {
        let (mut master, mut slave) = (0, 0);
        // SAFETY: openpty 寫入兩個有效 fd；從端複製到 fd 0 後關閉。
        unsafe {
            let null = std::ptr::null_mut::<libc::c_void>();
            assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), null.cast()), 0);
            assert_eq!(libc::dup2(slave, 0), 0);
            libc::close(slave);
            Self(File::from_raw_fd(master))
        }
    }

    fn send(&mut self, keys: &str) {
        self.0.write_all(keys.as_bytes()).unwrap();
    }

    /// 打字並等回顯：返回時整段已在終端的輸入緩衝。
    fn type_early(&mut self, keys: &str) {
        self.send(keys);
        let echo: usize = keys.bytes().map(|b| if b < 0x20 { 2 } else { 1 }).sum();
        self.0.read_exact(&mut vec![0; echo]).unwrap();
    }

    /// 詢問一次：詢問顯示時立刻送出 `reply`，回傳採用的答案。
    fn ask(&mut self, reply: &str) -> String {
        let mut answer = String::new();
        ask_line(|| Ok(self.send(reply)), &mut answer).unwrap();
        // 收掉答案的回顯，之後的 type_early 才對得上。
        let echo: usize = reply.bytes().map(|b| if b < 0x20 { 2 } else { 1 }).sum();
        self.0.read_exact(&mut vec![0; echo]).unwrap();
        answer
    }
}

fn local_flags() -> libc::tcflag_t {
    // SAFETY: tcgetattr 只寫入 termios。
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(0, &mut t), 0);
        t.c_lflag
    }
}

fn set_icanon(on: bool) {
    // SAFETY: 以剛讀出的 termios 修改旗標後寫回。
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(0, &mut t), 0);
        t.c_lflag = if on { t.c_lflag | libc::ICANON } else { t.c_lflag & !libc::ICANON };
        assert_eq!(libc::tcsetattr(0, libc::TCSANOW, &t), 0);
    }
}

fn typed_ahead() -> String {
    String::from_utf8(take_pending_bytes()).unwrap()
}

fn veol() -> libc::cc_t {
    esc_key::termios().unwrap().c_cc[libc::VEOL]
}

/// D-218：詢問期間的 Esc、以 ESC 開頭的序列，以及各種結束方式之後的終端設定。
fn escape_while_asking() {
    let mut kb = Keyboard::attach();
    let before = veol();
    listen_esc(true);
    for keys in ["\x1b", "y\x1b", "\x1b\x1b[A"] {
        let show = || {
            assert_eq!(veol(), ESC);
            Ok(kb.send(keys))
        };
        ask_line(show, &mut String::new()).unwrap_err();
        assert!(esc_seen(), "{keys:?}");
        assert_eq!((typed_ahead().as_str(), veol()), ("", before), "{keys:?}：半個答案不得留下");
        listen_esc(true);
    }
    // 序列不是 Esc：答案只取可見字元（D-283），貼上內容照舊保留。
    for (keys, want) in [
        ("\x1b[A\n", "\n"),
        ("\x1bx\n", "\n"),
        ("n\x1b[B\n", "n\n"),
        ("\x1b[200~a\x1bb\x1b[201~\n", "\x1b[200~a\x1bb\x1b[201~\n"),
    ] {
        let mut answer = String::new();
        ask_line(|| Ok(kb.send(keys)), &mut answer).unwrap();
        assert_eq!((answer.as_str(), esc_seen()), (want, false), "{keys:?}");
    }
    // 後半段晚 10 ms 才到，仍是同一個序列。
    let mut late = kb.0.try_clone().unwrap();
    let show = || {
        kb.send("\x1b");
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(10));
            late.write_all(b"[A").unwrap();
            std::thread::sleep(Duration::from_millis(100));
            late.write_all(b"\n").unwrap();
        });
        Ok(())
    };
    let mut answer = String::new();
    ask_line(show, &mut answer).unwrap();
    assert_eq!((answer.as_str(), esc_seen(), veol()), ("\n", false, before));
    // 取消與 panic 也要還原。
    ask_line(|| Ok(request_cancel()), &mut String::new()).unwrap_err();
    assert_eq!(veol(), before);
    let panicked = std::panic::catch_unwind(|| ask_line(|| panic!("測試用"), &mut String::new()));
    assert!(panicked.is_err());
    assert_eq!((veol(), esc_key::active(), prompt_waiting()), (before, false, false));
    // 沒有回合在監看時不改設定。
    listen_esc(false);
    let show = || {
        assert_eq!(veol(), before);
        Ok(kb.send("y\n"))
    };
    ask_line(show, &mut String::new()).unwrap();
}

#[test]
#[ignore = "由本檔其他測試以子行程執行"]
fn child() {
    match std::env::var(SCENARIO).as_deref() {
        Ok("watcher") => {
            let mut kb = Keyboard::attach();
            push_pending(b"y\n");
            assert_eq!(kb.ask("n\n"), "n\n");
            assert_eq!(typed_ahead(), "y\n");
        }
        Ok("std-buffer") => {
            let mut kb = Keyboard::attach();
            set_icanon(false);
            kb.type_early("zy\n");
            let mut first = [0u8];
            io::stdin().lock().read_exact(&mut first).unwrap(); // 其餘留在標準輸入的內部緩衝
            set_icanon(true);
            assert_eq!(kb.ask("n\n"), "n\n");
            assert_eq!(typed_ahead(), "y\n");
        }
        Ok(tty @ ("tty-line" | "tty-partial")) => {
            let mut kb = Keyboard::attach();
            let early = if tty == "tty-line" { "y\n" } else { "y" };
            kb.type_early(early);
            let flags = local_flags();
            assert_eq!(kb.ask("n\n"), "n\n");
            assert_eq!(local_flags(), flags, "終端模式須還原");
            assert_eq!(typed_ahead(), early);
        }
        Ok("hundred") => {
            let mut kb = Keyboard::attach();
            let mut kept = String::new();
            for i in 0..100 {
                let early = format!("early{i}{}", if i % 2 == 0 { "\n" } else { "" });
                kb.type_early(&early);
                // 答案之後同一批多打的一行，不得回答下一次詢問。
                assert_eq!(kb.ask(&format!("answer{i}\nextra{i}\n")), format!("answer{i}\n"));
                kept += &format!("{early}extra{i}\n");
            }
            assert_eq!(kb.ask("last\n"), "last\n");
            assert_eq!(typed_ahead(), kept, "先輸入的內容依序保留");
        }
        Ok("esc") => {
            let mut kb = Keyboard::attach();
            listen_esc(true);
            kb.type_early("ab\x1b");
            let mut answer = String::new();
            ask_line(|| panic!("已中斷，不得再顯示詢問"), &mut answer).unwrap_err();
            assert!(esc_seen(), "Esc 仍須中斷回合");
            assert_eq!((answer.as_str(), typed_ahead().as_str()), ("", "ab"), "Esc 不得混進下一則訊息");
            // 方向鍵不是 Esc；沒有回合可中斷時，Esc 只丟棄、照常詢問。
            listen_esc(true);
            kb.type_early("\x1b[A");
            assert_eq!(kb.ask("n\n"), "n\n");
            assert!(!esc_seen());
            listen_esc(false);
            kb.type_early("cd\x1b");
            assert_eq!(kb.ask("n\n"), "n\n");
            assert!(!esc_seen());
            assert_eq!(typed_ahead(), "\x1b[Acd");
        }
        Ok("esc-answer") => escape_while_asking(),
        Ok("cancel") => {
            let mut kb = Keyboard::attach();
            ask_line(|| Ok(request_cancel()), &mut String::new()).unwrap_err();
            assert!(!prompt_waiting());
            assert_eq!(kb.ask("y\n"), "y\n", "取消只影響當次詢問");
        }
        Ok(name) if name.starts_with("cancel-token-") => cancel_token_case(name),
        Ok("menu") => {
            let mut kb = Keyboard::attach();
            let options = ["a", "b", "c"].map(String::from);
            push_pending(b"1");
            kb.type_early("1\n");
            let show = || Ok(kb.send("2rest"));
            assert_eq!(crate::select_menu::select(show, &options).unwrap(), Some(1));
            assert_eq!(kb.ask("n\n"), "n\n", "選單後多打的字不得成為下一個答案");
            assert_eq!(typed_ahead(), "11\nrest");
        }
        Ok("approval-menu") => approval_menu::answers_only_after_the_cursor(),
        Ok("pipe") => {
            push_pending(b"a");
            let mut answer = String::new();
            assert_eq!(ask_line(|| Ok(()), &mut answer).unwrap(), 3);
            assert_eq!(answer, "ay\n");
            let mut rest = String::new();
            io::stdin().read_line(&mut rest).unwrap();
            assert_eq!(rest, "rest\n", "其餘留給後續讀取者");
            assert_eq!(ask_line(|| Ok(()), &mut answer).unwrap(), 0, "EOF");
        }
        other => panic!("未知情境：{other:?}"),
    }
}

/// `cancel-token-*` 情境：從 `child` 分出，避免單一函式過長。
fn cancel_token_case(name: &str) {
    match name {
        "cancel-token-before" => {
            let token = cancel::CancelToken::default();
            token.cancel();
            let result = cancel::with_token(Some(token), || {
                let mut input = String::new();
                ask_line(|| Ok(()), &mut input)
            });
            assert!(result.is_err(), "詢問開始前取消應立即失敗");
            assert!(!prompt_waiting());
        }
        "cancel-token-during" => {
            let mut kb = Keyboard::attach();
            let token = cancel::CancelToken::default();
            let slow = token.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(100));
                slow.cancel();
            });
            let mut input = String::new();
            let result = cancel::with_token(Some(token), || {
                ask_line(|| Ok(()), &mut input)
            });
            assert!(result.is_err(), "詢問中取消應失敗");
            let _ = kb;
        }
        "cancel-token-other-unaffected" => {
            let mut kb = Keyboard::attach();
            let a = cancel::CancelToken::default();
            a.cancel();
            let b = cancel::CancelToken::default();
            let ra = cancel::with_token(Some(a.clone()), || {
                let mut input = String::new();
                ask_line(|| Ok(()), &mut input)
            });
            assert!(ra.is_err(), "A 的取消不得等待輸入");
            kb.send("y\n");
            let rb = cancel::with_token(Some(b.clone()), || {
                let mut input = String::new();
                ask_line(|| Ok(()), &mut input)
            });
            assert_eq!(rb.unwrap(), 2, "取消 A 的 token 不得影響使用 B 的詢問");
        }
        _ => panic!("未知情境：{name:?}"),
    }
}

#[test]
fn input_already_read_by_the_watcher_is_not_an_answer() {
    run_child("watcher", Stdio::null());
}

#[test]
fn input_in_the_stdin_buffer_is_not_an_answer() {
    run_child("std-buffer", Stdio::null());
}

#[test]
fn entered_line_still_in_the_terminal_is_not_an_answer() {
    run_child("tty-line", Stdio::null());
}

#[test]
fn unentered_text_still_in_the_terminal_is_not_an_answer() {
    run_child("tty-partial", Stdio::null());
}

/// 詢問出現後立刻回答，連續 100 次都採用，也不殘留到下一次。
#[test]
fn immediate_answers_are_always_used() {
    run_child("hundred", Stdio::null());
}

/// 詢問移走的輸入含單獨的 Esc：中斷回合，不顯示詢問。
#[test]
fn escape_typed_before_the_prompt_interrupts() {
    run_child("esc", Stdio::null());
}

#[test]
fn escape_during_the_prompt_interrupts_and_sequences_do_not() {
    run_child("esc-answer", Stdio::null());
}

#[test]
fn cancelled_prompt_returns_an_error() {
    run_child("cancel", Stdio::null());
}

#[test]
fn cancel_token_before_prompt_fails_immediately() {
    run_child("cancel-token-before", Stdio::null());
}

#[test]
fn cancel_token_during_prompt_fails() {
    run_child("cancel-token-during", Stdio::null());
}

#[test]
fn cancel_token_does_not_affect_other_prompt() {
    run_child("cancel-token-other-unaffected", Stdio::null());
}

#[test]
fn keys_typed_before_the_menu_do_not_choose() {
    run_child("menu", Stdio::null());
}

/// D-300：核准選單的游標出現後立刻按的鍵一定採用；更早的按鍵一定不是回答。
#[test]
fn approval_menu_answers_only_after_the_cursor() {
    run_child("approval-menu", Stdio::null());
}

/// stdin 不是終端：行為不變，先取 pending 再讀，一次一行。
#[test]
fn piped_stdin_is_unchanged() {
    let (reader, mut writer) = io::pipe().unwrap();
    writer.write_all(b"y\nrest\n").unwrap();
    drop(writer);
    run_child("pipe", reader.into());
}
