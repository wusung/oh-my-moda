**Task ID:** SA-073
**PR:** #228 https://github.com/wusung/oh-my-moda/pull/228
**分支：** SA-073-swe-20261527
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261527
**Head：** 2d060213cbc1c56bf8af2303936820754ebf46f1
**標題：** Redo --max-tokens 已於 main 實作，補寫 Redo 筆記
**開立：** task_pr.py 2026-12-16 23:26:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-073
分支: SA-073-swe-20261527
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261527
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-073-swe-20261531.md
main..HEAD: 2d060213 SA-073: merge-guard 純文件任務標註，補寫 swe-20261531 筆記；cf3f73ce SA-073: Redo --max-tokens 已於 main 實作並通過 cargo check（docs/notes/swe/SA-073.md 補寫 Redo 筆記）

**純文件：** 是

## 退回原因與逐條修正

merge-guard FAIL（PR #228，head cf3f73ce）：crates/ 沒有任何程式碼異動；純文件任務 PR 說明未標註「**純文件：** 是」。

修正（僅本任務檔，不夾雜非 SA-073 異動）：
- docs/notes/swe/SA-073.md 補寫 `## 2026-12-16 swe-20261531` 筆記（結果／根因／教訓，引用 SA-073-verify-fail.md 原文）。
- --max-tokens 代碼實作（args.rs 參數、max_tokens.rs 值驗證、anthropic.rs/moda.rs 傳入 API max_tokens）已在 main 完成，本 Redo 不改程式碼、不碰部署。
- PR 說明標註「**純文件：** 是」，供 merge-guard 放行。

## 驗收條件

- AC-015-01：`ommd --max-tokens 50 --print "test"` —— `--max-tokens` 參數已於 main 接受，max_tokens 寫入 OMMD_MAX_TOKENS 並由模型層（anthropic.rs、moda.rs）傳入 API `max_tokens` 欄位。
- AC-015-02：`ommd --max-tokens -5 --print "test"` —— 值小於 1 時 `max_tokens.rs` 印出 `Error: invalid max-tokens value` 並 exit 1（符合 AC-015-02；NFR-015-02 與之衝突時以 AC-015-02 為準，PM 釐清 2026-12-15 11:42，錯誤為純文字例外）。
- 部署版 0.6.0 尚未包含此實作，需 platform 以 release.sh 部署新版後方能 qa 實測通過；本 PR 不改部署（swe 不碰部署）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #228 8b28fbf961a4b62956547c850da7983ef8399860（pr_merge.py）
