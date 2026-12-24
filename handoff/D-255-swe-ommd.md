# D-255（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-255（Low）：遠端控制模式把同一次工具呼叫登記兩次，第 2 次相同呼叫就中止。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-255-swe-ommd`（分支 `D-255-swe-ommd`，已建好）。

## 需求
- 同一次工具呼叫只登記一次；`run` 與 `run_streaming` 都在第 3 次連續相同呼叫時中止。
- `OMMD_NO_PROGRESS_LIMIT` 在兩種模式效果相同。
- 不做：hook 攔截路徑的測試；不把工具接進遠端控制模式。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 2 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-255-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/tests/d255_no_progress_once.rs`
```
//! D-255：`run` 與 `run_streaming` 對同一次工具呼叫只登記一次，在同樣的次數判定沒有進展。

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::any::Any;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// 每次都回同一個工具呼叫。
struct RepeatingModel {
    tool: &'static str,
    requests: AtomicUsize,
}

#[async_trait]
impl Model for RepeatingModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        self.requests.fetch_add(1, Ordering::SeqCst);
        let call = ToolCall { id: "call_1".to_string(), name: self.tool.to_string(), args: json!({"command": "touch x"}) };
        Ok(Generation { thinking: Vec::new(), usage: None, text: "ok".to_string(), tool_calls: vec![call] })
    }

    async fn stream(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        let g = self.generate(prompt, tools).await?;
        let chunk = GenerationChunk { thinking: None, text: Some(g.text), tool_calls: Some(g.tool_calls) };
        Ok(Box::pin(futures::stream::once(async move { Ok(chunk) })))
    }
}

/// 只計算執行次數，不執行命令。
#[derive(Default)]
struct CountingBash(AtomicUsize);

#[async_trait]
impl Tool for CountingBash {
    fn name(&self) -> String {
        "bash".to_string()
    }
    fn description(&self) -> String {
        "counts calls".to_string()
    }
    fn input_schema(&self) -> Value {
        json!({"type": "object", "properties": {"command": {"type": "string"}}, "required": ["command"]})
    }
    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(json!("done"))
    }
    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

struct Case {
    label: &'static str,
    tool: &'static str,
    mode: PermissionMode,
    deny: bool,
    executes: bool,
}

/// 執行到中止；回傳（模型請求數，工具執行次數，串流回報的工具結果數）。
async fn run_until_abort(case: &Case, streaming: bool) -> (usize, usize, usize) {
    let mut settings = Settings::default();
    settings.permissions.mode = case.mode.clone();
    settings.permissions.prompts = PermissionPrompts::Deny;
    if case.deny {
        settings.permissions.deny = vec!["bash".to_string()];
    }
    let model = Arc::new(RepeatingModel { tool: case.tool, requests: AtomicUsize::new(0) });
    let bash = Arc::new(CountingBash::default());
    let tools = HashMap::from([("bash".to_string(), bash.clone() as Arc<dyn Tool>)]);
    let mut agent = AgenticLoop::new(model.clone(), tools, Arc::new(settings));
    agent.render_tool_events = false;
    let chunks = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = chunks.clone();
    let result = if streaming {
        let callback = move |s: String| -> Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
            let sink = sink.clone();
            Box::pin(async move { sink.lock().unwrap().push(s) })
        };
        agent.run_streaming("go".to_string(), None, callback).await
    } else {
        agent.run("go".to_string(), None).await
    };
    assert!(result.is_err(), "{}：重複呼叫應中止", case.label);
    let is_result = |c: &&String| c.contains("TOOL_CALL_ID:") || c.contains("TOOL_CALL_ERROR:");
    let results = chunks.lock().unwrap().iter().filter(is_result).count();
    (model.requests.load(Ordering::SeqCst), bash.0.load(Ordering::SeqCst), results)
}

/// 上限取自行程環境變數，所以全部情況放在同一個測試依序執行。
#[tokio::test]
async fn both_modes_abort_on_the_same_repeated_call() {
    let cases = [
        Case { label: "直接執行", tool: "bash", mode: PermissionMode::BypassPermissions, deny: false, executes: true },
        Case { label: "規則拒絕", tool: "bash", mode: PermissionMode::BypassPermissions, deny: true, executes: false },
        Case { label: "需要詢問", tool: "bash", mode: PermissionMode::Manual, deny: false, executes: false },
        Case { label: "沒有這個工具", tool: "missing", mode: PermissionMode::BypassPermissions, deny: false, executes: false },
    ];
    for (limit, completed) in [(None, 2), (Some("4"), 3)] {
        // SAFETY: 本檔只有這個測試，沒有其他執行緒讀寫環境變數。
        unsafe {
            match limit {
                Some(n) => std::env::set_var("OMMD_NO_PROGRESS_LIMIT", n),
                None => std::env::remove_var("OMMD_NO_PROGRESS_LIMIT"),
            }
        }
        for case in &cases {
            let label = format!("{}，上限 {limit:?}", case.label);
            let (requests, runs, _) = run_until_abort(case, false).await;
            let (stream_requests, stream_runs, results) = run_until_abort(case, true).await;
            let expected_runs = if case.executes { completed } else { 0 };
            assert_eq!((runs, stream_runs), (expected_runs, expected_runs), "{label}");
            assert_eq!(results, completed, "{label}：中止前的工具結果數");
            assert_eq!(stream_requests, requests, "{label}：模型請求數");
        }
    }
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-255-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_call.rs`（1 處，用 Edit）

1. 舊：
```
        // tool call identical (name + args) to the previous N-1 calls.
        if let Some(count) = guard.register_tool_call(&tool_call.name, &tool_call.args) {
            return Err(guard.no_progress_abort(&tool_call.name, count));
        }
        let prepared = match prepared {
            Some(prepared) => prepared,
            None => self.prepare_call(tool_call).await,
        };
```
新：
```
        // tool call identical (name + args) to the previous N-1 calls.
        let prepared = match prepared {
            // run_streaming 已在準備前登記過，不重複登記（D-255）。
            Some(prepared) => prepared,
            None => {
                if let Some(count) = guard.register_tool_call(&tool_call.name, &tool_call.args) {
                    return Err(guard.no_progress_abort(&tool_call.name, count));
                }
                self.prepare_call(tool_call).await
            }
        };
```

## 步驟 3：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-255-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-255-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-255-swe-ommd commit -m 'D-255: 串流模式的工具呼叫只登記一次（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-255-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-255-swe-ommd show --stat HEAD`（應為 2 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-255-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

COMMIT: 74be85e191fc0f6d9c6f71c3fb954771dbde575b
第 4 項輸出：
(status --short：無輸出，EXIT:0)
commit 74be85e191fc0f6d9c6f71c3fb954771dbde575b
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 10:38:46 2026 +0800

    D-255: 串流模式的工具呼叫只登記一次（試跑）

 .../crates/oh-my-moda-agent/src/loop_/tool_call.rs |  11 +-
 .../tests/d255_no_progress_once.rs                 | 130 +++++++++++++++++++++
 2 files changed, 137 insertions(+), 4 deletions(-)

未跑測試
