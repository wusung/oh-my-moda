**Task ID:** D-081
**PR:** #552 https://github.com/wusung/oh-my-moda/pull/552
**分支：** D-081-swe-20262100
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100
**Head：** fc634406f0225b72d530723f1ae39e9b39613e42
**標題：** D-081: usage/cost/stats 改用 API usage 取代文字長度估算（解與 main 衝突）
**開立：** task_pr.py 2026-12-21 13:00:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-081: usage/cost/stats 改用 API usage 取代文字長度估算（解與 main 衝突）

Task ID: D-081
分支：D-081-swe-20262100
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100/oh-my-moda
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-081-swe-20262130.md
verify-fail：/home/ubuntu/Workspace/oh-my-moda/handoff/D-081-verify-fail.md（退回原因：與 main 衝突；PR #552 GitHub 無法合併）

本次修正與原因：
- 執行 `git merge main`（不 rebase）於 worktree D-081-swe-20262100，解 `crates/oh-my-moda-agent/src/history.rs` `to_generation()` 的 `HistoryEntry::Assistant` 分支衝突：保留 D-081 `usage: usage.clone()` 並套用 main `assistant_text::mark(text)`，即 `text: if tool_calls.is_empty() { assistant_text::mark(text) } else { text.clone() }`；移除所有 `<<<<<<<`/`=======`/`>>>>>>>` 衝突標記，rg 確認無殘留。
- `crates/oh-my-moda-agent/src/history/assistant_text/tests.rs`：`HistoryEntry::Assistant` 補上 `usage: None,`（D-081 給 enum 新增 `usage` 欄位後該測試缺欄位導致 `error[E0063]`）。
- `crates/oh-my-moda-agent/src/history.rs` `record_assistant`：改以 `serde_json::to_value(&entry)` 序列化後再手動注入頂層 `stop_reason`（`u.stop_reason.map(|r| r.as_str())`，小寫字串），對齊 Claude Code transcript 格式，使 d048 `assistant["stop_reason"] == "end_turn"` 與 `assistant["usage"]` 皆能讀回；保留 D-081 `usage` 欄位序列化。
- `docs/notes/swe/D-081.md`：新增 2026-12-21 swe-20262130 筆記節（結果／根因／教訓）。

本次修改檔：
- crates/oh-my-moda-agent/src/history.rs：合併解衝突 + record_assistant stop_reason 寫入。
- crates/oh-my-moda-agent/src/history/assistant_text/tests.rs：補 `usage: None`。
- docs/notes/swe/D-081.md：新增筆記。

驗收條件（已本機驗證）：
- `cargo check --workspace --tests`：EXIT 0（通過）。
- `cargo test -p oh-my-moda-agent`：396 passed；3 個 `auth::tests` 環境變數失敗為 pre-existing（與 D-081 無關，不動），符合「agent lib 383 passed（3 個 auth 環境測試失敗為 pre-existing）」。
- `cargo test -p oh-my-moda-cli --lib`：94 passed（符合「cli lib 94 passed」）。
- `cargo test -p oh-my-moda-agent --test d048_empty_response_test`：全通過（含 `transcript_assistant_line_has_stop_reason_and_usage`）。
- 其餘 crate (model/config/hooks/mcp/skills/ui)：全通過。
- bin ommd 與 d018/auth_status/plugin::install 失敗為 pre-existing 環境/TTY/憑證問題，非 D-081 造成。

git log --oneline main..HEAD：
fc634406f D-081: 解決與 main 衝突；修正 record_assistant stop_reason 寫入；補 assistant_text/tests.rs usage 欄位
01ba8900b D-081: usage/cost/stats 改用 API usage 取代文字長度估算

Co-Authored-By: Claude Code <noreply@anthropic.com>
