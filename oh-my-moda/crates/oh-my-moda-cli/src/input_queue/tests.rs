use super::*;

/// 每次以上一次的草稿接著餵入，模擬跨監看週期。
#[derive(Default)]
struct Session {
    queue: Queue,
    draft: Vec<u8>,
}

impl Session {
    fn feed(&mut self, bytes: &[u8]) -> &mut Self {
        let all = [self.draft.as_slice(), bytes].concat();
        self.draft = self.queue.absorb(&all, Source::Turn, 80);
        self
    }

    fn shown(&self) -> Vec<&str> {
        self.queue.items.iter().map(|i| i.shown.as_str()).collect()
    }

    fn input(&self) -> String {
        let mut editor = Editor::default();
        assert_eq!(editor.feed(&self.draft), Fed::Pending, "草稿不得含 Enter");
        editor.display().text
    }

    fn batch(&mut self) -> Vec<String> {
        self.queue.next_batch().into_iter().map(|i| i.text).collect()
    }
}

#[test]
fn mid_turn_takes_messages_and_leaves_commands() {
    // AC-308-12：m1、/compact、m3 → m1、m3 送出，/compact 留到回合結束。
    let mut s = Session::default();
    s.feed(b"m1\n").feed(b"/compact\n").feed(b"m3\n");
    assert_eq!(s.queue.take_mid_turn().into_iter().map(|i| i.text).collect::<Vec<_>>(), ["m1", "m3"]);
    assert_eq!(s.batch(), ["/compact"]);
    assert!(s.queue.take_mid_turn().is_empty());
}

/// AC-308-06：換會話或離開的命令之後的訊息不提前送進目前的會話。
#[test]
fn mid_turn_stops_at_a_command_that_leaves_the_session() {
    for command in ["/clear", "/clear old", "/reset", "/new", "/resume", "/teleport", "/exit", "quit"] {
        let mut s = Session::default();
        s.feed(b"m1\n").feed(b"/compact\n").feed(b"m2\n");
        s.feed(format!("{command}\n").as_bytes()).feed(b"after\n");
        assert_eq!(s.queue.take_mid_turn().into_iter().map(|i| i.text).collect::<Vec<_>>(), ["m1", "m2"], "{command}");
        assert_eq!(s.batch(), ["/compact"]);
        assert_eq!(s.batch(), [command]);
        assert_eq!(s.batch(), ["after"]);
    }
}

#[test]
fn enter_moves_the_line_and_keeps_the_draft() {
    let mut s = Session::default();
    s.feed(b"one").feed(b"\n").feed(b"  \n").feed(b"\n").feed(b"tw").feed(b"o\ndr");
    assert_eq!((s.shown(), s.input().as_str()), (vec!["one", "two"], "dr"));
    assert_eq!(s.batch(), ["one", "two"]);
    assert!(s.batch().is_empty());
}

/// 逐位元組到達的 UTF-8、方向鍵與貼上標記都不遺失、不誤判。
#[test]
fn sequences_split_across_cycles() {
    let mut s = Session::default();
    for b in "字\x1b[C\x1b[200~a\nb\x1b[201~!\n".as_bytes() {
        // 單獨的 ESC 由監看器與後續位元組一起讀取，這裡以兩個位元組為一組。
        if *b == ESC {
            s.draft.push(ESC);
        } else {
            s.feed(&[*b]);
        }
    }
    assert_eq!(s.batch(), ["字a\nb!"]);
}

#[test]
fn unmarked_burst_follows_the_idle_rule() {
    let mut s = Session::default();
    s.feed(b"a\na\nb\n");
    assert_eq!(s.batch(), ["a\na\nb"]);
    s.feed(b"a\n/status\nb\n");
    assert_eq!((s.batch(), s.batch(), s.batch()), (vec!["a".into()], vec!["/status".into()], vec!["b".into()]));
}

