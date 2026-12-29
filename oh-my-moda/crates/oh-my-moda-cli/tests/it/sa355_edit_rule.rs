//! SA-355（REQ-316 FR-316-12、22）：核准選單的 Bash 規則可以在存檔前修改。在 PTY 上執行真正的 ommd，模型是本機 stub。
//!
//! 命令是 `./mytool`，每次執行在 `runs.txt` 加一行；以行數判斷有沒有執行，以設定檔判斷存了什麼規則。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::{flat, is_divider, Term};
use crate::d217_support::stub::{bash, count_text, text, Reply, Stub};
use crate::d217_support::{Sandbox, ESC};
use serde_json::Value;
use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;
use std::time::Duration;

const SIZE: (u16, u16) = (100, 40);
const DOWN: &str = "\x1b[B";
const BACKSPACE: &str = "\x7f";
const HINT: &str = " tab to amend · esc to cancel";
const EDITING: &str = " enter to submit · esc to cancel";
const DRAFTING: &str = " Send or clear your message to answer";
const RULE: &str = "Yes, and don't ask again for:";

struct Run {
    sb: Sandbox,
    term: Term,
    stub: Arc<Stub>,
}

/// 每個回合執行一個命令；停在第一個選單，第 2 項是 `offered`。
fn asked(commands: &[&str], offered: &str) -> Run {
    let sb = Sandbox::new();
    let tool = sb.path("proj/mytool");
    std::fs::write(&tool, "#!/bin/sh\necho \"$@\" >> runs.txt\n").unwrap();
    std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
    let turn = |(i, c): (usize, &&str)| [Reply::Json(vec![bash(&format!("b{i}"), c)]), Reply::Json(vec![text("END")])];
    let (stub, port) = Stub::start(commands.iter().enumerate().flat_map(turn).collect());
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("go\r");
    let run = Run { sb, term, stub };
    run.wait_menu();
    run.wait_row(&format!("   2. {RULE} {offered}"));
    run
}

/// 緊貼上分隔線的一列：按鍵提示。
fn hint(screen: &Screen) -> String {
    let lines = screen.lines();
    let divider = lines.iter().position(|l| is_divider(l)).unwrap_or(0);
    lines[divider.saturating_sub(1)].clone()
}

impl Run {
    fn wait_menu(&self) {
        self.term.wait("核准選單", |s| hint(s) == HINT && s.lines().iter().any(|l| l == " ❯ 1. Yes"));
    }

    fn wait_hint(&self, want: &str) {
        self.term.wait(want, |s| hint(s) == want);
    }

    fn wait_row(&self, row: &str) {
        self.term.wait(row, |s| s.lines().iter().any(|l| l.trim_end() == row));
    }

    /// 等到第 2 項正在輸入，內容為 `rule`。
    fn wait_rule(&self, rule: &str) {
        self.wait_hint(EDITING);
        self.wait_row(format!(" ❯ 2. {RULE} {rule}").trim_end());
    }

    /// 移到第 2 項；此時還沒開始輸入。
    fn go_to_rule(&mut self) {
        self.term.send(DOWN);
        self.term.wait("移到第 2 項", |s| s.lines().iter().any(|l| l.starts_with(" ❯ 2. ")));
        self.wait_hint(HINT);
    }

    /// 清空規則。第一個退格必須單獨送達，才會開始輸入。
    fn clear(&mut self) {
        self.term.send(BACKSPACE);
        self.wait_hint(EDITING);
        self.term.send(&BACKSPACE.repeat(40));
        self.wait_rule("");
    }

    fn runs(&self) -> usize {
        std::fs::read_to_string(self.sb.path("proj/runs.txt")).map_or(0, |s| s.lines().count())
    }

    /// 存下的 allow 規則；沒有設定檔時為空。
    fn saved(&self) -> Vec<String> {
        let Ok(text) = std::fs::read_to_string(self.sb.path("proj/.claude/settings.local.json")) else { return vec![] };
        let settings: Value = serde_json::from_str(&text).unwrap();
        settings["permissions"]["allow"].as_array().unwrap().iter().map(|r| r.as_str().unwrap().to_string()).collect()
    }

    /// 仍在詢問：沒有執行、沒有存檔、沒有新請求。
    fn assert_unanswered(&self, why: &str) {
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!((self.runs(), self.saved().len(), self.stub.received()), (0, 0, 1), "{why}");
    }

    /// 開始下一個回合，等到詢問後以 Ctrl+D 拒絕。
    fn next_is_asked(&mut self, turn: usize) {
        let before = self.runs();
        self.term.send("again\r");
        self.wait_menu();
        assert_eq!(self.runs(), before, "詢問時還沒執行");
        self.term.send("\x04");
        self.term.wait_done(turn);
        assert_eq!(self.runs(), before, "拒絕後不執行");
    }
}

/// #8：存下的就是修改後的文字，即使不符合目前的命令；這一次照常執行。
#[test]
fn the_edited_rule_is_saved_and_applied() {
    let mut run = asked(&["./mytool x a", "./mytool x", "./mytool x b"], "./mytool x *");
    run.go_to_rule();
    run.clear();
    run.term.send("./mytool x");
    run.wait_rule("./mytool x");
    run.assert_unanswered("還沒按 Enter");
    run.term.send("\r");
    run.term.wait_done(1);
    assert_eq!((run.runs(), run.saved()), (1, vec!["Bash(./mytool x)".to_string()]));

    run.term.send("again\r");
    run.term.wait_done(2);
    assert_eq!(run.runs(), 2, "符合規則，不詢問");
    run.next_is_asked(3);
}

