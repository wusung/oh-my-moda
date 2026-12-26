**Task ID:** SA-255
**PR:** #872 https://github.com/wusung/oh-my-moda/pull/872
**分支：** SA-255-swe-20262496
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-255-swe-20262496
**Head：** 759d5319522ab2f8cd834d77e442cc8120aa0fb6
**標題：** SA-255 Redo：修正多條啟動警告合併為單行的缺陷
**開立：** task_pr.py 2026-12-27 03:07:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
TASKPR OPEN

SA-255 Redo：修正多條啟動警告合併為單行的缺陷（驗收失敗退回，REQ-249 啟動歡迎畫面）

分支：SA-255-swe-20262496
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-255-swe-20262496/oh-my-moda
Commit：759d53195

## 逐條修正說明

1. `crates/oh-my-moda-cli/src/interactive.rs`（第 70 行前後）
   - 原：`eprintln!("{}", warnings.join(" ; "));` 將多條啟動警告擠成單行，違反 REQ-249 FR-249-01「每則警告各占一行、不合併」
   - 改：`for w in &warnings { eprintln!("{w}"); }`，逐條輸出警告，各佔一行
   - 同步更新內部註解，說明啟動警告每條一行、不合併，且警告可介於 Session、版本號、「Type /help for available commands.」之間

2. `docs/notes/swe/SA-255.md`
   - 追加 `## 2026-12-27 swe-20262496 Redo` 節，記錄結果、根因、教訓（各 1–3 行，只寫事實，引用原文）

## 驗收條件

- AC-249-01（三則警告情境：旗標棄用＋無效區段＋auto 生效）：已修正，多條警告各占一行，不合併
- AC-249-02（歡迎框標題「oh my jet」）：未變動，已符合
- AC-249-03（啟動不印建議清單）：已由 PM 劃歸 SA-210/v0.11.0，不在本 Redo 範圍
- AC-249-04（輸入列與狀態列分列）：代碼層面已分列（bottom_bar/layout.rs + render.rs），未變動
- AC-249-05（pty 線性化）：無法黑箱斷言列分列，原始碼已將 footer 置於提示列下一行

## 測試驗證

- `cargo check --workspace --tests --offline`：通過
- `cargo test --workspace --no-fail-fast --offline`：除 3 個先前既有失敗（copies_of_the_state、ac24_tls_certificate_failure_is_not_retried、model_lists_do_not_follow_cross_host_redirect，均在未修改的 crate，與本改動無關）外全綠

不合併、不移除 worktree、不直接執行 gh、不 prompt platform。

**已合入：** PR #872 ca92442472534446ecfbfd13a61f7ffdd576e154（pr_merge.py）