#[test]
fn commands_split_batches() {
    let mut s = Session::default();
    for line in ["m1", "m2", "!ls", "/clear", "m3", "exit", "m4"] {
        s.feed(line.as_bytes()).feed(b"\n");
    }
    let batches: Vec<_> = std::iter::from_fn(|| Some(s.batch()).filter(|b| !b.is_empty())).collect();
    assert_eq!(batches, [vec!["m1", "m2"], vec!["!ls"], vec!["/clear"], vec!["m3"], vec!["exit"], vec!["m4"]]);
}

#[test]
fn recall_puts_items_before_the_draft() {
    let mut s = Session::default();
    s.feed(b"m1\n").feed(b"/x\n").feed(b"!ls\n").feed(b"dr").feed(b"\x1b[A");
    assert_eq!((s.input().as_str(), s.shown()), ("m1\n/x\ndr", vec!["!ls"]));
    // 第一次 ↑ 取回後游標仍在草稿（第 3 列）；往上兩列只移動游標。
    s.feed(b"\x1b[A").feed(b"\x1b[A");
    assert_eq!(s.shown(), ["!ls"], "游標不在第一個畫面列時 ↑ 只移動游標");
    s.feed(b"\n");
    assert_eq!(s.shown(), ["!ls", "m1\n/x\ndr"]);
    assert_eq!((s.batch(), s.batch()), (vec!["!ls".to_string()], vec!["m1\n/x\ndr".to_string()]));

    s.feed(b"!a\n").feed(b"!b\n").feed(b"x\x1bOA");
    assert_eq!((s.input().as_str(), s.shown().len()), ("x", 2));
    s.feed(b"\x7f\x1bOA");
    assert_eq!((s.input().as_str(), s.shown().len()), ("!a\n!b", 0));
}

#[test]
fn over_the_limit_returns_to_the_input_row() {
    let mut s = Session::default();
    let big = "x".repeat(PRETYPE_BUFFER_MAX - 3);
    s.feed(format!("\x1b[200~{big}\x1b[201~\n").as_bytes()).feed(b"four\n").feed(b"!");
    assert_eq!((s.queue.items.len(), s.queue.full, s.input().as_str()), (1, true, "four!"));
    s.feed(b"\x15ok\n");
    assert_eq!(s.queue.items.len(), 2, "剛好 {PRETYPE_BUFFER_MAX} 以內可以排入");
    // 回合之間已按過 Enter 的行不拒絕。
    let draft = s.queue.absorb(b"four\nfive\ndr", Source::Between { alone: false }, 80);
    assert_eq!((s.queue.items.len(), draft.as_slice()), (4, &b"dr"[..]));
}

#[test]
fn typed_before_startup_runs_one_by_one() {
    let mut s = Session::default();
    s.queue.absorb(b"a\na\n/exit\n", Source::Between { alone: true }, 80);
    assert_eq!((s.batch(), s.batch(), s.batch()), (vec!["a".into()], vec!["a".into()], vec!["/exit".into()]));
}

#[test]
fn ctrl_d_is_kept_only_at_the_end_of_an_empty_line() {
    let mut s = Session::default();
    s.feed(b"q\n\x04");
    assert_eq!((s.shown(), s.draft.as_slice()), (vec!["q"], &[CTRL_D][..]));
    s.feed(b"x\n");
    assert_eq!((s.shown(), s.draft.len()), (vec!["q", "x"], 0));
}

#[test]
fn shown_text_has_no_control_sequences() {
    let mut s = Session::default();
    s.feed(b"\x1b[200~a\x1b[2J\x07b\x1b]0;t\x07c\x1b[201~\n");
    assert_eq!(s.shown(), ["abc"]);
}

/// 由測試控制何時完成的檢查。
mod checking {
    use super::*;
    use checks::Finished;
    use tokio::runtime::Handle;
    use tokio::sync::oneshot;

