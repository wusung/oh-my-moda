**Task ID:** PR-366-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #366（分支 `pr/fix-prefix-task-id`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 12eb4524b7d9e81f384e222adad61dd46b5aa0ad
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-366/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-366/PR.diff | 53／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-366/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-366/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-366/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `12eb4524b7d9e81f384e222adad61dd46b5aa0ad`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-366-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 12eb4524b7d9e81f384e222adad61dd46b5aa0ad
**Review：** PASS

本 PR 修復 PR #364 退回檔誤寫成 `<分支>-verify-fail.md` 的缺陷：fix 前綴分支（lead 以 FIX-x 派 swe 時分支為 `FIX-x-swe-<n>`，ID 為 `FIX-x`）比 PR 紀錄 ID 長時，`scripts/py/pr_lib.py` 的 `task_record` 會由長到短比對分支前綴的 `handoff/<ID>-merge-platform.md`（以 `**分支：**` 欄精確比對，完整分支紀錄優先），新增 `record_rid` 回傳 fix 分支的紀錄檔名 ID；`scripts/py/pr_gc.py` 的退回 PR 判定與 `scripts/py/pr_merge.py` 的收尾單 Task ID 改以 `record_rid`，使退回檔、收尾 ID 及 GC 的 swe-tab 掃描都以紀錄 ID（`FIX-x-*`）而非完整分支名，無紀錄時回退為分支名（與舊行為一致）。reference 文件 `.claude/skills/oh-my-moda-workflow/reference/lifecycle.md` 已同步說明規則 10／merge-guard 規則 4 的固定前綴與以紀錄檔名取 ID 的機制；新增 `scripts/tests/test_pr_lib.py::FixRecordId` 三個測試涵蓋 swe 後綴、coord 後綴與精確分支優先、無紀錄回退、task 分支不受影響。檢查結果：無正確性缺陷、無刪除既有行為、無無關改動、未繞過 hooks／git-guard／merge-guard／權限設定、無憑證或憑證路徑外洩（checks.md 標記的 `scripts/py/pr_lib.py:100` "openai-key" 為 docstring 中 "task-mismatch" 內的 "sk-" 子字串誤報，且該行未在本 PR diff 內）。建議合入 main。
