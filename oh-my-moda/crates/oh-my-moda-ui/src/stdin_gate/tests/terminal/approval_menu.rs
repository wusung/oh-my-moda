//! D-300：核准選單何時開始接受回答。按鍵在畫出選單的回呼內送出，時序固定，與負載無關。

use super::*;
use crate::stdin_gate::menu::{ask_menu, set_menu_host, Host, Menu, Shown, AskResult};

struct Script {
    kb: Keyboard,
    /// 選單剛畫出、還沒有游標時送出。
    early: &'static str,
    /// 游標第一次出現時送出。
    answer: &'static str,
    drawn: Vec<Shown>,
    absorbed: Vec<u8>,
}

static SCRIPT: Mutex<Option<Script>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut Script) -> T) -> T {
    f(SCRIPT.lock().unwrap().as_mut().unwrap())
}

fn draw(_: &Menu, shown: Shown) -> bool {
    with(|s| {
        match shown {
            // 等到回顯才返回：之後的清除一定看得到。
            Shown::Opening => s.kb.type_early(s.early),
            Shown::Cursor { .. } if !s.drawn.contains(&shown) => s.kb.send(s.answer),
            _ => {}
        }
        s.drawn.push(shown);
    });
    true
}

/// 底部區收走全部草稿，輸入列維持空的。
fn absorb() {
    with(|s| s.absorbed.append(&mut take_pending_bytes()));
}

pub(super) fn answers_only_after_the_cursor() {
    set_menu_host(Host { rows_above: |_| Some(10), draw, idle: || true, absorb });
    *SCRIPT.lock().unwrap() =
        Some(Script { kb: Keyboard::attach(), early: "", answer: "", drawn: Vec::new(), absorbed: Vec::new() });
    set_icanon(false); // 底部區使用中的終端模式
    // Shift+Tab 選第 2 項（FR-316-10）；詢問出現前送達的 ESC [ Z 只是草稿（early）。
    let menu = Menu { question: "Proceed?".into(), options: ["Yes", "Accept", "No"].map(String::from).to_vec(), back_tab: Some(1), ..Default::default() };
    // 每個 `early` 若被當成回答，結果都會與 `answer` 不同，或留下沒用到的按鍵。
    for early in ["", "1", "2", "\r", "\x04", "\x1b[Z"] {
        for (answer, want) in [("\r", Some(0)), ("1", Some(0)), ("2", Some(1)), ("\x1b[Z", Some(1)), ("\x04", None)] {
            with(|s| {
                (s.early, s.answer) = (early, answer);
                s.drawn.clear();
                s.absorbed.clear();
            });
            let chosen = ask_menu(&menu, || Ok(()), None)
                .ok()
                .flatten()
                .map(|chosen| match chosen {
                    AskResult::Chosen { item, .. } => item,
                    AskResult::RuleInvalid { .. } => panic!("不應在不傳 check_rule 時出現"),
                });
            let case = format!("{early:?} {answer:?}");
            assert_eq!(chosen, want, "{case}");
            with(|s| {
                assert_eq!(s.drawn, [Shown::Opening, Shown::Cursor { index: 0, editing: false }], "{case}");
                // Enter 由終端轉成換行；Ctrl+D 不進草稿。
                assert_eq!(s.absorbed, early.replace('\r', "\n").replace('\x04', "").as_bytes(), "{case}");
                let echo = answer.len() + usize::from(answer.as_bytes()[0] < 0x20);
                s.kb.0.read_exact(&mut vec![0; echo]).unwrap();
            });
        }
    }
}
