# D-111（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-111（defect，Medium）的一部分：stream-json 的 `tool_progress` 心跳（REQ-012 FR-012-11）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd`（分支 `D-111-swe-ommd`，已建好）。

## 需求
- 主對話的工具每執行滿 30 秒，stream-json 送一則 `tool_progress`（`heartbeat: true`）；工具結束後停止，30 秒內結束的不送。
- subagent 內部的工具不送；事件不含工具參數。
- 不做：subagent 的 `subagent_retry` 事件、CLI 端到端測試。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_progress.rs`
```
//! D-111（REQ-012 FR-012-11）：stream-json 的 `tool_progress` 心跳。
//!
//! 主對話的工具每執行滿 30 秒送一則，工具結束後停止。subagent 內部的工具不送，由轉送端濾除。
//! subagent 重試等待的 `subagent_retry` 尚未支援。
use oh_my_moda_model::traits::ToolCall;
use serde_json::{Value, json};
use std::future::Future;
use std::time::{Duration, Instant};

const INTERVAL: Duration = Duration::from_secs(30);
/// 測試用的間隔（毫秒），讓自動測試不必等 30 秒。
const INTERVAL_ENV: &str = "OMMD_TOOL_HEARTBEAT_MS";

type EventSink = Box<dyn FnMut(Value) + Send + Sync>;

/// 一次工具呼叫的心跳。
pub(super) struct Heartbeat<'a> {
    call: &'a ToolCall,
    session_id: &'a str,
    interval: Duration,
}

impl<'a> Heartbeat<'a> {
    pub(super) fn new(call: &'a ToolCall, session_id: &'a str) -> Self {
        let interval = oh_my_moda_config::env::lookup_env(INTERVAL_ENV)
            .and_then(|ms| ms.parse().ok())
            .filter(|ms| *ms > 0)
            .map_or(INTERVAL, Duration::from_millis);
        Self { call, session_id, interval }
    }

    /// 等待 `work` 完成，期間定時送出心跳；沒有 `sink` 時只等待。
    pub(super) async fn during<T>(&self, sink: &mut Option<EventSink>, work: impl Future<Output = T>) -> T {
        let Some(sink) = sink else { return work.await };
        let started = Instant::now();
        let mut ticks = tokio::time::interval(self.interval);
        ticks.tick().await; // 第一次立即完成
        tokio::pin!(work);
        let mut count = 0;
        loop {
            tokio::select! {
                biased;
                output = &mut work => return output,
                _ = ticks.tick() => sink(self.event(count, started.elapsed())),
            }
            count += 1;
        }
    }

    /// 只含識別與時間，不含工具參數。
    fn event(&self, count: u64, elapsed: Duration) -> Value {
        json!({
            "type": "tool_progress",
            "tool_use_id": format!("{}-heartbeat-{count}", self.call.id),
            "tool_name": self.call.name,
            "parent_tool_use_id": self.call.id,
            "elapsed_time_seconds": elapsed.as_secs(),
            "heartbeat": true,
            "uuid": uuid::Uuid::new_v4().to_string(),
            "session_id": self.session_id,
        })
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_progress/tests.rs`
```
use super::{EventSink, Heartbeat};
use oh_my_moda_model::traits::ToolCall;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Events = Arc<Mutex<Vec<Value>>>;

fn recording() -> (Events, Option<EventSink>) {
    let events = Events::default();
    let seen = events.clone();
    (events, Some(Box::new(move |event| seen.lock().unwrap().push(event))))
}

fn call() -> ToolCall {
    ToolCall { id: "call_1".to_string(), name: "bash".to_string(), args: json!({"command": "MARK"}) }
}

/// AC-012-14：依序編號，指回該次工具呼叫，不含工具參數。
#[tokio::test]
async fn sends_numbered_heartbeats_while_the_tool_runs() {
    let (events, mut sink) = recording();
    let call = call();
    let beat = Heartbeat { call: &call, session_id: "sess", interval: Duration::from_millis(20) };
    let work = async {
        while events.lock().unwrap().len() < 2 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        "done"
    };
    assert_eq!(beat.during(&mut sink, work).await, "done");

    let events = events.lock().unwrap();
    for (n, event) in events.iter().take(2).enumerate() {
        assert_eq!(event["type"], "tool_progress");
        assert_eq!(event["tool_use_id"], format!("call_1-heartbeat-{n}"));
        assert_eq!((&event["tool_name"], &event["parent_tool_use_id"]), (&json!("bash"), &json!("call_1")));
        assert_eq!((&event["heartbeat"], &event["session_id"]), (&json!(true), &json!("sess")));
        assert!(event["elapsed_time_seconds"].is_number() && event["uuid"].is_string());
        assert!(!event.to_string().contains("MARK"));
    }
    assert_ne!(events[0]["uuid"], events[1]["uuid"]);
}

/// AC-012-15：間隔內結束的工具沒有心跳；沒有 sink 時照常完成。
#[tokio::test]
async fn short_tools_send_nothing() {
    let (events, mut sink) = recording();
    let call = call();
    let beat = Heartbeat { call: &call, session_id: "sess", interval: Duration::from_secs(60) };
    let work = tokio::time::sleep(Duration::from_millis(5));
    beat.during(&mut sink, work).await;
    assert!(events.lock().unwrap().is_empty());
    assert_eq!(beat.during(&mut None, async { 7 }).await, 7);
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（2 處，用 Edit）

1. 舊：
```
mod tool_error;
```
新：
```
mod tool_error;
mod tool_progress;
```

2. 舊：
```
            let (result, is_error) = match self.run_tool(tool, &tool_call.name, merged_args, target.as_ref()).await {
```
新：
```
            let mut sink = self.event_sink.take(); // 執行期間用來送心跳（D-111）
            let work = self.run_tool(tool, &tool_call.name, merged_args, target.as_ref());
            let output = tool_progress::Heartbeat::new(tool_call, &self.session_id).during(&mut sink, work).await;
            self.event_sink = sink;
            let (result, is_error) = match output {
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`（1 處，用 Edit）

1. 舊：
```
            let mut event = event;
            if let Some(msg)
```
新：
```
            if event["type"] == "tool_progress" {
                return; // D-111：subagent 內部的工具不送心跳
            }
            let mut event = event;
            if let Some(msg)
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs`（1 處，用 Edit）

1. 舊：
```
                    let mut event = event;
                    if let Some(msg)
```
新：
```
                    if event["type"] == "tool_progress" {
                        return; // D-111：subagent 內部的工具不送心跳
                    }
                    let mut event = event;
                    if let Some(msg)
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{只輸出一般的 assistant／user／result 事件，不含 `stream_event`。}{只輸出一般的 assistant／user／result 事件，不含 `stream_event`。v0.11.0 起（尚未出版），不論有沒有這個旗標，主對話的工具每執行滿 30 秒都會多送一則 `tool_progress` 事件，`heartbeat` 為 `true`；subagent 內部的工具不送（D-111）。}' /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd diff --stat docs/usage.md`，應為 1 行新增、1 行刪除。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd commit -m 'D-111: stream-json 送出工具執行心跳（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-111-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit ec2e058eadc526c7a4b685f7783f043965327626；git status --short：無輸出；show --stat：6 個檔（docs/usage.md、agent.rs、loop_.rs、tool_progress.rs、tool_progress/tests.rs、tool/agent.rs）；未跑測試
