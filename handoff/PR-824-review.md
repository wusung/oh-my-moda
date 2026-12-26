**Task ID:** PR-824-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #824（分支 `pr/team-decides`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 65f9a37ace31f2518fed5a4bd81e1d9772a73485
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-824/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-824/PR.diff | 4／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-824/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-824/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-824/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `65f9a37ace31f2518fed5a4bd81e1d9772a73485`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-824-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 65f9a37ace31f2518fed5a4bd81e1d9772a73485
**Review：** PASS

本 PR 只在 AGENTS.md、reference/roles.md、tasks/coordinator.md 各新增「流程與設計由 lead、pm、2 自行決定」規則，共 4 行，無刪除。內容符合 commit 宣稱目的，也符合 handoff/PROC-team-decides-coordinator.md「要做」第 1 項；第 2、3 項（盤點、通知）不屬本 PR diff 範圍。上報使用者的四類例外（權限、破壞性且不可逆操作、資源上限、合約成本）與既有 AGENTS.md 條文一致。自動檢查列出的 AGENTS.md:18、tasks/coordinator.md:59 疑似憑證行不在本次新增內容中。

**備註：**
- tasks/coordinator.md:36 仍把「兩個角色意見衝突」列為上報使用者條件；新規則（同檔 :33）指定流程面由 2、技術面由 lead、需求面由 pm 定案，且其例外清單不含意見衝突。建議後續將該條限縮或刪除。
- tasks/coordinator.md:39 的既有清單另有「要推翻使用者先前裁示的管理意圖」，三處新條文列舉的上報項目未提及。建議註明該條是否仍適用。
- 新條文以「2」指稱 coordinator，但 reference/roles.md:22 與 tasks/coordinator.md:1 記載其 tab label 為 `1`。建議改寫為「coordinator」，或同步更新 tab label 記載。
- 本 PR 合併後，coordinator 需依 reference/roles.md §8.2 向常駐角色廣播 AGENTS.md 更新。
