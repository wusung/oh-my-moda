## 2026-12-19 swe-20261857

結果：merge-guard FAIL，「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」（SA-060-swe-ommd-handoff-location-defect-verify-fail.md 原文）。

根因：前一輪（591a8edb0）已核對 ommd Rust 庫全無 handoff 檔案寫入與路徑決定邏輯（crates/ 與 cli/ 全部 .rs 無 handoff 字串引用），tree 上無程式碼異動；handoff 放置由外部代理行為與 AGENTS.md §4.1 B.7（倉庫根目錄 handoff/）管制，非 ommd 程式碼缺陷。本 PR 為純文件／驗證任務，但先前 PR 說明未註記「**純文件：** 是」，被 merge-guard 擋下。

教訓：純文件／無 crates/ 異動的 task PR 重推時，說明必須註記「**純文件：** 是」且與退回檔內容不同（否則 task_pr.py 視為相同內容重推 FAIL）；僅改說明重推，在退回原因含「純文件」時可放行，無須改程式碼。

## 2026-12-19 swe-20261859

結果：merge-guard FAIL，「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」（SA-060-swe-ommd-handoff-location-defect-verify-fail.md，head 7c7fdbe6d 段原文）。

根因：上一輪重推（7c7fdbe6d）的 PR 說明與 PR 紀錄原文相同，task_pr.py 同-head 重推要求標題與說明皆須變更且原因需含「純文件」才放行，說明重複被判「相同內容重推不會改變結果」。ommd Rust 庫確實無 handoff 檔案寫入或路徑決定邏輯（crates/ 與 cli/ 全部 .rs 無 handoff 字串引用），本任務屬純文件／驗證任務，無程式碼可修。

教訓：同 head 重推時 PR 說明必須與紀錄不同並註記「**純文件：** 是」；先 commit docs/notes/swe/ 筆記產生新 head，再以 task_pr.py --body-file 重推，不可只重送相同說明。

## 2026-12-19 swe-20261863

結果：merge-guard FAIL（head 4fca78eaa），原因同前兩輪（SA-060-swe-ommd-handoff-location-defect-verify-fail.md 原文）：「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」。

根因：分支 head 未前進（4fca78eaa 與 PR 紀錄相同 head）；task_pr.py step 1 以 verify-fail.md 鎖定目前 head，標題與說明皆未變，判定為「相同內容重推不會改變結果」而 FAIL。核對 ommd Rust 庫（crates/ 與 cli/）全部 .rs 無 handoff 字串引用；handoff 檔案放置由外部代理行為與 AGENTS.md §4.1 B.7（倉庫根目錄 handoff/）管制，非 ommd 程式碼缺陷，無程式碼可修。

教訓：純文件／無 crates/ 異動的 task PR 重推，必須先在分支 commit 產生新 head（本輪以 docs/notes/swe/ 筆記），再以 `task_pr.py open --body-file` 傳入與既存紀錄不同且含「**純文件：** 是」的新說明；不可只重送相同標題與說明。
