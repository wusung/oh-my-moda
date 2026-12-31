**Task ID:** D-080
**PR:** #1065 https://github.com/wusung/oh-my-moda/pull/1065
**分支：** D-080-swe-20262732
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-20262732
**Head：** 296190c4d393280e863b59b471537902a58e31fb
**標題：** MCP 伺服器未載入時，依原因給出不同訊息
**開立：** task_pr.py 2026-12-31 11:15:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-080
**分支：** D-080-swe-20262732

## 結果

模型呼叫沒有載入的 MCP 伺服器時，以前一律回「未設定，請傳入 `--mcp-config`」。現在依實際原因回覆：

| 原因 | 訊息 |
|---|---|
| 專案伺服器尚未核准 | `is not approved`，說明用 `/mcp` 或 `enabledMcpjsonServers` 核准 |
| 列在 `disabledMcpjsonServers` | `is disabled` |
| 被 `deniedMcpServers` 或 `allowedMcpServers` 擋下 | `is blocked by policy` |
| 完全沒設定 | 維持原本的 `--mcp-config` 提示 |

載入哪些伺服器的規則沒有改變。

## 位置

- 訊息：`oh-my-moda-agent/src/tool/mcp/mod.rs` 的 `check_server`、`RefusalReason`
- 原因的記錄：`oh-my-moda-cli/src/commands/mcp/session_load.rs`、`oh-my-moda-cli/src/setup.rs`
- 筆記：`docs/notes/swe/D-080.md`

## 審查時修正

- 第一版在 local 層的伺服器被政策擋下時，會改載入使用者層的同名伺服器，等於繞過政策。已修正，並加測試 `denied_local_server_does_not_fall_back_to_the_user_one`。
- 第一版的 CLI 編譯不過，已修正。
- 第二版的 CLI 整合測試有誤，已改寫。

## 測試（GitHub Actions）

Commit `544934474`：

- oh-my-moda-cli `d080_`：5 項通過（run 52890531297）
- oh-my-moda-cli `mcp`：245 項通過（run 52890839013）
- oh-my-moda-agent `mcp_session`：6 項通過（run 52891920279）
- oh-my-moda-agent `d292_`：2 項通過（run 52892159452）

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #1065 431f71c073bd2496dfe3d7f67e7d34f62632ae7d（pr_merge.py）
