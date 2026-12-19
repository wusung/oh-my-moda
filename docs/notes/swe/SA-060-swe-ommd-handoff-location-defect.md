## 2026-12-19 swe-20261857

結果：merge-guard FAIL，「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」（SA-060-swe-ommd-handoff-location-defect-verify-fail.md 原文）。

根因：前一輪（591a8edb0）已核對 ommd Rust 庫全無 handoff 檔案寫入與路徑決定邏輯（crates/ 與 cli/ 全部 .rs 無 handoff 字串引用），tree 上無程式碼異動；handoff 放置由外部代理行為與 AGENTS.md §4.1 B.7（倉庫根目錄 handoff/）管制，非 ommd 程式碼缺陷。本 PR 為純文件／驗證任務，但先前 PR 說明未註記「**純文件：** 是」，被 merge-guard 擋下。

教訓：純文件／無 crates/ 異動的 task PR 重推時，說明必須註記「**純文件：** 是」且與退回檔內容不同（否則 task_pr.py 視為相同內容重推 FAIL）；僅改說明重推，在退回原因含「純文件」時可放行，無須改程式碼。
