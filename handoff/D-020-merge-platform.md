**Task ID:** D-020
**PR:** #195 https://github.com/wusung/oh-my-moda/pull/195
**分支：** D-020-swe-20261453
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261453
**Head：** 744b3be8315251aa409002da9ffdc15ef6ed26a3
**標題：** Redo D-020 互動模式非法 UTF-8 輸入不終止 session（修法已就緒，待部署重驗）
**開立：** task_pr.py 2026-12-16 12:10:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-020（Redo：驗收失敗退回）
**派工單:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261453/handoff/D-020-swe-20261453.md（本 worktree 未檢出；該檔已在 Redo commit a87726e5 中與 backlog 一同從本分支移除，內容仍保留於 main，已依其步驟執行）
**分支:** D-020-swe-20261453
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261453
**Head:** 744b3be8 D-020: Redo 驗收失敗，補 Redo 筆記（修法已就緒，待部署重驗）
**git log --oneline main..HEAD:** (空；本分支為 main 祖先，程式碼與 main 同樣已含 D-020 修法 94bd91f1)
**退回原因（依驗收檔 docs/acceptance/D-020.md 與 PM 判定）：**
- QA 實測 FAIL：部署建 `78bf1e5c` 原始碼層不含 D-020 修法。條件 #1（tty 無 IUTF8，非法 UTF-8 輸入應警告並丟棄、不得 kill session）❌；條件 #2（啟動 best-effort tcsetattr 設 IUTF8，失敗不致命）❌；條件 #3 ✅（非 TTY 明確報錯，rc=125）。PM 於 2026-12-16 11:56 判定 ACCEPTANCE FAIL，分類實作缺陷，backlog 改 Redo。
**改了哪些檔與原因:**
- docs/notes/swe/D-020.md：補 `## 2026-12-16 swe-20261453 Redo` 筆記（結果／根因／教訓，僅事實）。
- 程式碼：本次無異動。修法 (a) `read_until(b'\n')`＋`from_utf8_lossy`，TTY 模式警告＋`Skip` 回到提示符、非 TTY 維持錯誤並 exit 1；(b) `interactive.rs` 呼叫 `enable_iutf8()`（best-effort，失敗忽略）；(c) --print／非 TTY 非法 UTF-8 引數明確報錯。以上於 commit 94bd91f1 已實作，本分支與 main 無差異，故本 Redo 不改程式碼。
**驗收條件:** (a) 互動模式非法 UTF-8 輸入不終止 session（警告＋丟棄該行）；(b) 啟動 best-effort 設 IUTF8 非致命；(c) --print／非 TTY 對非法 UTF-8 明確報錯並非零退出碼。
**後續:** 本 PR 併入 main 後，由 platform 發布含修法的新建置並重跑 QA，PM 再判定驗收；backlog 狀態由 lead／PM 變更（本 PR 不動 backlog）。
