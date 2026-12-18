**Task ID:** SA-201
**PR:** #324 https://github.com/wusung/oh-my-moda/pull/324
**分支：** SA-201-swe-20261697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
**Head：** fc6ed2bd55408da8244651414f7edcdd240e0e5d
**標題：** SA-201: 併入 main 解 PR #324 ancestry 衝突，重新驗證並重推
**開立：** task_pr.py 2026-12-19 07:14:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201
Branch: SA-201-swe-20261697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
PR: #324（同一張 PR 更新，重新 review；不合併、不移除 worktree、不直接執行 gh）

本次修正（swe-20261782）：
1. 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697 執行 `git merge main`（不 rebase），兩度併入現行 main（首次合併基底 4f22a24d，後 main 前進至 a157e203 再併入一次），使 main 為 PR #324 分支 head 祖先，解決 GitHub merge-guard 衝突退回；僅首次合併有 `scripts/module-baseline.json` 內容衝突，已解並下修 `interactive/mod.rs::interactive_loop` 基準 207→206，其餘 auto-merge；無程式行為變更。
2. 本機驗證（合併最新 main 後）：`cargo check --workspace --tests` exit 0（僅警告）；`cargo test --workspace --no-fail-fast` sa201_paste_collapse 4/4（AC-201-01/05/06 全綠：bracketed 10 行一次且完整提交、非 bracketed 5 行一次、兩項 cache_lost 佔位符移除並通知）；`module_lint --base main` MODULE-LINT OK 285。
3. 補交接單筆記 `docs/notes/swe/SA-201.md ## 2026-12-19 swe-20261782`（結果／根因／教訓），與修正同一個 commit。

不實作（非本任務缺陷，列入說明，不阻塞重推）：
- d020_invalid_utf8::non_tty_invalid_utf8_exits_with_explicit_error：`/home/ubuntu/.ommd/settings.json` 區段無法解析＋模型端點 HTTP 400（`Invalid model name passed in model=moda`），預先存在環境失敗，與本改動無關。
- instance::test_start_instance_fixed_label_fake_herdr / test_start_instance_swe_label_fake_herdr：`tests/instance.rs` 假 herdr 跨程序暫存目錄競態，歸屬 FIX-instance-test-race（lead 裁決 2026-12-19），SA-201 不動 `tests/instance.rs`；本機 9/9 反复通過。

Commits (main..HEAD):
fc6ed2bd5 SA-201: 再併入現行 main 使 main 為 PR #324 分支 head 祖先（git merge main，不 rebase）

驗收條件（REQ-201，維持原 PR #324）：
- AC-201-01：sa201_bracketed_paste_10_lines_submitted_once_in_full 通過（sa201 4/4）。
- AC-201-05：sa201_non_bracketed_paste_5_lines_submitted_once 通過（sa201 4/4）。
- AC-201-06：兩項 sa201_cache_lost_* 通過（sa201 4/4）。
- AC-201-10：sa201_paste_collapse.rs 已追蹤，sa201 4/4（d020 環境失敗除外）。
- instance 競態：歸屬 FIX-instance-test-race，非本任務缺陷。
