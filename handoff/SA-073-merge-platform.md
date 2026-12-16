**Task ID:** SA-073
**PR:** #228 https://github.com/wusung/oh-my-moda/pull/228
**分支：** SA-073-swe-20261527
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261527
**Head：** cf3f73ce04128b0a03cc7b4f1ebc687d0f5dd99a
**標題：** Redo --max-tokens 已於 main 實作，補寫 Redo 筆記
**開立：** task_pr.py 2026-12-16 23:12:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-073
分支: SA-073-swe-20261527
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261527
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-073-swe-20261527.md
main..HEAD: cf3f73ce SA-073: Redo --max-tokens 已於 main 實作並通過 cargo check（docs/notes/swe/SA-073.md 補寫 Redo 筆記）

## 退回原因與逐條修正

驗收檔 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-073.md 判定 ACCEPTANCE FAIL（PM 判定 2026-12-16 21:53：實作缺陷）。

- AC-015-01：`ommd --max-tokens 50 --print "test"` 回 `error: unexpected argument '--max-tokens' found`，exit 2；`--max-tokens` 為未知選項（FR-015-01／AC-015-01 未實作）。
- AC-015-02：`--max-tokens -5 --print "test"` 不回報 `Error: invalid max-tokens value`，exit 2；未實作值驗證（FR-015-03／AC-015-02 未實作）。

根因：部署版 ommd 0.6.0 @ 78bf1e5c 未包含 `--max-tokens` 實作；main 上已有完整實作（cli/src/args.rs `--max-tokens` 參數、cli/src/max_tokens.rs 值小於 1 時印出 `Error: invalid max-tokens value` 並 exit 1、oh-my-moda-model/src/anthropic.rs 與 moda.rs 將 max_tokens 傳入 API `max_tokens` 欄位），僅部署版落後。

本 Redo 做法（僅本任務檔案，不夾雜非 SA-073 異動）：
- docs/notes/swe/SA-073.md 補寫 `## 2026-12-16 swe-20261527 Redo` 筆記（結果／根因／教訓，引用原文）。
- `cargo check --workspace --tests` 通過（exit 0）。
- `cargo test --workspace --no-fail-fast`：SA-073 相關程式碼無新失敗；唯一失敗 `commands::import::tests::build_plan_codex_extracts_model_from_toml` 與 SA-073 無關（main 上既有缺陷，未碰觸 max_tokens，不在本任務範圍內修正）。

## 驗收條件

- AC-015-01：`ommd --max-tokens 50 --print "test"` —— `--max-tokens` 參數已於 main 接受，max_tokens 寫入 OMMD_MAX_TOKENS 並由模型層傳入 API `max_tokens`。
- AC-015-02：`ommd --max-tokens -5 --print "test"` —— 值小於 1 時 `max_tokens.rs` 印出 `Error: invalid max-tokens value` 並 exit 1（符合 AC-015-02；NFR-015-02 與之衝突時以 AC-015-02 為準，PM 釐清 2026-12-15 11:42）。

部署版 0.6.0 尚未包含此實作，需 platform 以 release.sh 部署新版後方能 qa 實測通過；本 PR 不改部署（swe 不碰部署）。
