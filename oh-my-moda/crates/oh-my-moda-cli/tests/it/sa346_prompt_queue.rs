//! SA-346 第 4 批（REQ-309）：模型工作中排隊的訊息在排隊期間執行 `UserPromptSubmit` hook。
//! 模型回覆由 stub 逐則放行，因此能確定 hook 執行時回合還沒結束。
#![cfg(target_os = "linux")]

use crate::d198_support::{bash, Stub};
use crate::d214_support::{idle, Term};
use crate::d217_support::{Sandbox, ESC, STEP};
use crate::sa346_prompt_interactive::{wait_input, wait_text};
use crate::sa346_prompt_support::{block, context, hook_texts, inputs, user_texts};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};

const REFUSED: &str = "UserPromptSubmit operation blocked by hook:";
const CTRL_U: &str = "\x15";
const UP: &str = "\x1b[A";
/// 放行全部回覆。
const ALL: usize = 99;

struct Case {
    sb: Sandbox,
    stub: Arc<Stub>,
    term: Term,
}

fn until(what: &str, ok: impl Fn() -> bool) {
    let begun = Instant::now();
    while !ok() {
        assert!(begun.elapsed() < STEP, "等不到：{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

impl Case {
    /// 啟動並送出 `go`；第一個回覆還沒放行。hook 擋下含 `BLOCK-ME` 的訊息；
    /// 含 `SLOW` 的等 [`Case::open`] 之後才放行，並附上內容 `CTX`。
    fn start(replies: Vec<Value>) -> Self {
        let sb = Sandbox::new();
        let root = sb.path("");
        std::fs::write(root.join("block"), block("WHY")).unwrap();
        std::fs::write(root.join("context"), context("CTX")).unwrap();
        let root = root.display();
        let command = format!(
            "input=$(cat); echo \"$input\" >> '{root}/inputs'; case \"$input\" in *BLOCK-ME*) cat '{root}/block';; \
             *SLOW*) until [ -e '{root}/open' ]; do sleep 0.05; done; cat '{root}/context';; *) echo '{{}}';; esac; echo >> '{root}/ended'"
        );
        let hooks = json!([{"hooks": [{"type": "command", "command": command}]}]);
        sb.settings(json!({"permissions": {"allow": ["Bash"]}, "hooks": {"UserPromptSubmit": hooks}}));
        let stub = Stub::start(replies);
        let mut term = Term::start(&sb, stub.port, (120, 40), &[]);
        term.send("go\r");
        let case = Self { sb, stub, term };
        case.body(1);
        case
    }

    /// 工作中送出一則，等到它的 hook 開始執行。
    fn queue(&mut self, text: &str) {
        let before = inputs(&self.sb).len();
        self.term.send(&format!("{text}\r"));
        until(&format!("{text} 的 hook"), || inputs(&self.sb).len() > before);
    }

    /// 等到 `n` 次 hook 都已結束。
    fn ended(&self, n: usize) {
        let path = self.sb.path("").join("ended");
        until(&format!("{n} 次 hook 結束"), || std::fs::read_to_string(&path).unwrap_or_default().lines().count() == n);
        std::thread::sleep(Duration::from_millis(500)); // ommd 收到子程序結束
    }

    fn open(&self) {
        std::fs::write(self.sb.path("").join("open"), "").unwrap();
    }

    fn body(&self, n: usize) -> Value {
        until(&format!("第 {n} 個請求"), || self.stub.count() >= n);
        self.stub.body(n).unwrap()
    }

    /// hook 收到的訊息，依執行順序。
    fn checked(&self) -> Vec<String> {
        inputs(&self.sb).iter().map(|i| i["prompt"].as_str().unwrap().to_string()).collect()
    }

    /// 第一個回合完成，且正在等待排隊訊息的檢查。
    fn wait_checking(&self) {
        self.term.wait("第一個回合完成", |s| s.all().iter().any(|l| l.contains(" · done ")));
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(self.stub.count(), 1, "檢查完成前不得送出");
    }
}

/// 請求中有使用者訊息 `text`。回合中途送達的訊息前面有一行說明，所以逐行比對。
fn has(body: &Value, text: &str) -> bool {
    user_texts(body).iter().any(|t| t.lines().any(|line| line == text))
}

/// 第 23 列：排入後立即檢查，不等回合結束；送出時不再執行一次。
#[test]
fn queued_messages_are_checked_once_while_the_model_works() {
    for messages in [&["one", "two"][..], &["one"]] {
        let mut case = Case::start(vec![]);
        messages.iter().for_each(|m| case.queue(m));
        let expected = [&["go"], messages].concat();
        assert_eq!((case.checked(), case.stub.count()), (expected.iter().map(|s| s.to_string()).collect(), 1));
        case.stub.release(ALL);
        let body = case.body(2);
        assert!(messages.iter().all(|m| has(&body, m)), "{body}");
        case.term.wait_done(2);
        assert_eq!((case.checked().len(), case.stub.count()), (expected.len(), 2));
    }
}

/// 第 24 列：被擋下的排隊訊息不送出，其他照送。對照：換成不擋的文字時兩則都送出。
#[test]
fn a_blocked_queued_message_is_dropped() {
    for (second, sent) in [("BLOCK-ME", false), ("plain", true)] {
        let mut case = Case::start(vec![]);
        case.queue("keep");
        case.queue(second);
        case.stub.release(ALL);
        let body = case.body(2);
        assert_eq!((has(&body, "keep"), has(&body, second)), (true, sent), "{body}");
        case.term.wait_done(2);
        assert_eq!(case.term.screen().all().iter().any(|l| l.contains(REFUSED)), !sent);
        case.term.send("after\r");
        let body = case.body(3);
        assert_eq!(body.to_string().contains(second), sent, "{body}");
    }
}

/// 第 24 列：排隊的訊息全被擋下時回到提示框，可以繼續輸入。
#[test]
fn the_prompt_returns_when_every_queued_message_is_blocked() {
    let mut case = Case::start(vec![]);
    case.queue("BLOCK-ME 1");
    case.queue("BLOCK-ME 2");
    case.stub.release(ALL);
    wait_text(&case.term, "BLOCK-ME 1");
    case.term.wait("兩則的理由", |s| s.all().iter().filter(|l| l.contains(REFUSED)).count() == 2);
    case.term.wait("回到提示框", idle);
    case.term.send("after\r");
    let body = case.body(2);
    assert!(has(&body, "after") && !body.to_string().contains("BLOCK-ME"), "{body}");
}

/// 第 24 列：工具批次結束後送達的訊息同樣受檢查。
#[test]
fn a_blocked_message_is_not_delivered_mid_turn() {
    for (second, sent) in [("BLOCK-ME", false), ("plain", true)] {
        let mut case = Case::start(vec![bash("t1", "until [ -e tool-gate ]; do sleep 0.05; done")]);
        case.stub.release(ALL);
        case.queue("keep");
        case.queue(second);
        case.ended(3);
        std::fs::write(case.sb.path("proj").join("tool-gate"), "").unwrap();
        let body = case.body(2);
        assert!(body.to_string().contains("tool_result"), "對照：在回合中途送達");
        assert_eq!((has(&body, "keep"), has(&body, second)), (true, sent), "{body}");
        case.term.wait_done(1);
        assert_eq!(case.term.screen().all().iter().any(|l| l.contains(REFUSED)), !sent);
        assert_eq!((case.checked().len(), case.stub.count()), (3, 2));
    }
}

/// 第 26 列：工具批次結束時還在檢查的訊息不提前送出，等檢查完成。
#[test]
fn an_unfinished_check_is_not_delivered_mid_turn() {
    let mut case = Case::start(vec![bash("t1", "until [ -e tool-gate ]; do sleep 0.05; done")]);
    case.stub.release(ALL);
    case.queue("SLOW");
    std::fs::write(case.sb.path("proj").join("tool-gate"), "").unwrap();
    let body = case.body(2);
    assert!(body.to_string().contains("tool_result") && !has(&body, "SLOW"), "{body}");
    case.open();
    let body = case.body(3);
    assert!(has(&body, "SLOW"), "{body}");
    assert_eq!(hook_texts(&body).len(), 1, "{body}");
}

/// 第 25 列：取回修改後重新檢查，只送出修改後的文字。
#[test]
fn a_recalled_message_is_checked_again() {
    let mut case = Case::start(vec![]);
    case.queue("one");
    case.term.send(UP);
    wait_input(&case.term, "one");
    case.queue("X");
    case.stub.release(ALL);
    let body = case.body(2);
    assert_eq!((has(&body, "oneX"), has(&body, "one")), (true, false), "{body}");
    case.term.wait_done(2);
    assert_eq!(case.checked(), ["go", "one", "oneX"]);
}

/// 第 26 列：回合結束時還沒檢查完就等待，完成後送出並附上 hook 的內容。對照見第 23 列。
#[test]
fn an_unfinished_check_is_awaited_after_the_turn() {
    let mut case = Case::start(vec![]);
    case.queue("SLOW");
    case.stub.release(ALL);
    case.wait_checking();
    case.open();
    let body = case.body(2);
    assert!(has(&body, "SLOW"), "{body}");
    let contexts = hook_texts(&body);
    assert!(contexts.len() == 1 && contexts[0].contains("CTX"), "{contexts:?}");
    assert_eq!(case.checked(), ["go", "SLOW"]);
}

/// 等待檢查時按 Esc：訊息回到輸入列，不送出。
#[test]
fn esc_while_awaiting_a_check_returns_the_message() {
    let mut case = Case::start(vec![]);
    case.queue("SLOW");
    case.stub.release(ALL);
    case.wait_checking();
    case.term.send(ESC);
    wait_input(&case.term, "SLOW");
    case.open();
    case.term.send(CTRL_U);
    case.term.send("normal\r");
    let body = case.body(2);
    assert!(has(&body, "normal") && !body.to_string().contains("SLOW"), "{body}");
}
