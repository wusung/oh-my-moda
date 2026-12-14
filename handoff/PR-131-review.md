**Task ID:** PR-131-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #131（分支 `pr/qa-gate`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 029f142d19398d3d2b3d1fe8bdb93ab8fa348b1a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-131/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-131/PR.diff | 356／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-131/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-131/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-131/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `029f142d19398d3d2b3d1fe8bdb93ab8fa348b1a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-131-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 029f142d19398d3d2b3d1fe8bdb93ab8fa348b1a
**Review：** PASS

全單共 6 檔，356 新增／2 刪除，對應 commits 6632d0f0（qa_gate 殘留 qa tab 閘門）與 029f142d（test 說明與狀態鍵斷言）。scripts/py/qa_gate.py 與 scripts/pump.sh 規則 6 之後新增的一行呼叫完全對應：僅針對 label=qa tab，閒置超過寬限期（待驗收 300 秒／無待驗收 900 秒）且無未完成驗收批次（.qa-accept-ids 全部已在 main commit）才關 tab、清空 .qa-accept-ids 並把 mtime 退回 1 小時，讓規則 6 下一輪立即重開；有待驗收且距最後進展 ≥ 7200 秒且 coordinator 閒置時，才以 herdr agent prompt 回覆 coordinator，同一批只送一次並寫 .pump/qa-stale-* 狀態鍵，coordinator 忙碌或 herdr 失敗時不送也不記鍵。pr_lib.Ctx（rs="oh-my-moda"、coord、pump_dir、log）、run_json、run、safe_text、WS、COORD_PANE 與 qa_gate.py 呼叫簽名相符；pump.sh 已 set -u，qa_ids 在規則 6 區塊已宣告，空陣列展開安全。三份 reference 檔（automation.md 規則 6／9、roles.md qa 關 tab、scripts.md qa_gate.py 列）與實作同步；無憑證外洩、無備份暫存檔、無衝突標記、無刪除既有行為、無無關改動、無繞過防護。scripts/tests/test_qa_gate.py 用假 herdr 與暫存 git repo，六個測試涵蓋 12-12 手動 ACCEPT 留下的殘留 tab、短寬限不關／過寬限關閉、mtime 退回、未完成批次保留、Redo 程式 commit 視為未完成、working 重設閒置起點／NOTAB、stale 僅送一次與 coordinator 忙碌不送，預期輸出與實作分支一致。未發現邏輯錯誤、錯誤被吞掉、引號／跳脫問題，亦無需「需求待釐清」的項目，建議 PASS，platform 以 merge commit 合併至 main。
