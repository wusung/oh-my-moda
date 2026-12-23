**Task ID:** PR-646-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #646（分支 `pr/promote-gate-v080`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 039b7e02a14765a38f11cc005d13c3a492d9cf13
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-646/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-646/PR.diff | 881／28 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-646/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-646/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-646/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `039b7e02a14765a38f11cc005d13c3a492d9cf13`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-646-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 039b7e02a14765a38f11cc005d13c3a492d9cf13
**Review：** PASS

摘要：已讀完整 diff，並對照 main tree 的 release.sh、release-plan.sh、lib-release.sh、backlog.py、task_ids.py、main_merges.py 與 PROMOTE-GATE-not-delivered-coordinator.md。改動符合 commit 宣稱的第一個 PR 範圍：沿用原判定與只含文件的合併只對 0.8.0 生效；本版不交付標記只對指定版號的主線生效，寫入時拒絕 Deployed，標記後又回到 Deployed 時照常擋；hotfix 不套用。沒有合併清單、讀不到 git 紀錄或找不到 rc 鏈時都從嚴處理。verdicts() 改用一次 git log -p，判定時間的語意與舊版相同。release.md、scripts.md 已同步更新，未見繞過防護、憑證外洩或備份檔。

限制：本審查只讀，沒有執行測試；unittest 與 release-e2e 的結果是 coordinator 自述，未經本審查驗證。

不擋合併的提醒（供第二個 PR 參考）：沿用原判定以判定時間對應本線 rc，只排除早於本線 rc.1 的判定。本線 rc.1 之後、實際針對他線 rc（例：v0.9.0）所做的判定，backlog 沒有版號可分辨，仍會被沿用。原門檻同樣不分辨判定屬於哪條線，但沿用會放大影響範圍；開放 v0.9.0、v0.10.0 前應一併處理。
