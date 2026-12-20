**Task ID:** D-053
**PR:** #553 https://github.com/wusung/oh-my-moda/pull/553
**分支：** D-053-swe-20262105
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-053-swe-20262105
**Head：** 524ab80666a7f2464a05713cd293ab5d54745126
**標題：** D-053 Redo: add-json 拒絕 websocket/ws，接受 streamable-http，補測試
**開立：** task_pr.py 2026-12-21 06:50:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-053（Redo：驗收失敗退回）
**分支：** D-053-swe-20262105
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-053-swe-20262105
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-053-swe-20262105.md
**Head：** 524ab8066

## 本次修正（swe-20262105 Redo）
修正驗收條件 #6（實作缺陷）：`mcp add-json` 仍接受 `"type":"websocket"` 並寫入設定，而健康檢查不支援 WebSocket（原缺陷「websocket 可以註冊，但健康檢查不支援」經 add-json 路徑重現）。依 2026-12-20 PM 重裁（REQ-066）：
- add-json `type:websocket` → 拒絕，訊息列出 stdio/sse/http/ws（與 Claude Code 同義）；exit≠0，不寫入設定
- add-json `type:ws` → 暫時拒絕，註明「ommd 尚未支援 WebSocket 傳輸（D-087）」
- 移除 add_json.rs 寫死的 `allow_websocket=true`
- add-json 接受 `streamable-http` 作為 http 別名，寫入 `type=http`（不寫 `transport`）
- `mcp add --transport` 維持只收 stdio/sse/http（不變）
- 補測試：add_json 單元測試 3 筆；d053_mcp_scope 整合測試 4 筆（h～k）

## git log --oneline main..HEAD
524ab8066 D-053: Redo add-json 拒絕 websocket/ws，接受 streamable-http 為 http 別名，補測試

## 改動（crates/oh-my-moda-cli/src/commands/mcp/）
- `add_json.rs`：resolve_transport 取代寫死的 allow_websocket=true；websocket/ws 拒絕，streamable-http 對應 http
- `add_json/tests.rs`：新增 3 筆單元測試（streamable-http→http、websocket 拒絕、ws 拒絕）
- `tests/d053_mcp_scope.rs`：新增 h～k 4 筆整合測試（add-json websocket/ws 拒絕；streamable-http 與 http 寫入 type=http）
- `docs/notes/swe/D-053.md`：2026-12-21 Redo 筆記

## 驗收條件（對應 docs/acceptance/D-053.md）
- #1～#5：維持通過（未變動 local scope～/.ommd.json、type 欄位、--no-browser、OAuth discovery、mcp add ws 拒絕）
- #6：add-json `type=websocket` rc≠0 且不寫入設定；add-json `type=ws` rc≠0 且 stderr 註明 D-087

## 本機驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：d053_mcp_scope 13 passed、add_json 4 passed；其餘 2 個失敗目標為 auth/環境 API key 與本改動無關（既存環境干擾）
- `python3 -I scripts/py/module_lint.py --base $(git merge-base main HEAD)`：MODULE-LINT OK 498

## 不在範圍（未做原因在 PR 說明逐條說明）
- user scope 位置（~/.claude.json 舊檔 ~/.claude/mcp.json）：已另立 D-079，不在 D-053 Redo 範圍
- `-s` 短旗標：已另立 D-078
- `.mcp.json` 帶 ommd 私有鍵（scope/approved）：交 lead 評估，非本單 AC
- WebSocket 傳輸實際支援：D-087；本單僅拒絕

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #553 d75b8fffe9f7c424455ce6e174da132518fc13d2（pr_merge.py）
