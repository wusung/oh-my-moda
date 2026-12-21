**Task ID:** D-088
**PR:** #584 https://github.com/wusung/oh-my-moda/pull/584
**分支：** D-088-swe-20262167
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-088-swe-20262167
**Head：** 49885c9ca5dea1af0b986b5a40f11b50983d3d08
**標題：** D-088: 背景 /code-review 完成後注入主對話並觸發主模型回應，ultra 一併背景執行
**開立：** task_pr.py 2026-12-22 06:15:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-088: 背景 `/code-review`／`/review` 完成後注入主對話並觸發主模型回應；`ultra` 一併背景執行

Task ID：D-088
分支：D-088-swe-20262167
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-088-swe-20262167.md

**為何還需要這個 PR**：PR #562 已合入，但只完成一部分：
- 通知寫入 `background_notifications`，正式程式碼沒有任何地方讀取，主對話收不到、主模型不回應。
- `ultra` 仍在前景阻塞。
- 背景路徑丟掉第一個參數：`/code-review high` 的 `high`、`/code-review <target>` 的 target 都被忽略。

**改動**
- `code_review/background.rs`（新）：背景審查佇列、完成提示 `Agent "/code-review" finished · 40s`、`<task-notification>`（status／summary／result／usage 的 duration_ms）。錯誤旗標立即回報，不進背景；審查失敗也會通知。
- `interactive/background_review.rs`（新）：提示列等待期間審查完成即顯示結果，並送一個主模型回合，不需使用者輸入。
- 管線輸入（`--interactive`）EOF 時，等審查結果交付後才結束。
- 移除 #562 的 `handle_code_review_background` 與切換行程 cwd 的測試。

**測試**
- `d088_background_review.rs`（pty＋stub）：審查卡住時 `hello` 得到回覆；放行後不輸入任何字，完成提示、findings、主模型回應自動出現；`ultra` 同樣；管線 EOF。
- `code_review_command_test.rs`：18 passed。
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`（全部 target 分組並行執行）：1967 passed、10 failed，皆非本 PR 造成：
  - `sa043_permission_prompts` 7 項：與 main 基準已知失敗（CI run 50695510606）名稱相同。
  - `d018_input_echo` 3 項：測試 harness 用非執行緒安全的 `ptsname()`，並行時搶到同一個 pty；單執行緒 8/8 通過，並行 5/8。
- 本機 clippy 被 cargo-gate 擋下，未執行，由 CI 判定。

**未涵蓋**
- `ommd -p "/code-review"` 目前把字串原樣送給主模型，不執行審查（實測；本 PR 前即如此），AC-276-14 未成立，需另立缺陷。
- FR-276-11「背景任務列顯示進行中與已耗時間」未做；notification 的 usage 只有耗時，沒有 token 數。
- 非 Unix 平台沒有 stdin poll，通知在下一次輸入後才交付。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #584 5edb7bc5e8f7c790db8bd45095f2d02bb1de0a10（pr_merge.py）
