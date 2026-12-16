**Task ID:** SA-082
**PR:** #224 https://github.com/wusung/oh-my-moda/pull/224
**分支：** SA-082-swe-20261519
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261519
**Head：** f386871dd9bc25f159851679a043d1e11dfa8e32
**標題：** Redo session 子命令不存在 id 回傳非零退出碼（AC-062-06）
**開立：** task_pr.py 2026-12-16 21:54:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-082
分支：SA-082-swe-20261519
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261519
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-082-swe-20261519.md
git log --oneline main..HEAD：(無；分支基於 main @60ef4e5f，HEAD f386871d 僅含本次 Redo 修正)

退回原因（驗收檔 docs/acceptance/SA-082.md；PM 判定 2026-12-16 21:30，分類「實作缺陷」）：
- AC-062-01～05：skip，已部署 bin @78bf1e5c 無頂層背景會話子命令（僅 ommd session <...>），--background 不印 session ID，亦無 session create；PM 判定非 ommd 實作缺陷 → 依範圍規則不實作。
- AC-062-06（#6）：`ommd session attach nonexistent-id` 輸出 `Session not found: nonexistent-id` 但退出碼 0，預期非零；同樣問題出現在 session logs / stop / kill / rm / respawn → 本次修正。

修正內容（共 8 檔，+21/−6）：
- crates/oh-my-moda-cli/src/commands/session/{attach,logs,stop,kill,rm,respawn}.rs：「找不到 session」分支於 eprintln 後呼叫 std::process::exit(1)。
- crates/oh-my-moda-cli/tests/session.rs：三個缺失-session 測試改為斷言 .failure()（錯誤訊息斷言保留），與非零退出碼行為一致。
- docs/notes/swe/SA-082.md：追加 2026-12-16 swe-20261519 Redo 節（結果／根因／教訓）。

驗證：
- cargo check --workspace --tests：通過。
- cargo test --workspace --no-fail-fast：全過，唯預先存在且與本任務無關的 commands::import::tests::build_plan_codex_extracts_model_from_toml（temp 路徑斷言）失敗，未動。

驗收條件：AC-062-06 經 `ommd session attach nonexistent-id` 重測，輸出須含 `Session not found: nonexistent-id` 且退出碼非零。
