**Task ID:** SA-267
**PR:** #450 https://github.com/wusung/oh-my-moda/pull/450
**分支：** SA-267-swe-20261910
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-267-swe-20261910
**Head：** 7dae01d974afd010a71938420cf78866444bd8b0
**標題：** SA-267: MCP 事件訂閱（REQ-261，opt-in）
**開立：** task_pr.py 2026-12-20 06:51:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-267：MCP 事件訂閱（REQ-261，opt-in Beta，預設關）

- Task ID：SA-267
- 分支：SA-267-swe-20261910
- worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-267-swe-20261910
- 交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-267-swe-20261910.md
- REQ：oh-my-moda/docs/requirements/sa/REQ-261-mcp-event-subscription.md（PM 2026-12-20 推翻 OQ-1）

### git log --oneline main..HEAD
```
7dae01d97 SA-267: MCP 事件訂閱（opt-in，notifications/message・resources/updated）
```

### 改動檔與原因
| 檔案 | 原因 |
|---|---|
| crates/oh-my-moda-mcp/src/reader.rs（新） | 背景 task 擁有 stdout：回應依 id 配對、server 請求回 ping／method-not-found、notification 交 sink（無 sink＝丟棄，同原行為） |
| crates/oh-my-moda-mcp/src/events.rs（新） | McpEvent／McpEventKind／McpEventSink；單行摘要（去控制字元、240 字上限） |
| crates/oh-my-moda-mcp/src/connection.rs | 改用 reader task；逾時移除等待者；錯誤訊息與 D-036 相同 |
| crates/oh-my-moda-mcp/src/client.rs | connect 接 sink；開啟且伺服器宣告 resources.subscribe 時 read_resource 後每 URI 送一次 resources/subscribe |
| crates/oh-my-moda-mcp/src/pool.rs、lib.rs | with_event_sink；mod／pub use |
| crates/oh-my-moda-config/src/mcp_events.rs（新）＋mcp_events/tests.rs、lib.rs | 設定鍵 mcpEventSubscriptions（預設 false），直接讀設定層（settings.rs 已超標，不動） |
| crates/oh-my-moda-agent/src/tool/mcp_events.rs（新）、tool/mcp.rs（1 行）、tool/mod.rs（1 行） | 開啟時事件寫 stderr 一行 `MCP <server>: <摘要>`；-p 不污染 stdout |
| crates/oh-my-moda-cli/src/args.rs | --mcp-config 說明同行補事件訂閱開關說明（行數不變） |
| tests：mcp event_subscription_test.rs（6）、fixture events 模式、agent mcp_events_sink_test.rs（2） | AC-261-01／02、NFR-261-01 |
| docs/notes/swe/SA-267.md | swe 筆記 |

### AC 對應與證據
- AC-261-01（開關，預設關）：config `mcp_events/tests.rs`（default_is_off、first_layer_with_the_key_wins、managed_layer_overrides）；mcp `events_off_tool_calls_unchanged_and_no_subscribe`；SA-267.sh 關閉時會話無事件、不送 subscribe。
- AC-261-02（事件可見）：`events_on_pushed_notifications_reach_sink_without_further_requests`、`events_on_read_resource_subscribes_once_when_server_supports_it`；SA-267.sh（mock 模型＋開啟設定）`PASS 1`、`PASS 2`；-p stdout 只有回答，stderr 有 `MCP ev267: [info] EVT267-PUSHED`、`MCP ev267: resource updated ev://EVT267-RES`。
- NFR-261-01：`events_on_notifications_between_responses_keep_response_pairing`；D-036 既有 12 測試全過。
- NFR-261-02：cargo check --workspace --tests 通過；cargo test --workspace 僅既有 flaky `tool::todo::tests::missing_session_id_env_errors`（env 競態，未改動該檔；lib 重跑 326/326）；MODULE-LINT OK 355。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #450 41c140ee7fd9e2511d786fa5eadadec765232f42（pr_merge.py）
