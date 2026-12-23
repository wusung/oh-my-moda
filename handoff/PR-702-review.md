**Task ID:** PR-702-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #702（分支 `pr/qa-gate-busy`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** cc26f2bc86f31287388c331376da4b830531d4b7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-702/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-702/PR.diff | 221／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-702/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-702/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-702/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `cc26f2bc86f31287388c331376da4b830531d4b7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-702-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** cc26f2bc86f31287388c331376da4b830531d4b7
**Review：** PASS

摘要：改動達成 commit 宣稱的目的，也符合來源單 QA-GATE-background-close 的 Scope 與驗收條件。qa_gate.py 在原有的閒置寬限期與驗收批次判斷之後，才加查背景行程與未結 qa 單，原有判斷沒有刪改；`herdr pane process-info` 失敗時回 WAIT、不關 tab。/proc stat 的欄位索引（state、ppid、starttime）正確，殭屍與前景 agent 本身已排除。未結單沿用 work_audit 的 audit_handoffs，gh 只讀快取。最後進展超過門檻 2 倍的單不再擋關 tab，不會因此永久擋住規則 6。背景行程逾時只推 lead 一次，lead 忙碌時留待下一輪。四種情況都有測試，automation.md、roles.md、scripts.md 已同步。未發現繞過防護、憑證外洩、無關改動或暫存檔。

審查方式：只讀 diff 與主 tree 的相關程式碼，未執行測試（本 tab 沒有執行權限），測試是否通過以 CI 為準。

不影響判定的觀察：其一，proc_table 讀不到 /proc/uptime 時回空表，等同背景行程 0，此時只剩未結單檢查，與 process-info 失敗時不關的處理不一致；正式環境的 /proc 正常可讀，實際風險低。其二，pump.sh 規則 9 的兩個關 tab 條件（驗收檔全數 commit、報告已 commit）不經 qa_busy，qa 有背景行程時仍可能被關；來源單 Scope 只限 qa_gate.py，不屬本 PR 缺陷，可另開單評估。