    /// 為第 `at` 則加上檢查；送出訊息後通過，丟棄送出端則異常結束。
    fn attach(s: &mut Session, at: usize) -> oneshot::Sender<()> {
        let (tx, rx) = oneshot::channel();
        let text = s.queue.items[at].text.clone();
        s.queue.items[at].check = Some(Check::spawn(&Handle::current(), async move {
            rx.await.unwrap();
            Finished { result: Ok(UserMessage { text, contexts: Vec::new() }), notices: Vec::new() }
        }));
        tx
    }

    async fn settle(s: &Session, at: usize) {
        while !s.queue.items[at].ready() {
            tokio::task::yield_now().await;
        }
    }

    fn texts(items: Vec<Item>) -> Vec<String> {
        items.into_iter().map(|i| i.text).collect()
    }

    #[tokio::test]
    async fn mid_turn_stops_at_an_unfinished_check() {
        let mut s = Session::default();
        s.feed(b"m1\n").feed(b"/compact\n").feed(b"m2\n").feed(b"m3\n");
        let done = attach(&mut s, 2);
        assert_eq!(texts(s.queue.take_mid_turn()), ["m1"]);
        assert_eq!(s.shown(), ["/compact", "m2", "m3"]);
        done.send(()).unwrap();
        settle(&s, 1).await;
        assert_eq!(texts(s.queue.take_mid_turn()), ["m2", "m3"]);
    }

    #[tokio::test]
    async fn a_batch_ends_before_an_unfinished_check() {
        let mut s = Session::default();
        s.feed(b"m1\n").feed(b"m2\n").feed(b"m3\n");
        let (first, second) = (attach(&mut s, 0), attach(&mut s, 1));
        first.send(()).unwrap();
        settle(&s, 0).await;
        assert_eq!(s.batch(), ["m1"]);
        second.send(()).unwrap();
        settle(&s, 0).await;
        assert_eq!(s.batch(), ["m2"], "沒有檢查過的不與檢查過的合併");
        assert_eq!(s.batch(), ["m3"]);
    }

    #[tokio::test]
    async fn recalling_a_message_stops_its_check() {
        let mut s = Session::default();
        s.feed(b"m1\n");
        let mut done = attach(&mut s, 0);
        tokio::task::yield_now().await;
        assert!(!done.is_closed(), "對照：檢查執行中");
        s.feed(b"\x1b[A");
        done.closed().await;
        assert_eq!(s.input(), "m1");
    }

    #[tokio::test]
    async fn a_check_that_dies_refuses_the_message() {
        let mut s = Session::default();
        s.feed(b"m1\n");
        drop(attach(&mut s, 0));
        settle(&s, 0).await;
        assert!(s.queue.items[0].check.as_ref().unwrap().finish().result.is_err());
    }
}

/// REQ-097 FR-097-03：回應進行中 `/status` 立即執行，不排隊。
#[test]
fn instant_status_does_not_queue_during_turn() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    let called = Arc::new(AtomicUsize::new(0));
    let called_called = Arc::clone(&called);

    let _installed = instant::during_turn(move || {
        called_called.fetch_add(1, Ordering::SeqCst);
    });

    // /status 與 /status x 不進佇列，handler 各被呼叫一次。
    let mut s = Session::default();
    s.feed(b"/status\n");
    assert!(s.queue.items.is_empty());
    assert_eq!(called.load(Ordering::SeqCst), 1);

    s.feed(b"/status x\n");
    assert!(s.queue.items.is_empty());
    assert_eq!(called.load(Ordering::SeqCst), 2);

    // /statusline、/stickers 照常排入。
    s.feed(b"/statusline\n");
    s.feed(b"/stickers\n");
    assert_eq!(s.shown(), ["/statusline", "/stickers"]);

    // Installed 丟棄後 /status 恢復排入。
    drop(_installed);
    s.feed(b"/status\n");
    assert_eq!(s.shown(), ["/statusline", "/stickers", "/status"]);
    assert_eq!(called.load(Ordering::SeqCst), 2);
}