/// 規則文字不是使用者訊息：不顯示在對話區，也不送給模型。
#[test]
fn the_edited_rule_is_not_a_user_message() {
    let mut run = asked(&["./mytool x a"], "./mytool x *");
    run.go_to_rule();
    run.clear();
    run.term.send("./mytool x");
    run.wait_rule("./mytool x");
    run.term.send("\r");
    let body = run.stub.request(2);
    run.term.wait_done(1);
    assert_eq!(run.saved(), ["Bash(./mytool x)"]);
    assert_eq!(count_text(&body, "./mytool x"), 0, "{body:#}");
    let shown = run.term.screen().all();
    assert!(!shown.iter().any(|l| l.trim_end() == "❯ ./mytool x"), "{}", shown.join("\n"));
    assert!(shown.iter().any(|l| l.trim_end() == "❯ go"), "對照：使用者訊息的樣式\n{}", shown.join("\n"));
}

/// #9：清空後送出只核准這一次。
#[test]
fn an_empty_rule_approves_once() {
    let mut run = asked(&["./mytool x a", "./mytool x a"], "./mytool x *");
    run.go_to_rule();
    run.clear();
    run.term.send("\r");
    run.term.wait_done(1);
    assert_eq!((run.runs(), run.saved()), (1, vec![]));
    run.next_is_asked(2);
}

/// #10：不能存的內容留在詢問並顯示原因；改正後可以送出。
#[test]
fn an_invalid_rule_keeps_asking() {
    let cases = [
        ("a), Read(/**", "a), Read(/**", "括號不平衡"),
        ("./mytool \"x", "./mytool \"x", "未閉合的引號"),
        ("./mytool\u{202e} x", "./mytool  x", "看不見的字元"),
    ];
    let mut run = asked(&["./mytool x a"], "./mytool x *");
    run.go_to_rule();
    for (typed, shown, reason) in cases {
        run.clear();
        run.term.send(typed);
        run.wait_rule(shown);
        run.term.send("\r");
        run.term.wait(reason, |s| flat(&s.lines()).contains(reason));
        run.wait_rule(shown);
        run.assert_unanswered(typed);
    }
    let raw = String::from_utf8_lossy(&run.term.raw()).into_owned();
    assert!(!raw.contains('\u{202e}'), "雙向控制字元不得輸出到終端");
    run.clear();
    assert!(!flat(&run.term.screen().lines()).contains("看不見的字元"), "修改後清除原因");
    run.term.send("./mytool x *");
    run.wait_rule("./mytool x *");
    run.term.send("\r");
    run.term.wait_done(1);
    assert_eq!((run.runs(), run.saved()), (1, vec!["Bash(./mytool x *)".to_string()]));
}

/// #11：在規則項，數字與 `y` 都是文字；Esc 中斷整個詢問。
#[test]
fn digits_and_letters_are_text_on_the_rule() {
    let mut run = asked(&["./mytool x a"], "./mytool x *");
    run.go_to_rule();
    run.term.send("1");
    run.wait_rule("./mytool x *1");
    run.term.send("y");
    run.wait_rule("./mytool x *1y");
    run.assert_unanswered("輸入文字不是回答");
    run.term.send(ESC);
    run.term.wait("中斷", |s| s.all().iter().any(|l| l.contains("Interrupted")));
    run.assert_unanswered("Esc 不執行也不存檔");
}

/// #11 的對照：游標在 `Yes` 時 `1` 立即選定，`2` 存下沒有修改的規則。
#[test]
fn digits_choose_when_the_cursor_is_on_yes() {
    for (key, rules) in [("1", vec![]), ("2", vec!["Bash(./mytool x *)".to_string()])] {
        let mut run = asked(&["./mytool x a"], "./mytool x *");
        run.term.send(key);
        run.term.wait_done(1);
        assert_eq!((run.runs(), run.saved()), (1, rules), "{key}");
    }
}

/// #12：多條規則不能修改；Enter 存下原本的規則。
#[test]
fn several_rules_are_not_editable() {
    let mut run = asked(&["./mytool x a && ./mytool y b"], "./mytool x *, ./mytool y *");
    run.go_to_rule();
    for key in ["a", BACKSPACE] {
        run.term.send(key);
        run.assert_unanswered(key);
        run.wait_hint(HINT);
        run.wait_row(&format!(" ❯ 2. {RULE} ./mytool x *, ./mytool y *"));
    }
    run.term.send("\r");
    run.term.wait_done(1);
    assert_eq!(run.runs(), 2, "兩段都執行");
    let mut saved = run.saved();
    saved.sort();
    assert_eq!(saved, ["Bash(./mytool x *)", "Bash(./mytool y *)"]);
}

/// #13：開始輸入之前，貼上與一次送達多個字進草稿，不是規則也不是回答；草稿清空後可以回答。
#[test]
fn pasted_text_before_editing_is_a_draft() {
    for (keys, chars) in [("\x1b[200~1\x1b[201~", 1), ("1 more thing", 12)] {
        let mut run = asked(&["./mytool x a"], "./mytool x *");
        run.go_to_rule();
        run.term.send(keys);
        run.wait_hint(DRAFTING);
        run.assert_unanswered(keys);
        run.wait_row(&format!("   2. {RULE} ./mytool x *"));
        for _ in 0..chars {
            run.term.send(BACKSPACE);
        }
        run.wait_hint(HINT);
        std::thread::sleep(Duration::from_millis(700)); // 草稿剛清空時的按鍵仍算草稿
        run.term.send("\r");
        run.term.wait_done(1);
        assert_eq!((run.runs(), run.saved()), (1, vec!["Bash(./mytool x *)".to_string()]), "{keys:?}");
    }
}
