**Task ID:** SA-124
**PR:** #418 https://github.com/wusung/oh-my-moda/pull/418
**分支：** SA-124-swe-20261881
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-124-swe-20261881
**Head：** 6115dd22a173e1b063eb0396e585adac172a2134
**標題：** SA-124: deniedMcpServers name/URL semantics
**開立：** task_pr.py 2026-12-20 02:54:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 改了什麼（REQ-115）
- 新增 `crates/oh-my-moda-config/src/denied_mcp.rs`（測試在 `denied_mcp/tests.rs`）：
  - settings `deniedMcpServers` 陣列，元素 `{"serverName": "..."}` 或 `{"serverUrl": "..."}`；其他形狀載入時報錯並指出層級與索引（例：`managed settings: deniedMcpServers[0]`）。
  - 名稱型只隱藏精確同名 server（FR-115-01）；URL 型隱藏該 URL 全部 server（FR-115-02）；兩者並存皆生效（FR-115-06）。
  - URL 正規化只做 scheme／host 小寫與去除結尾 `/`，其餘精確比對、不做子網域推斷（NFR-115-02）。
  - managed／custom／user／project 各層取聯集，下層無法放寬 managed（FR-115-05）。
  - `OMMD_DEBUG` 下 stderr 記錄 `[mcp] server '<名>' hidden by policy: <規則>（<層>）`，區分「被政策隱藏」與「不存在」（FR-115-07）。
  - 純本地過濾、無網路請求（NFR-115-01）；每次啟動重讀設定，變更需重啟生效（NFR-115-03 明示）。
- 套用點：`ommd mcp list/get/login`（`commands/mcp/config.rs::list_all`）與 `--mcp-config` 工具允許清單（`setup.rs::resolve_mcp_config`，先過濾再印載入訊息，不洩漏被隱藏名稱）。
- telemetry 不計數（lead 裁決）。

## 測試結果（本機）
- `cargo check --workspace --tests`：Finished，無錯誤。
- `cargo test --workspace --no-fail-fast`：exit 0，1265 passed／0 failed。
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 326`。

## AC 對照
| AC | 測試 |
|---|---|
| AC-115-01 名稱型精確隱藏 | `denied_mcp::tests::name_entry_hides_only_exact_name`、`sa124_denied_mcp_servers::ac115_01_name_entry_hides_only_named_server` |
| AC-115-02 URL 型全隱藏 | `url_entry_hides_every_server_at_url`、`ac115_02_03_url_and_name_entries_both_apply` |
| AC-115-03 並存皆生效 | `name_and_url_entries_both_apply`、`ac115_02_03_url_and_name_entries_both_apply` |
| AC-115-04 移除後重現 | `removing_entry_restores_server` |
| AC-115-05 project 不得覆寫 managed | `lower_layers_cannot_relax_managed`、`ac115_05_project_cannot_override_managed` |
| 錯誤形狀載入報錯 | `malformed_shapes_are_rejected_with_location`、`malformed_entry_is_reported_with_location` |

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #418 d2f6954e613ed49d09a7ee775043091fea657d86（pr_merge.py）
