**Task ID:** PR-870-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #870（分支 `pr/ommd-live-2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d962f3c26bf3c04ae94824b669b2d9dcd0a31d73
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/PR.diff | 318／22 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d962f3c26bf3c04ae94824b669b2d9dcd0a31d73`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-870-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d962f3c26bf3c04ae94824b669b2d9dcd0a31d73
**Review：** PASS

判定：PR #870（pr/ommd-live-2，head d962f3c26bf3c04ae94824b669b2d9dcd0a31d73）將 swe-ommd 從「常駐試跑（成果不進系統）」改為「正式接任務，以 ommd 執行，成果經 task PR、review、CI 進入 main」，並同步更新 skill reference 與相關腳本。完整讀畢 diff（318 增／22 刪）與新增測試，未發現可重現的正確性缺陷；各改動與既有流程（lib-roles.sh、roles.md、swe_seq.py、swe_facts.py、merge_facts）內部一致，採 fail-closed（gh 查詢失敗即不派、試跑衝突不帶入、start.sh 遇 ommd 工作中即退），未刪除既有防護，亦無憑證外洩或無關改動。

備註：
- scripts/py/swe_ommd_dispatch.py 的 open_pr_heads 依賴 gh 與 GitHub 網路，查詢失敗會 FAIL 不派（fail-closed，設計取捨，非缺陷）。
- scripts/swe-ommd-reload.sh 修正 SESS_ID 截斷（%-swe-*），使正式任務 <TaskID>-swe-<n> 不會被誤判為 mismatch（舊版 %-swe-ommd 無法截斷 formal 任務）。
- scripts/swe_facts.py 新增 formal 任務交接單直接命中（<TaskID>-swe-<n>.md），避免誤找 *-swe-ommd.md。
- scripts/ommd-watch-monitor.sh 移除「無違規則寫紀錄並叫醒 triage」的 else 分支（2026-12-27 決策，避免每 3 分鐘寫死紀錄）。
