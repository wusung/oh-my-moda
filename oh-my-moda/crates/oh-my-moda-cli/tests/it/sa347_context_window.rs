//! SA-347（FR-310-06、AC-310-05）：互動 `/context` 的視窗大小取自端點回報的模型上限。
#![cfg(unix)]

use crate::d124_support::Env;

/// 送出 `/context`，回傳這次的輸出；執行前後 stub 收到的對話請求數相同。
fn context(env: &Env, pty: &mut crate::d124_support::Pty) -> String {
    let before = env.request_count();
    let out = pty.command("/context", "最佳化建議");
    assert_eq!(env.request_count(), before, "/context 不得送出請求");
    out
}

/// 端點回報的視窗直接採用；切換模型後改用新模型的視窗。
#[test]
fn reported_window_follows_the_current_model() {
    let env = Env::with_windows(&[("claude-sonnet-4", 1_000_000), ("alt-model", 300_000)]);
    let mut pty = env.start(&[]);
    pty.turn("first-msg");
    let out = context(&env, &mut pty);
    assert!(out.contains("(1000000 tokens)"), "{out}");
    assert!(!out.contains("假設值"), "{out}");

    pty.command("/model alt-model", "Model switched to alt-model");
    let out = context(&env, &mut pty);
    assert!(out.contains("(300000 tokens)"), "{out}");
    assert!(!out.contains("假設值"), "{out}");
}

/// 對照組：端點沒有回報視窗時用 128,000，並註明是假設值。
#[test]
fn unreported_window_is_marked_as_assumed() {
    let env = Env::new();
    let mut pty = env.start(&[]);
    pty.turn("first-msg");
    let out = context(&env, &mut pty);
    assert!(out.contains("(128000 tokens)"), "{out}");
    assert!(out.contains("假設值：端點尚未回報"), "{out}");
}
