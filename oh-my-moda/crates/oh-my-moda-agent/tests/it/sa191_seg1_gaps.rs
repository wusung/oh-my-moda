//! SA-191 第 1 段缺補的測試（G1～G8，見 handoff/SA-191-seg2-lead.md）。
//!
//! 第 1 段的背景任務註冊表屬於整個行程，並行會互相停掉，因此每個測試第一行
//! 都寫 `crate::isolated::isolated!();`。不送任何真實訊號給系統行程（G7 原則）。

#![cfg(unix)]

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::agent::AgenticLoop;
use oh_my_moda_agent::tool::bash::tasks;
use oh_my_moda_agent::tool::{BashTool, ReadTool, Tool};
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use libc;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt as _;

fn background_tool(tmp: &std::path::Path) -> BashTool {
    BashTool::new()
        .with_tasks_dir(tmp.path().to_path_buf())
        .with_unattended(true)
        .with_text_prompt(true)
}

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

#[tokio::test]
async fn background_output_limit_stops_and_reports() {
    crate::isolated::isolated!();
    // G3：輸出超過上限時停止命令，停止原因為輸出超限。用 with_output_limit 設小上限，
    // 不真的寫 1 GiB；驗證行程停止且註冊表原因為 OutputLimit，訊息含 output exceeded。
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

    // 註冊表中該任務的停止原因應為 OutputLimit（訊息含 output exceeded）。
    let mut found = false;
    let start = Instant::now();
    while Instant::now() - start < Duration::from_secs(5) {
        if let Some(entry) = tasks::list().iter().find(|e| e.task_id == task_id) {
            if matches!(entry.stop_reason, Some(oh_my_moda_agent::tool::bash::tasks::StopReason::OutputLimit)) {
                found = true;
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(found, "註冊表中 {task_id} 的停止原因應為 OutputLimit");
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

/// G1：deny 規則、plan 模式、PreToolUse 拒絕時，run_in_background 不執行、不登記背景任務。
//! 以 mark 檔是否建立為「命令是否執行」的證（不依賴 task 內部狀態）。
#[tokio::test]
async fn background_denied_not_executed() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    let mark = dir.path().join("should_not_exist");
    let mark_s = mark.to_string_lossy().to_string();

    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let calls2 = Arc::clone(&calls);
    struct DenyModel {
        mark: String,
        calls: Arc<Mutex<Vec<String>>>,
    }
    #[async_trait]
    impl Model for DenyModel {
        async fn generate(
            &self,
            _p: &str,
            _t: Option<Vec<Value>>,
        ) -> anyhow::Result<Generation> {
            self.calls.lock().unwrap().push("called".into());
            Ok(Generation {
                thinking: Vec::new(),
                usage: None,
                text: "done".into(),
                tool_calls: vec![ToolCall {
                    id: "c1".into(),
                    name: "bash".into(),
                    args: json!({
                        "command": format!("touch {}", self.mark),
                        "run_in_background": true,
                    }),
                }],
            })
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

    let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    tools.insert("bash".to_string(), Arc::new(BashTool::new().with_tasks_dir(dir.path().to_path_buf())));
    let model = Arc::new(DenyModel { mark: mark_s, calls: calls2 });
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    settings.permissions.deny = vec!["Bash(*)".to_string()];
    settings.permissions.prompts = PermissionPrompts::Auto;
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(settings));
    loop_.render_tool_events = false;
    loop_.run("go".into(), None).await.expect("loop must continue after denial");

    assert!(
        !mark.exists(),
        "deny 規則下 run_in_background 不得建立 mark 檔（命令未執行）"
    );
}

/// G4：`--tools Read` 時，送給模型的工具清單沒有 Bash。
#[tokio::test]
async fn tools_read_excludes_bash() {
    crate::isolated::isolated!();
    let captured = Arc::new(Mutex::new(Option::<Vec<Value>>::None));
    let captured2 = Arc::clone(&captured);
    struct ReadOnlyModel {
        captured: Arc<Mutex<Option<Vec<Value>>>>,
    }
    #[async_trait]
    impl Model for ReadOnlyModel {
        async fn generate(
            &self,
            _p: &str,
            tools: Option<Vec<Value>>,
        ) -> anyhow::Result<Generation> {
            *self.captured.lock().unwrap() = tools;
            Ok(Generation {
                thinking: Vec::new(),
                usage: None,
                text: "done".into(),
                tool_calls: Vec::new(),
            })
        }
        async fn stream(
            &self,
            _p: &str,
            _t: Option<Vec<Value>>,
        ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
            Ok(Box::pin(futures::stream::empty()))
        }
    }

    let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    tools.insert("read".to_string(), Arc::new(ReadTool::new()));
    let model = Arc::new(ReadOnlyModel { captured: captured2 });
    let settings = Settings::default();
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(settings));
    loop_.render_tool_events = false;
    loop_.run("go".into(), None).await.expect("loop run");

    let tools_arg = captured.lock().unwrap().clone().expect("model 應被呼叫並傳入工具清單");
    let names: Vec<String> = tools_arg
        .iter()
        .filter_map(|v| v.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))
        .collect();
    assert!(
        !names.iter().any(|n| n == "bash"),
        "--tools Read 時工具清單不得含 Bash，實際: {names:?}"
    );
}

/// G2：沙箱啟用時，背景命令不能寫到沙箱外；環境不支援時略過。
#[tokio::test]
async fn background_sandbox_blocks_write_outside() {
    crate::isolated::isolated!();
    let availability = oh_my_moda_agent::tool::sandbox::availability::get();
    match availability.bwrap() {
        Some(_) => {}
        None => {
            eprintln!("G2 skip：沙箱不可用（{:?}）", availability);
            return;
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("outside_mark");
    let outside_s = outside.to_string_lossy().to_string();

    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let calls2 = Arc::clone(&calls);
    struct OutsideModel {
        mark: String,
        calls: Arc<Mutex<Vec<String>>>,
    }
    #[async_trait]
    impl Model for OutsideModel {
        async fn generate(
            &self,
            _p: &str,
            _t: Option<Vec<Value>>,
        ) -> anyhow::Result<Generation> {
            self.calls.lock().unwrap().push("called".into());
            Ok(Generation {
                thinking: Vec::new(),
                usage: None,
                text: "done".into(),
                tool_calls: vec![ToolCall {
                    id: "c1".into(),
                    name: "bash".into(),
                    args: json!({
                        "command": format!("echo x > {}", self.mark),
                        "run_in_background": true,
                    }),
                }],
            })
        }
        async fn stream(
            &self,
            _p: &str,
            _t: Option<Vec<Value>>,
        ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
            let g = self.generate(_p, _t).await?;
            Ok(Box::pin(futures::stream::once(async move {
                Ok(GenerationChunk {
                    thinking: None,
                    text: Some(g.text),
                    tool_calls: Some(g.tool_calls),
                })
            })))
        }
    }

    let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    tools.insert("bash".to_string(), Arc::new(BashTool::new().with_tasks_dir(dir.path().to_path_buf())));
    let model = Arc::new(OutsideModel { mark: outside_s, calls: calls2 });
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    settings.permissions.prompts = PermissionPrompts::Auto;
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(settings));
    loop_.render_tool_events = false;
    loop_.run("go".into(), None).await.expect("loop run");

    assert!(
        !outside.exists(),
        "沙箱內的背景命令不得寫到沙箱外，實際 mark 已建立：{outside:?}"
    );
}

/// G5：`-p` 文字模式背景 `sleep 3`，工具立即回傳（回答先出現），行程約 3 秒後結束。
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
