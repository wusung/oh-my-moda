use super::*;
use crate::history::{HistoryToolCall, read_history};
use serde_json::json;

fn recorder() -> (tempfile::TempDir, HistoryRecorder) {
    let dir = tempfile::tempdir().unwrap();
    let recorder = HistoryRecorder::open(dir.path().join("s.messages.jsonl"), Vec::new());
    recorder.begin_turn(&["go".into()]);
    recorder.record(HistoryEntry::User { text: "go".into() });
    (dir, recorder)
}

fn assistant(text: &str, ids: &[&str]) -> HistoryEntry {
    let call = |id: &&str| HistoryToolCall { id: id.to_string(), name: "bash".into(), arguments: json!({}) };
    HistoryEntry::Assistant { text: text.into(), usage: None, tool_calls: ids.iter().map(call).collect(), thinking: Vec::new() }
}

fn result(id: &str, content: &str, is_error: bool) -> HistoryEntry {
    HistoryEntry::ToolResult { tool_call_id: id.into(), content: content.into(), is_error }
}

fn injected(text: &str) -> HistoryEntry {
    HistoryEntry::Injected { text: text.into() }
}

fn text_delta(text: &str) -> Value {
    json!({"type": "content_block_delta", "index": 1, "delta": {"type": "text_delta", "text": text}})
}

/// 收尾後 `go` 之後的內容；檔案與記憶體必須相同。
fn finished(dir: &tempfile::TempDir, recorder: &HistoryRecorder) -> Vec<HistoryEntry> {
    recorder.finish_interrupted();
    let entries = recorder.snapshot();
    assert_eq!(read_history(&dir.path().join("s.messages.jsonl")).unwrap(), entries);
    recorder.finish_interrupted();
    assert_eq!(recorder.snapshot().len(), entries.len(), "重複收尾不得再加");
    entries[1..].to_vec()
}

#[test]
fn separates_finished_running_and_skipped_calls() {
    let (dir, recorder) = recorder();
    recorder.record(assistant("", &["a", "b", "c"]));
    recorder.tool_started("a");
    recorder.record(result("a", "ok", false));
    recorder.tool_started("b");
    let expected = [
        assistant("", &["a", "b", "c"]),
        result("a", "ok", false),
        result("b", RUNNING, true),
        result("c", SKIPPED, true),
        injected(INTERRUPTED_TOOL_USE),
    ];
    assert_eq!(finished(&dir, &recorder), expected);
}

/// 前一個工具已完成、下一個還在等核准：兩者都不是「執行到一半」。
#[test]
fn waiting_call_after_a_finished_one_is_skipped() {
    let (dir, recorder) = recorder();
    recorder.record(assistant("", &["a", "b"]));
    recorder.tool_started("a");
    recorder.record(result("a", "ok", false));
    assert_eq!(finished(&dir, &recorder)[2..], [result("b", SKIPPED, true), injected(INTERRUPTED_TOOL_USE)]);
}

/// 重試重新開始一則訊息時，上一次收到的不算。
#[test]
fn keeps_only_the_latest_attempt() {
    let (dir, recorder) = recorder();
    for event in [json!({"type": "message_start"}), text_delta("lost"), json!({"type": "message_start"}), text_delta("kept")] {
        recorder.observe_reply(&event);
    }
    assert_eq!(finished(&dir, &recorder), [assistant("kept", &[]), injected(INTERRUPTED)]);
}

/// D-109：模型呼叫失敗後才被中斷，已放棄的文字不得出現。
#[test]
fn failed_reply_is_not_kept() {
    let (dir, recorder) = recorder();
    recorder.observe_reply(&text_delta("abandoned"));
    recorder.reply_finished(None);
    assert_eq!(finished(&dir, &recorder), [injected(INTERRUPTED)]);
}

/// 回覆已收完、還在執行 Stop hook 時中斷：保留一次；寫入歷史之後中斷也只有一次。
#[test]
fn complete_reply_is_kept_once() {
    for already_recorded in [false, true] {
        let (dir, recorder) = recorder();
        recorder.observe_reply(&text_delta("answer"));
        let reply = Generation { text: "answer".into(), ..Default::default() };
        recorder.reply_finished(Some(&reply));
        if already_recorded {
            recorder.record_assistant(&reply);
        }
        assert_eq!(finished(&dir, &recorder), [assistant("answer", &[]), injected(INTERRUPTED)]);
    }
}

