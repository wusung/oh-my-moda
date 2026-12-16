## 2026-12-15 swe-20261408

**結果**：merge-guard 仍 FAIL，原因：「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」（handoff/SA-206-swe-ommd-task-mismatch-defect-verify-fail.md，PR #165 head cfc227f3）。本輪僅補入本筆記，不動 crates/；程式碼變更仍止於 cfc227f3 的 scripts/py/qa_acceptance_SA206_task_mismatch.py。

**根因**：cfc227f3 新增 QA 驗收腳本後，PR 說明未加 `**純文件：** 是` 豁免標籤；task_guard 依 crates/ 與 Cargo.* 無異動判定為程式碼任務缺程式碼，遂擋下。

**教訓**：crates/ 與 Cargo.* 無異動的任務，重推前必須在 PR 說明加 `**純文件：** 是`；QA 腳本執行結果已與驗收條件一致（QA-ACCEPTANCE FAIL，session task='SA-076-swe-ommd'）。
