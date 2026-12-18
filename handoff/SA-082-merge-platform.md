**Task ID:** SA-082
**PR:** #336 https://github.com/wusung/oh-my-moda/pull/336
**分支：** SA-082-swe-20261737
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261737
**Head：** b3633faeb55653ab3078926cc4c67066a8651243
**標題：** Redo 原始碼已含 AC-062-06 修復，僅補寫 swe 筆記
**開立：** task_pr.py 2026-12-18 21:50:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純文件：** 是

Task ID: SA-082
分支：SA-082-swe-20261737
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261737
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-082-swe-20261737.md

背景：SA-082 在 backlog 為 Redo（驗收未通過）。PM 判定（2026-12-18 13:00:24）：AC-062-06 ❌（ommd session attach nonexistent-id 退出碼 0 而非非零，違反 AC-062-06/FR-062-07），分類實作缺陷；AC-062-01~05 ⏭（無頂層子命令，非實作缺陷）。

git log --oneline main..HEAD：
b3633faeb SA-082: Redo 原始碼已含 AC-062-06 修復（不存在 id 非零退出），本輪無程式碼變更，僅補寫 swe 筆記；驗收失敗係已部署 bin 未重新建置

本次修正與原因：
- 原始碼層面：`crates/oh-my-moda-cli/src/commands/session/{attach,logs,stop,kill,rm,respawn}.rs` 對不存在的 id 已皆 `eprintln("Session not found: {id}")` 並 `std::process::exit(1)`（f386871d / e5aaa658，已合入 main 並為本分支 HEAD 8215331e5 之祖先，merge-base --is-ancestor 確認），本 worktree 原始碼已無缺陷；故本輪**無程式碼變更**。
- 驗收仍顯示 FAIL 原因：驗收以「已部署 bin @78bf1e5c（ommd 0.6.0）」黑箱實測為準，該 bin 舊於原始碼修正且尚未重新建置/部署；新 deployed bin @236be0e5c（v0.7.0-rc.4）已包含修復，但 QA 尚未重驗（驗收檔第 46 行「重驗（待 qa）」）。
- AC-062-01~05：PM 已判定非 ommd 實作缺陷（已部署 bin 未暴露頂層背景會話子命令），依範圍規則不實作，不在此 PR。

驗證（本機 worktree）：
- `cargo check --workspace --tests`：通過（Finished dev profile）。
- `cargo test --workspace --no-fail-fast`：絕大部分通過；4 個失敗皆為預先存在且與本任務無關的測試（d018_input_echo 2 失敗、sa201_paste_collapse 2失敗），與背景會話子命令無關，未動。

驗收條件：
- AC-062-06：原始碼已修復（非零退出＋明確錯誤訊息），待 platform 重新建置並部署 bin 後以 `timeout 20 ommd session attach nonexistent-id </dev/null` 黑箱驗證預期非零退出碼。
- AC-062-01~05：依 PM 判定不實作，不在此 PR 範圍；詳見 docs/acceptance/SA-082.md PM 判定段。

本輪不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。

**已合入：** PR #336 fba14da538d35c851c5957ecdb3f5c57686365b1（pr_merge.py）