/// 只有收完且有簽章的 thinking 會留下（D-089）。
#[test]
fn only_signed_and_closed_thinking_is_kept() {
    let (_dir, recorder) = recorder();
    let block = |i: u64, signature: &str| json!({"type": "content_block_start", "index": i,
        "content_block": {"type": "thinking", "thinking": format!("t{i}"), "signature": signature}});
    let stop = |i: u64| json!({"type": "content_block_stop", "index": i});
    for event in [block(0, "sig"), stop(0), text_delta("x"), block(2, ""), stop(2), block(3, "sig")] {
        recorder.observe_reply(&event);
    }
    recorder.finish_interrupted();
    let HistoryEntry::Assistant { thinking, .. } = &recorder.snapshot()[1] else { panic!() };
    assert_eq!(*thinking, [ThinkingBlock::Thinking { thinking: "t0".into(), signature: "sig".into() }]);
}

/// 使用者訊息寫入歷史之前就中斷：補上還沒寫入的訊息；一個回合可有多則（D-198）。
#[test]
fn prompts_are_kept_when_interrupted_before_they_were_recorded() {
    let user = |text: &str| HistoryEntry::User { text: text.into() };
    for recorded in 0..=2 {
        let dir = tempfile::tempdir().unwrap();
        let recorder = HistoryRecorder::open(dir.path().join("s.messages.jsonl"), vec![user("earlier")]);
        recorder.begin_turn(&["m1".into(), "m2".into()]);
        ["m1", "m2"].iter().take(recorded).for_each(|text| recorder.record(user(text)));
        recorder.finish_interrupted();
        assert_eq!(recorder.snapshot(), [user("earlier"), user("m1"), user("m2"), injected(INTERRUPTED)], "{recorded}");
    }
}

/// 技能已載入但內容還沒送出：內容在工具結果之後、說明之前。
#[test]
fn loaded_skill_content_is_kept() {
    let (dir, recorder) = recorder();
    recorder.record(assistant("", &["a", "b"]));
    recorder.tool_started("a");
    recorder.skill_loaded(SkillLaunch { name: "s".into(), args: String::new(), content: "skill body".into() });
    recorder.record(result("a", "Launching skill: s", false));
    let expected = [result("b", SKIPPED, true), injected("skill body"), injected(INTERRUPTED_TOOL_USE)];
    assert_eq!(finished(&dir, &recorder)[2..], expected);
}

/// 中斷時，已完成者保留真正結果；執行中為 RUNNING、未開始者為 SKIPPED。
#[test]
fn interrupted_batch_keeps_finished_results() {
    let (dir, recorder) = recorder();
    recorder.record(assistant("", &["a", "b", "c"]));
    recorder.tool_started("a");
    recorder.tool_finished("a", "ok", false);
    recorder.record(result("a", "ok", false));
    recorder.tool_started("b");
    let expected = [
        assistant("", &["a", "b", "c"]),
        result("a", "ok", false),
        result("b", RUNNING, true),
        result("c", SKIPPED, true),
        injected(INTERRUPTED_TOOL_USE),
    ];
    assert_eq!(finished(&dir, &recorder), expected);
}

/// FR-310-25：放棄停在開始壓縮的回合，歷史與檔案不變；對照：不放棄時照常寫入訊息與說明。
#[test]
fn a_turn_stopped_while_compacting_can_be_discarded() {
    let (dir, recorder) = recorder();
    recorder.discard_turn();
    let file = dir.path().join("s.messages.jsonl");
    let before = std::fs::read(&file).unwrap();

    recorder.set_compacting_at_start(true);
    assert!(!recorder.compacting_at_start(), "沒有進行中的回合");
    recorder.begin_turn(&["next".to_string()]);
    assert!(!recorder.compacting_at_start(), "新的回合從頭開始");
    recorder.set_compacting_at_start(true);
    assert!(recorder.compacting_at_start());
    recorder.discard_turn();
    assert!(!recorder.compacting_at_start());
    recorder.finish_interrupted();
    assert_eq!(std::fs::read(&file).unwrap(), before);

    recorder.begin_turn(&["next".to_string()]);
    recorder.set_compacting_at_start(true);
    assert_eq!(finished(&dir, &recorder), [HistoryEntry::User { text: "next".into() }, injected(INTERRUPTED)]);
    assert!(!recorder.compacting_at_start());
}
