**Task ID:** D-288
**PR:** #853 https://github.com/wusung/oh-my-moda/pull/853
**分支：** D-288-swe-20262477
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-288-swe-20262477
**Head：** fe8a7322412a49d4b2e35fedfa84ce06e9f6dd8f
**標題：** D-288: 跳脫的反引號不作為程式碼定界符
**開立：** task_pr.py 2026-12-26 17:04:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 變更
- `crates/oh-my-moda-cli/src/markdown/inline.rs`：`backtick_runs()` 略過被奇數個反斜線跳脫的反引號（新增 `escaped()`），跳脫後剩下的反引號從下一字元重新登記，與 `escape()` 判定一致。
- `crates/oh-my-moda-cli/src/markdown/tests/hostile.rs`：新增 `escaped_backticks_are_not_delimiters`（triage 症狀輸入 `段落 ` 內 \` 段落` → `段落 ` 內 ` 段落`，及四個最小案例）。

## 驗證（本機實跑）
- 修正前：`段落 ` 內 \` 段落` 輸出 `段落 內 \ 段落`（紅燈，與 QA 症狀一致）。
- 修正後：`cargo test -p oh-my-moda-cli --lib markdown`：28 passed, 0 failed（含既有 `backticks_after_an_escaped_one`，期待值未改）。
- `cargo check --workspace --tests`：Finished，無 error。
- `cargo test --workspace --no-fail-fast`：exit 0，358 個 test result 行皆為 ok，無 FAILED。

## 備註
- 交接單案例 `段落 \` 內 \` 段落` 修正前即通過（兩個反引號都被 escape() 吃掉）；症狀輸入為 `段落 ` 內 \` 段落`，兩者皆已納入測試。
- `stdin_gate` 測試的 panic 訊息「測試用」為該測試刻意輸出，測試結果為 ok。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #853 8b1a4b5b9775ab83ace4b5edb02dd0672f9995ac（pr_merge.py）
