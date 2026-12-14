**Task ID:** PR-131-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #131（分支 `pr/qa-gate`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 6632d0f033d833e1b2456129e57f840c77cd0010
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-131/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-131/PR.diff | 354／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-131/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-131/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-131/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6632d0f033d833e1b2456129e57f840c77cd0010`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-131-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6632d0f033d833e1b2456129e57f840c77cd0010
**Review：** FAIL
- scripts/tests/test_qa_gate.py｜實作缺陷｜test_stale_notifies_coordinator_once 與 scripts/py/qa_gate.py 的 stale() 行為矛盾，測試無法通過：第一次 run_g("pump","D-019") 時 .qa-started 為 8000 秒前（≥ QA_STALE_SEC 7200 秒）、coordinator pane 為 idle、.qa-accept-ids 為空，stale() 會呼叫 herdr agent prompt wD:p12 並寫入 qa-stale 狀態鍵，log 會出現 "agent prompt"、第一行回傳 "QA-GATE STALE-SENT t0"，違反測試斷言 assertNotIn("agent prompt")；第二次 run_g("plan","D-019") 會因鍵已存在而回傳 "QA-GATE WAIT qa working"，而非測試期待的 "QA-GATE PLAN STALE t0（D-019）"。需 coordinator 與 lead 釐清 stale() 閘門是否應在 qa 非閒置（working）時也送 coordinator 訊息，並統一修正測試或實作後重推。

其餘改動（qa_gate.py 主體、pump.sh 規則 6 之後的 pump 串接、automation.md 規則 6／9、roles.md qa 關 tab 說明、scripts.md 新增條目）彼此一致，符合 commit 宣稱「殘留 qa tab 不得永久擋住規則 6」；未發現刪除既有行為、無關改動、繞過 hooks／git-guard／merge-guard／權限設定、憑證或憑證路徑外洩、備份暫存檔，reference 檔亦已同步更新。惟因上列自動測試缺陷，本 PR 不得合入，判定 FAIL，退回 coordinator 修正後重推。
