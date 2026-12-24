**Task ID:** D-053
**PR:** #807 https://github.com/wusung/oh-my-moda/pull/807
**分支：** D-053-swe-20262410
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-053-swe-20262410
**Head：** 9588dbda9a390d1acae396b86585f2e6e27c0a48
**標題：** Redo add-json 錯誤訊息含伺服器名稱與 AC-066-04 字樣（D-053 驗收 6a/6b）；D-158 同 PR
**開立：** task_pr.py 2026-12-25 02:05:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-053（Redo：驗收退回，條件 6a、6b）
**分支：** D-053-swe-20262410
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-053-swe-20262410
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-053-swe-20262410.md
**Commit log：** `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-053-swe-20262410 log --oneline main..HEAD`

## 逐條對應退回原因

**驗收 6a（AC-066-04(a)）**：`add-json` 型別 `websocket` 仍 exit 1、未寫入設定；錯誤訊息改為含 `unknown "type"`、可用值 `"stdio"`、`"sse"`、`"http"`、`"ws"`（加引號），並含伺服器名稱（`resolve_transport` 改收 name）。

**驗收 6b（AC-066-04(b) 過渡期）**：型別 `ws` 仍 exit 1、未寫入；訊息含伺服器名稱並說明 `尚未支援 WebSocket（ws）傳輸（D-087）`。

**D-158（同一 PR，依 backlog 列 lead 指示）**：
- (1) user scope 同名判定只看 `~/.claude.json`，舊檔 `~/.claude/mcp.json` 同名不擋 `add -s user`；舊檔不動、不自動遷移；deprecation 提示改為符合實際行為（仍讀取作相容、不再寫入）。
- (2) 型別未填且有 `command` 視為 stdio：現有 `McpTransport::resolve` 已處理，`list`／`get`／session 載入一致；由既有 D-207 integration test（`untyped` 案例）覆蓋，本 PR 未改程式。
- (3) WSL 判定改為不分大小寫（`is_wsl_version`），新增大小寫測試。

## 未做的項目
- 無。REQ-066 FR-066-04 的 `ws` 正式接受屬 D-087，本 PR 依 FR 的過渡期要求只做明確拒絕。

## 驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：RC=0，無 FAILED（日誌 `/home/ubuntu/Workspace/ommd-sandbox/d053-redo-test2.log`）。
- `module_lint.py --base <merge-base>`：`MODULE-LINT OK 1021`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #807 bbbcb4a0cecbe5c63cdc1721ab7893a5f4f7af16（pr_merge.py）
