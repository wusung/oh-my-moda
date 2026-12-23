**Task ID:** PR-702-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #702（分支 `pr/qa-gate-busy`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 378f9bb7184db00e6e6b67988b69697c1b1a9b7f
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `378f9bb7184db00e6e6b67988b69697c1b1a9b7f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-702-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 378f9bb7184db00e6e6b67988b69697c1b1a9b7f
**Review：** PASS

摘要：已讀完整 diff，並對照主樹的 qa_gate.py、work_audit.py、pr_lib.py 與需求單 QA-GATE-background-close-coordinator.md。改動符合 commit 宣稱與需求單三項 Scope：關 qa tab 前先查 pane 行程樹的背景行程，以及交給 qa 的未結單（沿用 work_audit 的範圍與結案判定，超過門檻 2 倍即不再擋）；背景行程逾 2 小時改推 lead 一次、不關 tab；patrol.log 寫明背景行程數與未結單數。/proc stat 欄位索引（state、ppid、starttime）正確，process-info 失敗時回 WAIT 不關，plan 模式不寫檔、不推送。原有寬限期、驗收批次、逾時通知邏輯未刪改，四種情況都有測試，automation.md、roles.md、scripts.md 同步更新。未見繞過防護、憑證外洩、無關改動或備份檔。

審查限制：本輪只有讀取權限，未執行測試，也未實測 `herdr pane process-info` 的輸出格式；這兩點依據需求單 Reply 記載的作者實測（unittest 883 OK、qa pane 背景行程 0、lead pane 2），以 CI 結果為準。
