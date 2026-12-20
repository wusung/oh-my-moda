**Task ID:** PR-505-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #505（分支 `pr/dispatch-taskid-check`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 587afecea1b3998a95a8449e44938e8e7a580442
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/PR.diff | 479／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `587afecea1b3998a95a8449e44938e8e7a580442`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-505-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 587afecea1b3998a95a8449e44938e8e7a580442
**Review：** PASS

本 PR 新增 scripts/py/dispatch_check.py，並在 herdr-prompt-guard.sh（#0b，fail-closed）、swe-redo-start.sh（派工前 check，不符不派並記 .redo-<ID>；req-file 取代 ls\|head -1，修正 sa/ 同號不同檔派錯 REQ）、swe-fix-start.sh（--warn-only 僅警告）中整合；同步更新 guards.md／handoff.md／scripts.md 三份 reference，並補上 hooks-test 與 test_dispatch_check 單元測試。審查完整 diff（9 檔，479+/3-）：回傳規則與 backlog 解析（殘列不覆蓋、裸 REQ 編號不算、同號以 slug 區分）、Task ID 取用（`**Task ID:**` 行或檔名後綴）、REQ 對應（至少一個屬該列）、豁免（子單 WARN、出版線／自動 ID WARN）、hook fail-closed 與測試覆蓋皆正確，未發現正確性 bug、未刪除既有行為、未繞過防護、無憑證外洩、無備份暫存檔、無無關改動。實作與 commit 宣稱（TASKID-REQID-mismatch）及 handoff.md §4.1 一致，可合入。
