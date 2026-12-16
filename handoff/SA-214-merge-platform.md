**Task ID:** SA-214
**PR:** #233 https://github.com/wusung/oh-my-moda/pull/233
**分支：** SA-214-qa-acceptance
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
**Head：** 51265e607adbdcf0b1d81bc346e975be5dca1ca3
**標題：** 還原非本任務異動至 main，僅保留 SA-214 swe 筆記並補本輪筆記
**開立：** task_pr.py 2026-12-17 00:12:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
分支: SA-214-qa-acceptance
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-swe-20261535.md
Head: 51265e60
git log main..HEAD:
51265e60 SA-214: 還原非本任務異動至 main，僅保留 SA-214 swe 筆記並補本輪（swe-20261535）筆記

改了哪些檔與原因：
- docs/notes/swe/SA-214.md：補寫 `## 2026-12-16 swe-20261535` 節（結果／根因／教訓，引用 handoff/SA-214-verify-fail.md 原文「task PR 不得改 handoff/」）。
- 其餘全部異動：已以 `git checkout main -- <檔>` / `git rm` 還原至 main 合流點，僅保留本任務文件；crates/ 與 main 相同（無 Rust 程式碼異動）；不新增 .sh；驗證指令寫進驗收報告 oh-my-moda/docs/acceptance/SA-214.md。

驗收條件：
本機 `cargo check --workspace --tests` 完成，無錯誤（僅既有警告）；`cargo test --workspace --no-fail-fast` 全綠（0 失敗）。
**純文件：** 是

**已合入：** PR #233 8b48c3dbfd24f1fceb29a51f216cb725fb50948d（pr_merge.py）
