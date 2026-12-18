**Task ID:** SA-073
**PR:** #323 https://github.com/wusung/oh-my-moda/pull/323
**分支：** SA-073-swe-20261709
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261709
**Head：** 92597cc110469da89799a6bb4b9ebd8d42cfafab
**標題：** Redo --max-tokens 實作已在 main，驗收失敗係部署二進位過時（0.6.0 @ 78bf1e5c）
**開立：** task_pr.py 2026-12-18 17:10:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-073
分支: SA-073-swe-20261709
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261709
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-073-swe-20261709.md
main..HEAD: 92597cc11 SA-073: Redo --max-tokens 實作已在 main，驗收失敗係部署二進位過時（0.6.0 @ 78bf1e5c），無程式碼缺陷需修正

**純文件：** 是

改了哪些檔與原因：
- docs/notes/swe/SA-073.md：補寫 `## 2026-12-18 swe-20261709 Redo` 節，記錄 QA 驗收失敗係針對部署二進位 ommd 0.6.0 @ 78bf1e5c（未包含 main 上的 --max-tokens 實作），本 worktree 程式碼無缺陷；cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 均通過（0 失敗）。

--max-tokens 代碼實作（args.rs 旗標、max_tokens.rs 值驗證＋OMMD_MAX_TOKENS 注入、anthropic.rs/moda.rs 傳入 API max_tokens）已在 main 完成（commit 712a81a44 ⊆ main），本 Redo 不改程式碼、不碰部署。

## 驗收條件
- AC-015-01：`ommd --max-tokens 50 --print "test"` —— `--max-tokens` 參數已於 main 接受，max_tokens 寫入 OMMD_MAX_TOKENS 並由模型層（anthropic.rs、moda.rs）傳入 API `max_tokens` 欄位。部署版 0.6.0 尚未包含此實作，需 platform 部署新版後方能 qa 實測通過。
- AC-015-02：`ommd --max-tokens -5 --print "test"` —— 值小於 1 時 `max_tokens.rs` 印出 `Error: invalid max-tokens value` 並 exit 1（符合 AC-015-02；NFR-015-02 與之衝突時以 AC-015-02 為準，PM 釐清 2026-12-15 11:42，錯誤為純文字例外）。

**已合入：** PR #323 b1edcf32bc36f661a7cfa1b2e7e23ce6eb36ac2a（pr_merge.py）
