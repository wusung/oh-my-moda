**Task ID:** PR-1203-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1203（分支 `pr/ommd-progress-watch`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** b368e91053211b90d8e66aafd37a159ad8598cca
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1203/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1203/PR.diff | 250／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1203/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1203/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1203/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b368e91053211b90d8e66aafd37a159ad8598cca`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1203-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b368e91053211b90d8e66aafd37a159ad8598cca
**Review：** PASS

判定摘要：PR #1203 僅新增 swe-ommd 停滯檢查（scripts/py/ommd_progress.py）並將其接入 scripts/patrol.sh 600 秒安全網輪詢，同步更新 .claude/skills/oh-my-moda-workflow/reference/automation.md 與 scripts.md，並新增 scripts/tests/test_ommd_progress.py。改動與 commit 訊息宣稱一致（30 分鐘無 commit／檔案改動 → 叫右 pane 查並通知使用者）：OMMD_STALL_SEC=1800（30 分鐘）、OMMD_STALL_RENOTIFY=3600（60 分鐘）與文件描述相符；右 pane busy 時不送 prompt、下一輪重試；不對左 pane 送任何輸入；進展簽章包含 HEAD、git status --porcelain 與改動檔 mtime，對話紀錄變長不計入進展；狀態持於 docs/coordination/.pump/ommd-progress（JSON）。測試斷言已逐條與實作對照，行為一致；未見可重現的正確性缺陷、錯誤被吞掉、既有行為刪除、無關改動、防護繞過（hooks／git-guard／merge-guard／權限設定）或憑證外洩；reference 檔已與程式碼同步更新，無流程腳本讀錯文件內容的情事。無足以構成 FAIL 的未達成驗收條件。

**備註：**
- patrol.sh 會把每輪非 OK/WAIT\*/SKIP 的輸出（含 STALLED、NOTIFIED）寫入 patrol.log：Python 端只節流通知（3600 秒），不節流日誌，巡檢期間持續停滯會連續寫日誌，屬設計取捨而非缺陷。
- panes() 指派同 tab 中第一個非 claude pane 為左 pane；若同 tab 存在多個非 claude pane，左 pane 指認可能歧義。
- ommd_progress.py 呼叫失敗時，patrol.sh 的 case 會將空字串寫入日誌（產生空 log 列）。
