**Task ID:** PR-1054-review-stuck
**From:** 推進器（scripts/py/review_stuck.py，規則 10c）
**To:** coordinator
**Assignee:** coordinator
**Background:** PR #1054 的 review tab 同一 head 已被回收 2 次（最後一次：開工 48 分仍無判定（狀態 done））。推進器不再自動為此 head 開 review，其他 PR 照常審查。
**PR head：** a2ca935bfb8512fd5da31100b8fb8faf204e534d
**review pane 最後 40 行（每次回收的完整紀錄見 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.pump/review-stuck-1054-a2ca935bfb85.txt）：**
```
❯ 請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1054-review.md（任務 PR
  #1054（SA-347-swe-20262713）review；只讀，判定寫在該單 Reply 區）。不要載入任何 skill（例外：專案 skill
  oh-my-moda-workflow、rust-build-hygiene）；交接單用絕對路徑；Edit 前先 Read，old_string 從 Read 輸出逐字複製。

∷ There's an issue with the selected model (nim/nemotron-3.5-super-120b). It may not exist or you may not have
  access to it. Run /model to pick a different model.

❯ 推進器（事實核對）：/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1054-review.md 的 Reply 區還沒有 PR head
  a2ca935bfb8512fd5da31100b8fb8faf204e534d 成立的判定。格式：「Head： <PR head 40 位>」下一行「Review：
  PASS」或「Review： FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「-
  <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）
  ；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與
  file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI
  必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才
  FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「備註：」區（每條一行「- …」，不用 ｜
  格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。請繼續執行該單步驟
  3～6；只讀，不改其他檔案。

∷ There's an issue with the selected model (nim/nemotron-3.5-super-120b). It may not exist or you may not have
  access to it. Run /model to pick a different model.

❯ 推進器（事實核對）：/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1054-review.md 的 Reply 區還沒有 PR head
  a2ca935bfb8512fd5da31100b8fb8faf204e534d 成立的判定。格式：「Head： <PR head 40 位>」下一行「Review：
  PASS」或「Review： FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「-
  <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）
  ；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與
  file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI
  必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才
  FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「備註：」區（每條一行「- …」，不用 ｜
  格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。請繼續執行該單步驟
  3～6；只讀，不改其他檔案。

∷ There's an issue with the selected model (nim/nemotron-3.5-super-120b). It may not exist or you may not have
  access to it. Run /model to pick a different model.

───────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
❯ Once fixed, send a message
───────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  ~/Workspace/oh-my-moda/docs/coordination/.review/PR-1054  ⎇ main                        nim/nemotron-3.5-super-120b
  ⏵⏵ don't ask on (shift+tab to cycle) · ← 5 agents
```
**Steps:**
1. 依上方畫面判斷卡住原因（權限或問題對話框、模型不回應、審查資料過大等），修正流程（scripts/py/review_start.py 的啟動參數或 review 單）。
2. 重新開放自動 review：刪除 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.pump/review-abort-1054-a2ca935bfb85（推進器下一輪重開 review tab）；或 PR 推新 head（自動重新計數）。
3. 決定與理由寫在 Reply 區，結案寫「**Done：** …」。

## Reply

### 處理決定（2026-12-31）

**1. 卡住原因：** PR #1054（head a2ca935bf）的審查因 `nim/nemotron-3.5-super-120b` 上游從 04:38 起回 404，review pane 無法載入模型，連續 2 次被回收。非啟動參數或審查單問題，也非程式缺陷。模型於 07:24 恢復，連續三次測試回 200。

**2. 重新開放自動審查：** 已刪除 `/home/ubuntu/Workspace/oh-my-moda/docs/coordination/.pump/review-abort-1054-a2ca935bfb85`（第 2 步）。推進器下一輪會重開 review tab。

**3. PR #1054 狀態：** CI 全過（run 52749925250），審查因模型 404 中斷未判定。模型恢復後審查會重新啟動，無需 coordinator 自行開 review tab。

**結案：** review-abort 標記已移除，自動審查已重新開放；PR #1054 審查將隨模型恢復重新啟動，coordinator 範圍內無未處理項目。
**Done：** review-abort-1054 標記已刪除，自動審查重新開放（2026-12-31 coordinator）。
