//! D-124：`/clear` 時每會話狀態的處理（名稱、用量、goal、狀態列、背景審查）與失敗路徑。
#![cfg(unix)]


use crate::d124_support::*;
use crate::d124_support;

fn name_of(env: &Env, id: &str) -> Option<String> {
    let record: serde_json::Value = serde_json::from_str(&env.read(&format!("{id}.json"))).unwrap();
    record["name"].as_str().map(str::to_string)
}

/// AC 4：`/clear <name>` 為舊對話命名（只改名稱），新對話沒有名稱。
#[test]
fn clear_with_name_labels_the_previous_conversation() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID], (30, 100));
    pty.turn("first-msg");
    let messages = env.read(&format!("{OLD_ID}.messages.jsonl"));
    let mut record: serde_json::Value = serde_json::from_str(&env.read(&format!("{OLD_ID}.json"))).unwrap();
    pty.clear("/clear release prep");

    record["name"] = "release prep".into();
    let after: serde_json::Value = serde_json::from_str(&env.read(&format!("{OLD_ID}.json"))).unwrap();
    assert_eq!(after, record);
    assert_eq!(env.read(&format!("{OLD_ID}.messages.jsonl")), messages);
    assert_eq!(name_of(&env, &env.other_session(&[OLD_ID])), None);
    pty.resume("release prep");
    pty.wait_for("─ release prep ─");
}

/// 對齊 Claude Code：不帶參數時新對話沿用 `--name` 設定的名稱；帶名稱時新對話沒有名稱。
#[test]
fn session_name_carries_over_unless_renamed() {
    let env = Env::new();
    let mut pty = env.start(&["--name", "work"]);
    let first = env.other_session(&[]);
    pty.clear("/clear");
    let second = env.other_session(&[&first]);
    assert_eq!(name_of(&env, &second).as_deref(), Some("work"));
    pty.clear("/clear done");
    let third = env.other_session(&[&first, &second]);
    assert_eq!(name_of(&env, &first).as_deref(), Some("work"));
    assert_eq!(name_of(&env, &second).as_deref(), Some("done"));
    assert_eq!(name_of(&env, &third), None);
}

/// 固定底部區（SA-210）啟用時：清畫面後重畫提示框，名稱、狀態列與請求都屬於新對話。
#[test]
fn fixed_bar_follows_the_new_conversation() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID, "--name", "work"], (30, 100));
    pty.wait_for("─ work ─");
    assert!(pty.text().contains("\x1b[1;24r"), "底部區未啟用：{}", pty.text());
    pty.turn("first-msg");
    let out = pty.command("/clear done", "\x1b[2J");
    let (_, after) = out.split_once("\x1b[2J").unwrap();
    let (bar, _) = after.split_once("❯ ").unwrap();
    assert!(bar.contains(&"─".repeat(100)), "新對話沒有名稱，上分隔線應整列為 ─：{after}");
    assert!(!after.contains("work ─"), "上分隔線仍顯示舊名稱：{after}");
    let new_id = env.other_session(&[OLD_ID]);
    pty.wait_until("狀態列切到新會話", || env.status()["session_id"] == new_id.as_str());
    pty.turn("second-msg");
    assert!(!env.last_request().contains("first-msg"));
    pty.resume("done");
    pty.wait_for("─ done ─");
}

/// AC 5：用量、花費、context 用量與狀態列歸零；goal 清除，舊會話續接後也不還原。
#[test]
fn usage_status_line_and_goal_are_reset() {
    let env = Env::new();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    pty.turn("first-msg");
    assert!(pty.usage_tokens() > (0, 0));
    pty.wait_until("狀態列用量", || env.status()["context_window"]["total_output_tokens"] == 1000);
    // stub 不是評估器：卡死保護停下後 goal 仍 active。
    pty.command("/goal d124 condition", "without tool use");
    let goal = pty.command("/goal", "Status:");
    assert!(goal.contains("Goal: d124 condition"), "{goal}");

    pty.clear("/clear");
    let new_id = env.other_session(&[OLD_ID]);
    pty.wait_until("狀態列切到新會話", || env.status()["session_id"] == new_id.as_str());
    let status = env.status();
    assert_eq!(status["context_window"]["total_output_tokens"], 0, "{status}");
    assert_eq!(status["cost"]["total_cost_usd"].as_f64(), Some(0.0), "{status}");
    assert!(status["transcript_path"].as_str().unwrap().contains(&new_id), "{status}");
    assert_eq!(pty.usage_tokens(), (0, 0));
    let usage = pty.command("/cost", "Prompt cache");
    assert!(usage.contains("$0.0000（估算"), "{usage}");
    let context = pty.command("/context all", "逐項明細");
    assert!(!context.contains("使用者訊息 #1"), "{context}");
    pty.command("/goal", "No goal set.");

    pty.resume("first-msg");
    pty.command("/goal", "No goal set.");
}

