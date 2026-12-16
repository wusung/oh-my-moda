**Task ID:** D-020
**PR:** #195 https://github.com/wusung/oh-my-moda/pull/195
**分支：** D-020-swe-20261453
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261453
**Head：** e57770a678c94da34746a8e847b7493ba1265545
**標題：** Redo D-020 互動模式非法 UTF-8 輸入不終止 session（修法已就緒，待部署重驗）
**開立：** task_pr.py 2026-12-16 13:10:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-020
**分支:** D-020-swe-20261453
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261453
**派工單:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261453/handoff/D-020-swe-20261453.md（本 worktree 未檢出；內容保留於 main commit a87726e5，已依其步驟執行）
**git log --oneline main..HEAD:**
e57770a6 D-020: swe-20261462 補 12-16 筆記，說明 merge-guard 純文件條件與部署阻塞
744b3be8 D-020: Redo 驗收失敗，補 Redo 筆記（修法已就緒，待部署重驗）
**改了哪些檔與原因:**
- docs/notes/swe/D-020.md：補 `## 2026-12-16 swe-20261462` 節（結果／根因／教訓，僅事實）。
本次無程式碼異動：D-020 修法（line_input.rs：非法 UTF-8 行於 TTY 警告＋丟棄、session 繼續；非 TTY stdin 報錯並 exit 1；啟動 best-effort 設 IUTF8，失敗忽略；interactive.rs 呼叫 line_input，以 Skip 回到提示符）已於 commit 94bd91f1 併入 main，故本分支與 main 的淨改動僅此筆記。
**驗收條件:** (a) 互動模式非法 UTF-8 輸入不終止 session（警告＋丟棄該行）；(b) 啟動 best-effort 設 IUTF8，失敗不致命；(c) --print／非 TTY 對非法 UTF-8 明確報錯並非零退出碼。以上修法已在 main；QA 實測 FAIL 係因部署建 78bf1e5c 原始碼層不含修法，條件 #1／#2 須待 platform 發布含修法新建置並重跑 QA（屬「等其他任務部署後補驗」，本任務不實作）；條件 #3 已通過（非 TTY 明確報錯，rc=125）。
**純文件：** 是

**已合入：** PR #195 93469570da9a5d6cf68f56cfa1cc999c5a23580e（pr_merge.py）
