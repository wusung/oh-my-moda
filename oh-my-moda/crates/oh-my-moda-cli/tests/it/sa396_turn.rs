//! SA-396（REQ-335）：回合進行中的游標、取回排隊訊息、縮到放不下底部區。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use crate::sa346_prompt_support::{block, hook_on_marker, install};
use crate::sa396_support::{input, sent, wait_input, LEFT, UP};
use std::sync::Arc;
use std::time::Duration;

const SIZE: (u16, u16) = (80, 24);
/// 監看器每 100 毫秒把草稿重新整理一次；等超過三個週期。
const CYCLES: Duration = Duration::from_millis(400);

/// 送出 `go`，回合停在 [`Step::Gate`]。
fn busy(sb: &Sandbox, size: (u16, u16)) -> (Term, Arc<Stub>) {
    let steps = vec![Step::Text("working\n".into()), Step::Gate, Step::Text("done".into())];
    let (stub, port) = Stub::start(vec![Reply::Stream(steps)]);
    let mut term = Term::start(sb, port, size, &[]);
    term.send("go\r");
    term.wait("回合進行中", |s| s.all().iter().any(|l| l.contains("working")));
    (term, stub)
}

/// 打 `hello world`，游標移到 `world` 之前。
fn type_and_move(term: &mut Term) {
    term.send("hello world");
    wait_input(term, &["hello world"]);
    term.send(&LEFT.repeat(5));
    std::thread::sleep(CYCLES);
}

/// AC-335-15：回合中移動的游標留到回合結束後；閒置時做同樣的操作是對照。
#[test]
fn the_caret_survives_the_turn() {
    let sb = Sandbox::new();
    let (mut term, stub) = busy(&sb, SIZE);
    type_and_move(&mut term);
    stub.release();
    term.wait_done(1);
    wait_input(&term, &["hello world"]);
    term.send("Z\r");
    assert_eq!(sent(&term, &stub, 2), "hello Zworld");
    term.wait_done(2);
    type_and_move(&mut term);
    term.send("Z\r");
    assert_eq!(sent(&term, &stub, 3), "hello Zworld");
}

/// AC-335-20：游標在第二列時 ↑ 只移動；到第一列後再按才取回排隊訊息。
#[test]
fn up_recalls_only_from_the_first_row() {
    let sb = Sandbox::new();
    let (mut term, stub) = busy(&sb, (30, 24));
    term.send("zzqueued\r");
    term.wait("排隊", |s| s.lines().iter().any(|l| l.contains("zzqueued")));
    term.send("aaaa bbbb cccc dddd eeee ffff gggg");
    wait_input(&term, &["aaaa bbbb cccc dddd eeee", "ffff gggg"]);
    term.send(UP);
    std::thread::sleep(CYCLES);
    term.send("Q");
    wait_input(&term, &["aaaa bbbbQ cccc dddd eeee", "ffff gggg"]);
    term.send(UP);
    term.wait("取回", |s| input(s).first().is_some_and(|l| l == "zzqueued"));
    stub.release();
}

/// AC-335-12：縮到放不下底部區後，游標標記不出現在端點與畫面上。
#[test]
fn no_marker_leaks_in_line_mode() {
    let sb = Sandbox::new();
    let (mut term, stub) = busy(&sb, SIZE);
    type_and_move(&mut term);
    term.resize((80, 3));
    std::thread::sleep(CYCLES);
    term.send("Z\r");
    std::thread::sleep(CYCLES);
    stub.release();
    let text = sent(&term, &stub, 2);
    assert!(text.contains("hello world") && text.contains('Z'), "{text:?}");
    assert!(!text.contains('\u{1b}') && !text.contains("[?"), "{text:?}");
    let screen = term.screen().all();
    assert!(!screen.iter().any(|l| l.contains("[?") || l.contains("^[")), "{screen:#?}");
}

/// D-377 的確認：含換行的草稿放回輸入列（hook 擋下）時，內部換行不送出。
#[test]
fn a_restored_multiline_draft_is_not_submitted() {
    let sb = Sandbox::new();
    install(&sb, &[hook_on_marker(&sb, &block("WHY"))]);
    let (stub, port) = Stub::start(Vec::new());
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("\x1b[200~BLOCK-ME\nbb\x1b[201~\r");
    wait_input(&term, &["BLOCK-ME", "bb"]);
    std::thread::sleep(CYCLES);
    assert!(stub.requests().is_empty());
    let hooked = std::fs::read_to_string(sb.path("inputs")).unwrap();
    // hook 的 `echo` 會把 JSON 裡的 `\n` 轉成換行，不能用行數算呼叫次數。
    assert_eq!(hooked.matches("hook_event_name").count(), 1, "{hooked}");
}
