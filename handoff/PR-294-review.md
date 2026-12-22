**Task ID:** PR-294-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #294（分支 `pr/audit-backport-done`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 4087e29caffbf38d68636c9d3e8078dbc24f6a64
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-294/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-294/PR.diff | 27／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-294/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-294/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-294/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4087e29caffbf38d68636c9d3e8078dbc24f6a64`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-294-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4087e29caffbf38d68636c9d3e8078dbc24f6a64
**Review：** PASS

審查摘要：本 PR 將 pump 規則 3e（backport 分支已封存且 head＝tip，或同分支有較新派工單即視為已結）納入 work_audit 稽核：scripts/py/work_audit.py 匯入 blocker_backport，在 audit_handoffs 的 swe-N.md 分支以 BB.done 判定後以 continue 視為已結，並同步更新檔頭註解；reference/automation.md 規則 15 與 reference/scripts.md 測試列也做了同步說明；scripts/tests/test_work_audit.py 新增 test_backport_ticket_sealed_or_superseded，涵蓋未登記／登記未封存／已封存 head＝tip／重新登記未封存／同分支較新派工單五種情形。自動檢查無備份暫存檔、無衝突標記、無資源／策略路徑、無憑證外洩；commit 訊息與實作一致，blocker_backport.done(default_reg) 的 root/reg/path/since 參數與 Facts.created 回傳相容，無正確性缺陷、無刪除既有行為、無無關改動、無繞過防護，判定 PASS。
