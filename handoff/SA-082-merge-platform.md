**Task ID:** SA-082
**PR:** #234 https://github.com/wusung/oh-my-moda/pull/234
**分支：** SA-082-swe-20261539
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261539
**Head：** 0c9c194ed593eaaee8554c59f78e3cd10aaa0893
**標題：** Redo 原始碼已修 AC-062-06 非零退出碼，驗收 FAIL 係已部署 bin 未更新
**開立：** task_pr.py 2026-12-17 00:42:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-082
分支：SA-082-swe-20261539
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261539
交接單：/home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261539/handoff/SA-082-swe-20261539.md
前回退回：驗收 FAIL（AC-062-06 / FR-062-07 / NFR-062-03），`ommd session attach nonexistent-id` 輸出 `Session not found: nonexistent-id` 但退出碼 0；PM 判定（2026-12-16 23:14）為實作缺陷，見 docs/acceptance/SA-082.md。

**純文件：** 是（本輪無 crates/ 程式碼變更；AC-062-06 來源碼修復 f386871d 已併入 main via PR #224 e5aaa658，本 worktree 原始碼已無缺陷；僅補寫 swe 筆記）

git log --oneline main..HEAD：
0c9c194e SA-082: Redo 原始碼已含 AC-062-06 修復（不存在 id 非零退出），本輪無程式碼變更，僅補寫 swe 筆記；驗收失敗係已部署 bin @78bf1e5c 未重新建置

本次修正與原因：
- 原始碼層面：`crates/oh-my-moda-cli/src/commands/session/{attach,logs,stop,kill,rm,respawn}.rs` 對不存在的 id 已皆 `eprintln("Session not found: {id}")` 並 `std::process::exit(1)`（f386871d，已併入 main via PR #224 e5aaa658），本 worktree 原始碼已無缺陷；故本輪**無程式碼變更**。
- 驗收仍顯示 FAIL 原因：驗收以「已部署 bin @78bf1e5c（ommd 0.6.0）」黑箱實測為準，該 bin 舊於原始碼修正且尚未重新建置/部署（platform/release.sh + deploy-ommd.sh 需 CI 執行檔），非可由 swe 在原始碼修正的缺陷，亦非本 PR 範圍。
- AC-062-01～05：PM 已判定非 ommd 實作缺陷（已部署 bin 未暴露頂層背景會話子命令），依範圍規則不實作，不在此 PR。

驗證（本機 worktree）：
- `cargo check --workspace --tests`：通過（exit 0）。
- `cargo test --workspace --no-fail-fast`：66 通過 1 失敗；唯一失敗為預先存在且與本任務無關的 `commands::import::tests::build_plan_codex_extracts_model_from_toml`（temp 路徑斷言），未動。

驗收條件：
- AC-062-06：原始碼已修復（非零退出＋明確錯誤訊息），待 platform 重新建置並部署 bin 後以 `timeout 20 ommd session attach nonexistent-id </dev/null` 黑箱驗證預期非零退出碼。
- AC-062-01～05：依 PM 判定不實作，不在此 PR 範圍；詳見 docs/acceptance/SA-082.md PM 判定段。

本輪不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。

**已合入：** PR #234 fa837a748877ab946fc8a54831e10ff38f46b5f9（pr_merge.py）
