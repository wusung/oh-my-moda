//! SA-191 第 1 段缺補的測試（G1～G8，見 handoff/SA-191-seg2-lead.md）。
//!
//! 第 1 段的背景任務註冊表屬於整個行程，並行會互相停掉，因此每個測試第一行
//! 都寫 `crate::isolated::isolated!();`。不送任何真實訊號給系統行程（G7 原則）。
//!
//! G4、G5、G6 的 cli 端測試（--tools Read、-p、SIGTERM 離開）放在
//! `oh-my-moda-cli/tests/it/sa191_seg1_gaps.rs`；G2 沙箱測試亦同。

#![cfg(unix)]

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_agent::plan_mode::PlanModeState;
use oh_my_moda_agent::tool::bash::tasks;
use oh_my_moda_agent::tool::{BashTool, Tool};
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use libc;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 讀輸出檔的第一行（行程編號），最多等待 `wait`。
async fn first_line(output_file: &Path, wait: Duration) -> String {
    let start = Instant::now();
    let mut interval = tokio::time::interval(Duration::from_millis(100));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    while Instant::now() - start < wait {
        interval.tick().await;
        if let Ok(content) = fs::read_to_string(output_file) {
            if let Some(line) = content.lines().next() {
                return line.trim().to_string();
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    String::new()
}

fn make_tool(dir: &std::path::Path) -> BashTool {
    BashTool::new()
        .with_tasks_dir(dir.to_path_buf())
        .with_unattended(true)
        .with_text_prompt(true)
}

/// G3：輸出超過上限時停止命令，停止原因為輸出超限。用 with_output_limit 設小上限，
// 不真的寫 1 GiB；驗證行程停止、輸出檔小於 1 MB、註冊表停止原因為 OutputLimit。
#[tokio::test]
async fn background_output_limit_stops_command() {
    crate::isolated::isolated!();
    let tmp = tempfile::tempdir().unwrap();
    let tool = BashTool::new()
        .with_tasks_dir(tmp.path().to_path_buf())
        .with_unattended(true)
        .with_text_prompt(true)
        .with_output_limit(256); // 小上限，yes 會立即超過

    let result = tool
        .invoke(json!({
            "command": "echo $$; yes",
            "run_in_background": true,
            "timeout": 60000,
        }))
        .await;
    assert!(result.is_ok(), "expected ok, got {result:?}");
    let value = result.unwrap();
    let task_id = value.get("task_id").and_then(|v| v.as_str()).expect("task_id 缺失");
    let output_file = value.get("output_file").and_then(|v| v.as_str()).expect("output_file 缺失");

    // 讀出 shell 行程編號，等它因輸出超限被停止（kill 0 查不到即為停止）。
    let pid_str = first_line(Path::new(output_file), Duration::from_secs(10)).await;
    let pid: i32 = pid_str.parse().expect("應能從輸出檔讀出行程編號");
    assert!(pid > 1, "行程編號應大於 1，實際: {pid}");

    let mut last_alive = false;
    let start = Instant::now();
    while Instant::now() - start < Duration::from_secs(10) {
        last_alive = unsafe { libc::kill(pid, 0) == 0 };
        if !last_alive {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(!last_alive, "命令 {pid} 應因輸出超限而停止");

    // 輸出檔不應無限增長（不真的寫 1 GiB）。
    let size = fs::metadata(Path::new(output_file)).map(|m| m.len()).unwrap_or(0);
    assert!(
        size < 1_000_000,
        "輸出檔應被上限截斷，實際 {size} bytes"
    );

    // 註冊表中該任務的停止原因文字應為「輸出超過 1 GiB 上限，已停止命令」。
    let mut found = false;
    let start = Instant::now();
    while Instant::now() - start < Duration::from_secs(5) {
        if let Some(reason) = tasks::stop_reason_text(task_id) {
            if reason.contains("輸出超過") {
                found = true;
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(found, "註冊表中 {task_id} 的停止原因應為 OutputLimit，實際未出現");
}

/// G3 補：模型參數帶 `output_limit_bytes` 時沒有作用（上限不從模型參數讀）。
// 傳 1024，輸出約 10 KB 的命令仍正常結束。
#[tokio::test]
async fn background_output_limit_ignores_model_param() {
    crate::isolated::isolated!();
    let tmp = tempfile::tempdir().unwrap();
    let tool = BashTool::new()
        .with_tasks_dir(tmp.path().to_path_buf())
        .with_unattended(true)
        .with_text_prompt(true);

    let result = tool
        .invoke(json!({
            "command": "echo $$; head -c 10000 /dev/zero | tr '\\0' 'x'; echo done",
            "run_in_background": true,
            "timeout": 60000,
            "output_limit_bytes": 1024,
        }))
        .await;
    assert!(result.is_ok(), "expected ok, got {result:?}");
    let value = result.unwrap();
    let output_file = value.get("output_file").and_then(|v| v.as_str()).expect("output_file 缺失");

    // 命令應正常完成，輸出檔含 done（模型參數的 output_limit_bytes 沒作用）。
    let start = Instant::now();
    let mut ok = false;
    while Instant::now() - start < Duration::from_secs(10) {
        if let Ok(content) = fs::read_to_string(Path::new(output_file)) {
            if content.contains("done\n") {
                ok = true;
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(ok, "模型參數 output_limit_bytes 不得阻止正常輸出，輸出檔應含 done");
}

/// 假模型：第一次 generate 回工具呼叫（觸發 run_in_background），之後回純文字，
// 讓迴圈能自然結束。
struct OnceToolModel {
    mark: String,
    calls: Mutex<usize>,
}
#[async_trait]
impl Model for OnceToolModel {
    async fn generate(
        &self,
        _p: &str,
        _t: Option<Vec<Value>>,
    ) -> anyhow::Result<Generation> {
        let n = self.calls.lock().unwrap().clone();
        *self.calls.lock().unwrap() = n + 1;
        if n == 0 {
            Ok(Generation {
                thinking: Vec::new(),
                usage: None,
                text: String::new(),
                tool_calls: vec![ToolCall {
                    id: "c1".into(),
                    name: "bash".into(),
                    args: json!({
                        "command": format!("touch {}", self.mark),
                        "run_in_background": true,
                    }),
                }],
            })
        } else {
            Ok(Generation {
                thinking: Vec::new(),
                usage: None,
                text: "done".into(),
                tool_calls: Vec::new(),
            })
        }
    }
    async fn stream(
        &self,
        p: &str,
        t: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        let g = self.generate(p, t).await?;
        Ok(Box::pin(futures::stream::once(async move {
            Ok(GenerationChunk {
                thinking: None,
                text: Some(g.text),
                tool_calls: Some(g.tool_calls),
            })
        })))
    }
}

/// 設定 event_sink，收集送回模型的 tool_result 事件；run 後取回。
fn collect_tool_results(loop_: &mut AgenticLoop) -> Arc<Mutex<Vec<Value>>> {
    let tool_results: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let tr2 = Arc::clone(&tool_results);
    loop_.event_sink = Some(Box::new(move |ev: Value| {
        if ev["type"] == "user"
            && ev["message"]["content"][0]["type"] == "tool_result"
        {
            tr2.lock().unwrap().push(ev["message"]["content"][0].clone());
        }
    }));
    tool_results
}

/// 檢查拒絕結果：一筆 tool_result、is_error 為 true、內容不含 task_id。
fn assert_denied_tool_result(results: &[Value]) {
    assert!(
        !results.is_empty(),
        "應產生一筆 tool_result 事件，實際: {results:?}"
    );
    let r = &results[0];
    assert_eq!(r["is_error"], json!(true), "denied tool_result 應標 is_error：{r:?}");
    assert!(
        !r["content"].to_string().contains("task_id"),
        "denied tool_result 不得含 task_id：{r:?}"
    );
}

/// G1（deny）：deny 規則下 run_in_background 不執行、不登記背景任務，
// 且送回模型的 tool_result 為錯誤、不含 task_id。
#[tokio::test]
async fn background_denied_not_executed() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    let mark = dir.path().join("should_not_exist");
    let mark_s = mark.to_string_lossy().to_string();

    let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    tools.insert("bash".to_string(), Arc::new(make_tool(dir.path())));
    let model = Arc::new(OnceToolModel { mark: mark_s, calls: Mutex::new(0) });
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    settings.permissions.deny = vec!["Bash(*)".to_string()];
    settings.permissions.prompts = PermissionPrompts::Auto;
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(settings));
    loop_.render_tool_events = false;
    let tool_results = collect_tool_results(&mut loop_);
    loop_.run("go".into(), None).await.expect("loop must continue after denial");

    // 再等 1 秒，確認背景命令沒有延遲建立 mark 檔。
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(
        !mark.exists(),
        "deny 規則下 run_in_background 不得建立 mark 檔（命令未執行）"
    );
    assert_denied_tool_result(&tool_results.lock().unwrap().clone());
}

/// G1（plan mode）：plan 模式下 run_in_background 不執行，結果不含 task_id。
#[tokio::test]
async fn background_plan_mode_not_executed() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    let mark = dir.path().join("should_not_exist_plan");
    let mark_s = mark.to_string_lossy().to_string();

    let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    tools.insert("bash".to_string(), Arc::new(make_tool(dir.path())));
    let model = Arc::new(OnceToolModel { mark: mark_s, calls: Mutex::new(0) });
    let mut settings = Settings::default();
    // bypass 本身不拒絕；被拒只可能來自 plan 模式。prompts=Deny 讓 plan 的詢問被直接拒絕。
    settings.permissions.mode = PermissionMode::BypassPermissions;
    settings.permissions.prompts = PermissionPrompts::Deny;
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(settings));
    loop_.plan_mode = PlanModeState::new(PermissionMode::Plan);
    loop_.render_tool_events = false;
    let tool_results = collect_tool_results(&mut loop_);
    loop_.run("go".into(), None).await.expect("loop must continue after plan denial");

    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(
        !mark.exists(),
        "plan 模式下 run_in_background 不得建立 mark 檔（命令未執行）"
    );
    let results = tool_results.lock().unwrap().clone();
    assert_denied_tool_result(&results);
}

/// G1（PreToolUse hook）：PreToolUse hook 拒絕時 run_in_background 不執行，
// 結果不含 task_id。
#[tokio::test]
async fn background_pretooluse_hook_not_executed() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    let mark = dir.path().join("should_not_exist_hook");
    let mark_s = mark.to_string_lossy().to_string();

    let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    tools.insert("bash".to_string(), Arc::new(make_tool(dir.path())));
    let model = Arc::new(OnceToolModel { mark: mark_s, calls: Mutex::new(0) });
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    settings.permissions.prompts = PermissionPrompts::Auto;
    let hooks = vec![oh_my_moda_config::settings::HookCommand {
        kind: "command".to_string(),
        command: "echo blocked >&2; exit 2".to_string(),
        ..Default::default()
    }];
    settings
        .hooks
        .hooks
        .insert("PreToolUse".to_string(), vec![oh_my_moda_config::settings::HookMatcher { matcher: "*".to_string(), hooks }]);
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(settings));
    loop_.render_tool_events = false;
    let tool_results = collect_tool_results(&mut loop_);
    loop_.run("go".into(), None).await.expect("loop must continue after PreToolUse hook");

    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(
        !mark.exists(),
        "PreToolUse hook 拒絕時 run_in_background 不得建立 mark 檔（命令未執行）"
    );
    let results = tool_results.lock().unwrap().clone();
    assert_denied_tool_result(&results);
    let r = &results[0];
    assert!(
        r["content"].as_str().unwrap_or("").starts_with("Hook denied tool bash"),
        "PreToolUse 拒絕訊息應以 Hook denied tool bash 開頭：{r:?}"
    );
}

#[tokio::test]
async fn stop_all_with_no_tasks_returns_quickly() {
    crate::isolated::isolated!();
    // G6：沒有背景任務時，stop_all 應在 1 秒內返回（不掛起、不送訊號到無關行程）。
    let start = Instant::now();
    tasks::stop_all().await;
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_secs(1),
        "stop_all 無任務時應在 1 秒內返回，實際 {elapsed:?}"
    );
}

/// G5（agent 層，-p 文字模式背景 sleep 3 立即回傳）。
#[tokio::test]
async fn background_text_prompt_returns_immediately() {
    crate::isolated::isolated!();
    let tmp = tempfile::tempdir().unwrap();
    let tool = BashTool::new()
        .with_tasks_dir(tmp.path().to_path_buf())
        .with_unattended(true)
        .with_text_prompt(true);

    let start = Instant::now();
    let result = tool
        .invoke(json!({
            "command": "sleep 3",
            "run_in_background": true,
            "timeout": 60000,
        }))
        .await;
    let elapsed = start.elapsed();
    assert!(result.is_ok(), "expected ok, got {result:?}");
    // 工具應立即回傳，不等候 sleep 3 結束（回答先出現）。
    assert!(
        elapsed < Duration::from_secs(2),
        "背景命令應立即回傳，實際耗時 {elapsed:?}"
    );
    let value = result.unwrap();
    let task_id = value.get("task_id").and_then(|v| v.as_str()).expect("task_id 缺失");
    assert!(!task_id.is_empty(), "task_id 不應為空");
}