/// AC 7：新會話建立失敗 → 顯示錯誤、留在原會話，之後的訊息仍寫進原會話。
#[test]
fn failure_stays_in_the_current_conversation() {
    let env = Env::new();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    pty.turn("first-msg");
    // 會話目錄位置暫時變成一般檔案：任何建立都會失敗（唯讀目錄會被 ensure_dir_700 改回可寫）。
    let (dir, aside) = (env.path("sessions"), env.path("sessions-aside"));
    std::fs::rename(&dir, &aside).unwrap();
    std::fs::write(&dir, "").unwrap();
    let out = pty.command("/clear lost", "could not start a new conversation");
    assert!(!out.contains("\x1b[2J"), "失敗時不清畫面：{out}");
    std::fs::remove_file(&dir).unwrap();
    std::fs::rename(&aside, &dir).unwrap();

    pty.turn("run-env second-msg");
    assert!(env.last_request().contains("first-msg"));
    assert_eq!(env.session_ids(), [OLD_ID]);
    assert_eq!(name_of(&env, OLD_ID), None);
    assert!(env.read(&format!("{OLD_ID}.messages.jsonl")).contains("second-msg"));
    assert_eq!(env.tool_ids(), [OLD_ID]);
}

/// 原對話是空的時候也能切換。
#[test]
fn clear_on_an_empty_conversation() {
    let env = Env::new();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    pty.clear("/clear");
    pty.turn("only-msg");
    let new_id = env.other_session(&[OLD_ID]);
    assert!(env.read(&format!("{new_id}.messages.jsonl")).contains("only-msg"));
    assert_eq!(env.read(&format!("{OLD_ID}.messages.jsonl")), "");
}

/// `--no-session-persistence`：清空上下文且不寫任何會話檔。
#[test]
fn no_persistence_clears_without_writing_files() {
    let env = Env::new();
    let mut pty = env.start(&["--no-session-persistence"]);
    pty.turn("first-msg");
    pty.turn("second-msg");
    // 對照（D-316）：清除前第二回合確實含第一回合，否則下面「不含」的斷言是空驗。
    assert!(env.last_request().contains("first-msg"), "{}", env.last_request());
    pty.clear("/clear some-name");
    pty.turn("second-msg");
    assert!(!env.last_request().contains("first-msg"));
    let files: Vec<_> = std::fs::read_dir(env.path("sessions")).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    assert!(files.is_empty(), "{files:?}");
}

/// 前一段對話開始的背景審查：結果顯示給使用者，不送進新對話。
#[test]
fn background_review_does_not_leak_into_the_new_conversation() {
    let env = Env::new();
    env.init_repo();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    pty.command("/code-review", "Running in the background");
    pty.wait_until("審查請求", || env.review_started());
    pty.clear("/clear");
    env.release_reviews();
    pty.wait_for("not added to this one");
    pty.wait_for("D124-FINDING"); // 其中的 OSC 序列已移除（D-181）
    assert!(!pty.text().contains("D124-TITLE"), "{}", pty.text());
    pty.turn("second-msg");
    assert_eq!(env.request_count(), 1, "審查結果不得觸發主模型回合");
    let request = env.last_request();
    assert!(!request.contains("D124-FINDING") && !request.contains("task-notification"), "{request}");
}

/// `/teleport` 走同一條切換路徑：工具與 hook 用目標會話的 ID。
#[test]
fn teleport_uses_the_same_switch() {
    let env = Env::new();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    pty.turn("first-msg");
    pty.clear("/clear");
    pty.command(&format!("/teleport {OLD_ID}"), "已傳送至會話");
    pty.turn("run-env back");
    assert!(env.last_request().contains("first-msg"));
    assert_eq!(env.tool_ids(), [OLD_ID]);
    assert_eq!(env.hook_ids(), [OLD_ID]);
    pty.wait_until("狀態列切到目標會話", || env.status()["session_id"] == OLD_ID);
    assert!(pty.usage_tokens() > (0, 0));
}

#[test]
fn help_lists_clear_and_aliases() {
    let env = Env::new();
    let mut pty = env.start(&[]);
    let help = pty.command("/help", "/usage - ");
    let line = help.lines().find(|l| l.contains("/clear [name]")).unwrap_or_default();
    assert!(line.contains("/reset") && line.contains("/new") && line.contains("/resume"), "{help}");
}
