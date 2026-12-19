**Task ID:** SA-060-swe-ommd-handoff-location-defect
**PR:** #403 https://github.com/wusung/oh-my-moda/pull/403
**分支：** SA-060-swe-ommd-handoff-location-defect-swe-20261853
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-handoff-location-defect-swe-20261853
**Head：** 4fca78eaac0957d08851d8a90d0aabc7c9dbcb15
**標題：** SA-060: ommd handoff location defect
**開立：** task_pr.py 2026-12-19 23:28:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-060-swe-ommd-handoff-location-defect
**分支：** SA-060-swe-ommd-handoff-location-defect-swe-20261853
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-handoff-location-defect-swe-20261853

**本次修正與原因：** merge-guard FAIL（SA-060-swe-ommd-handoff-location-defect-verify-fail.md 原文）：「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」。前一輪重推（7c7fdbe6d）的 PR 說明與 PR 紀錄原文相同，task_pr.py 同-head 重推判定為「相同內容重推不會改變結果」而擋下。本輪 commit docs/notes/swe/SA-060-swe-ommd-handoff-location-defect.md（結果／根因／教訓）產生新 head 4fca78eaa，並在 PR 說明註記「**純文件：** 是」。本任務核對 ommd Rust 庫（crates/ 與 oh-my-moda-cli）全無 handoff 檔案寫入或路徑決定邏輯（全部 .rs 無 handoff 字串引用），handoff 放置由外部代理行為與 AGENTS.md §4.1 B.7（倉庫根目錄 handoff/）管制，非 ommd 程式碼缺陷，故無程式碼可修。

**驗收條件：**
- PR 說明註記「**純文件：** 是」，與 merge-guard 退回原因（純文件任務）對應；
- merge-base..HEAD 無 crates/ 程式碼異動（僅文件，不動產品程式碼）；
- cargo check --workspace --tests 通過；
- cargo test --workspace --no-fail-fast 全部通過（本地 0 個失敗；sa201_paste_collapse 4 測試皆 ok，CI 為最終判定）；
- PR #403 重新提交 review。

**git log --oneline main..HEAD：**
4fca78eaa SA-060-swe-ommd-handoff-location-defect: 記錄 merge-guard 重推根因與純文件教訓
7c7fdbe6d SA-060-swe-ommd-handoff-location-defect: 補記純文件任務標註與 sweep 筆記（merge-guard 重推）
591a8edb0 SA-060-swe-ommd-handoff-location-defect: 確認 ommd 無 handoff 寫入程式碼可修
