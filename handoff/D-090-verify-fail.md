**Task ID:** D-090
**來源：** 任務分支 `D-090-swe-20262744` 的 PR #1070 CI FAIL（run 52900292982）（head 6d8a93b73a39cac9b8f208787debd77a25cdd2cf），PR https://github.com/wusung/oh-my-moda/pull/1070
**失敗項目**：CI FAIL（run 52900292982）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d215_tool_style::results_sent_to_the_model_are_unchanged,sa346_updated_output::sa346_file_and_search_tools_use_the_new_values run=52900292982 base=52894995468

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-090` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 修正設計（以本節為準）

**原因：** 分支把 `lines_added`、`lines_removed` 放進 Edit／Write 的工具結果。工具結果會原樣送給模型，也是 PostToolUse hook 的 `tool_response`，所以兩個既有測試失敗。測試是對的，**不可以改 `d215_tool_style`、`sa346_updated_output` 的斷言**。另外，原本以 `old_string`／`new_string` 的行數計算，`replace_all` 與未改動的行都會算錯。

`/statusline` 多字描述的部分（`slash_commands.rs`）已通過，不用再改。

**作法：行數寫成會話紀錄檔中「不送模型」的一行，與 `request_usage` 相同。** 路徑都在分支 `D-090-swe-20262744` 的 worktree，`oh-my-moda/crates/` 之下。

1. `oh-my-moda-agent/src/tool/edit.rs`、`tool/write.rs` 還原成 main 的內容（結果恢復 `{"success": true}`），刪掉這次在 `edit/tests.rs`、`write/tests.rs` 加的行數測試。
2. `oh-my-moda-agent/src/tool_render/file_preview.rs`：
   - `capture` 改成 `pub(crate)`。
   - 新增 `pub(crate) fn line_counts(&self) -> Option<(u64, u64)>`，回傳（新增, 刪除）：`Created` 是（內容行數, 0）；`Known` 用 `diff::changes` 加總，與 `summary` 共用同一段計算；`Overwritten`、`Edited` 回 `None`。畫面顯示與狀態列因此數字一致。
3. 新檔 `oh-my-moda-agent/src/history/line_changes.rs`，照 `history/request_usage.rs` 寫：行格式 `{"type":"line_changes","added":N,"removed":M}`，有 `HistoryRecorder::record_line_changes` 與 `parse`。
4. `HistoryRecorder` 加累計值 `lines: Arc<Mutex<(u64, u64)>>`：`record_line_changes` 寫檔並累加；`line_changes()` 讀取；接回會話時設回先前的累計。
5. `history/compaction.rs`：`ActiveHistory` 加 `lines: (u64, u64)`，`read_active_history` 解析時累加；`copy_conversation_lines` 也要保留這種行。`oh-my-moda-cli/src/session_helpers.rs` 第 120 行旁邊設回累計。
6. `run_budget.rs` 新增 `record_lines(added, removed)`，寫入 `SESSION` 的 recorder（與 `record` 相同，子代理的編輯因此也計入）。
7. `loop_/tool_call.rs` 的 `exec_single_tool`：`write`、`edit` 執行前取得 `FilePreview::capture`，成功後呼叫 `run_budget::record_lines`。要顯示結果時共用同一份，不要讀檔兩次。參數要用 `target` 的 `opened_args`，與 `FilePreview::read` 相同。非終端（`-p`）也要計算。
8. `oh-my-moda-cli/src/statusline.rs` 的 `snapshot_payload`：從 `rec.line_changes()` 填入 `total_lines_added`、`total_lines_removed`。`statusline/payload.rs` 的 `count_history` 還原成 main 的內容，刪掉 `pending_tool`。

**測試：**

- 單元測試：`line_counts` 四種內容；`replace_all` 改兩處；`parse` 遇到其他行回 `None`；`read_active_history` 累加、壓縮後累計不變；`copy_conversation_lines` 保留。
- 整合測試（`oh-my-moda-cli/tests/it/d090_line_counts.rs`，在 `main.rs` 依字母序登記）：`-p` 執行一次 Write 新檔與一次 Edit，會話紀錄檔有正確的 `line_changes` 行，**而且送給模型的工具結果仍是 `{"success":true}`**；Edit 失敗時沒有這種行。
- 重推前要跑過：`oh-my-moda-cli d215_`、`oh-my-moda-cli sa346_`、`oh-my-moda-cli d090_`、`oh-my-moda-agent --lib`、`oh-my-moda-agent subagent`。

**順序：** 先讀分支上的 `docs/notes/swe/D-090.md` → 併入最新 main → 改碼 → `quick_test.py check` agent 與 cli → `module_lint.py` → commit → 上面的測試一次跑一個 → 寫回報並停下，等 lead 審查後才重推 PR。
