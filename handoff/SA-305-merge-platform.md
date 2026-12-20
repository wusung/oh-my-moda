**Task ID:** SA-305
**PR:** #492 https://github.com/wusung/oh-my-moda/pull/492
**分支：** SA-305-swe-20261957
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957
**Head：** 1a4496aa03af1d18dde96584ad8c3b5291ccf773
**標題：** SA-305: MCP tools/list 接線，以 mcp__<server>__<tool> 個別工具提供（REQ-287）
**開立：** task_pr.py 2026-12-20 12:08:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
每個 MCP server 完成 initialize 後平行呼叫 `tools/list`，把每個工具以 `mcp__<server>__<tool>` 個別工具提供給模型；呼叫走 D-036 stdio transport；失敗的 server 不註冊工具並在 stderr 說明；權限規則以全名、依 Claude Code 語意比對。需求：`oh-my-moda/docs/requirements/sa/REQ-287-mcp-tools-list-wiring.md`。

## FR／AC 對照（路徑相對 `oh-my-moda/crates/`）
| 項目 | 實作（檔:行） | 測試 |
|---|---|---|
| FR-287-01 tools/list＋nextCursor 分頁＋MCP_TIMEOUT | oh-my-moda-mcp/src/client.rs:88 `list_all_tools`；平行連線 agent/src/tool/mcp_tool/discover.rs:17 | sa305_mcp_tools_list `ac_287_04_*`、`nfr_287_02_servers_start_in_parallel` |
| FR-287-02 命名正規化（含 plugin 形式） | agent/src/tool/mcp_tool/naming.rs:7,14,19 | `ac_287_03_*` |
| FR-287-03 description／inputSchema 原樣 | agent/src/tool/mcp_tool/adapter.rs:31 | `ac_287_01_*`、`ac_287_04_*`（description 缺漏時為空字串） |
| FR-287-04 呼叫用原始名稱、走 stdio | adapter.rs:75 | `ac_287_02_*`、`ac_287_03_*`、d036_mcp_shutdown |
| FR-287-05／06 失敗不註冊、stderr 一行、debug 細節 | hub.rs:62,72；report.rs:19 | `ac_287_05_*`、`ac_287_06_*`、`ac_287_07_*` |
| FR-287-07 名稱衝突兩者都不註冊 | discover.rs:44 | `ac_287_11_*` |
| FR-287-08 通用 mcp 工具移除 | tool/mcp.rs（改為資源工具）；loop_.rs:341 hub 項目不送給模型 | `ac_287_01_*` 斷言不含 `mcp` |
| FR-287-09 權限全名比對（CC 語意） | oh-my-moda-config/src/mcp_rules.rs:86,102；loop_.rs:419；mcp_tool/mod.rs:68 | mcp_rules/tests.rs（8 項）、loop_/mcp_permission.rs（5 項）、sa305_mcp_permissions `ac_287_08/09/10` |
| FR-287-10 預設需核准 | 沿用 permission_gate（classify Other） | `ac_287_09_*`（無 allow 規則 → 拒絕） |
| FR-287-11 list_changed 重取、失敗保留先前清單 | oh-my-moda-mcp/src/reader.rs:48；hub.rs:87 | `ac_287_12_*` |
| NFR-287-01 單一註冊點 | mcp_tool/mod.rs:37 `install`（tools.rs:152、interactive.rs:131 與各子命令都改呼叫它） | — |
| NFR-287-02 平行啟動 | oh-my-moda-mcp/src/pool.rs:69（每個 server 一個 slot）；discover.rs:17 join_all | `nfr_287_02_*`（3×2 s → < 4.5 s） |
| NFR-287-03 名稱長度上限 | discover.rs:50 | `nfr_287_03_*`、sa305_name_limit_test |
| NFR-287-04 | `cargo test --workspace` | 見下 |

AC-287-01 在舊碼（main 78499b4bb）上 FAIL：tools 只有 `"mcp"`，沒有 `mcp__t__echo`。

## Lead 裁決落點
1. 通用 `mcp` 移除：`agent/src/tool/mcp.rs` 改為 `ListMcpResourcesTool`／`ReadMcpResourceTool`，只在至少一個 server 連線時註冊（discover.rs:64）；`KNOWN_TOOLS` 加入兩個名稱（permission_rules.rs）；`/mcp`、`ommd mcp` 未改。
2. 名稱上限：`oh-my-moda-model/src/traits.rs:89,91` 常數＋`Model::tool_name_limit`（traits.rs:83 預設 64；anthropic.rs:390 為 128）；超過時不註冊並寫 stderr 一行（含 server、原始名、長度、上限）。兩種端點各有測試（sa305_name_limit_test）。
3. 單一註冊點 `tool::mcp_tool::install`。工具探索需要 async I/O，在 loop 送請求前執行（loop_/mcp_sync.rs）；adapter 放在 `tool/mcp_tool/` 目錄，一個功能一個檔。`tool/builtin.rs` 在 repo 中不存在，以此作為 MCP 擴充點。
4. AC-287-10 只以 `--disallowedTools` 驗證；SA-272 參數級語意不變（共用 `pattern_matches`）。
5. AC-287-13（真實模型 10 次）**留給 qa**；本 PR 沒有跑真實模型。

## 驗證
- `cargo check --workspace --tests`：EXIT 0
- `cargo test --workspace --no-fail-fast`：112 個 test result 中 111 個 ok；唯一失敗 `plugin::install::tests::install_command_exit_zero_no_stderr_both_false` 屬平行負載偶發（只執行 `exit 0` 指令，與本改動無關；前一輪全綠），單獨重跑 3 次 9/9 通過。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 404；基準下修（loop_.rs 1278→1270；register_effective_tools 已符合上限）。

## 注意
- `tests/acceptance/D-036.sh`、`SA-272.sh` 仍以通用 `mcp` 工具撰寫（prompt 與 stub），需由 qa 更新後再執行 AC-287-13。
- ommd 沒有 `--debug` 旗標，FR-287-06 的除錯細節以 `OMMD_DEBUG=1` 輸出；JSON-RPC 錯誤碼也已包含在一般的 stderr 行內。
- 互動模式的 MCP 連線時機在第一次送出 prompt 時，不在啟動時。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
