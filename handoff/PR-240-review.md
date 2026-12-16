**Task ID:** PR-240-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #240（分支 `pr/audit-archive-record`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** ede105af8ba46648ba3f8e91c9a019d6b3ab49cf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-240/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-240/PR.diff | 6／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-240/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-240/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-240/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ede105af8ba46648ba3f8e91c9a019d6b3ab49cf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-240-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ede105af8ba46648ba3f8e91c9a019d6b3ab49cf
**Review：** PASS

改動共兩檔六行：scripts/py/work_audit.py 增加 `import glob`，並在 audit_handoffs 的 swe／rel-swe 派工單判定中，只要 handoff/archive/ 內存在以 `{tid}-merge-platform` 開頭的檔案（glob 已透過 glob.escape 安全處理 tid），即視為 PR 紀錄已歸檔＝已結案或作廢，直接 continue；scripts/tests/test_work_audit.py 在 test_four_states 補驗證：建立 archive/SA-3-merge-platform-pr9.md 後重跑，期待 SA-3-swe-3 不再列為 ORPHAN（回 None）。commit 訊息「work_audit：swe 派工單的 PR 紀錄已歸檔視為已結」與實作一致；archive/ 慣例在 repo 中已存在（含 -pr<n> 尾碼的 merge-platform 檔如 SA-011-merge-platform-pr182.md），archive 目錄不存在時 Path.glob 回傳空疊代器不會例外；未刪除既有行為、無無關改動、未繞過 hooks／git-guard／merge-guard／權限設定、無憑證或路徑外洩、無備份暫存檔，測試與實作的 tid／檔名對應正確（SA-3 ↔ SA-3-merge-platform-pr9.md）。次要註記：測試新增的空白行帶有尾隨空白，合併時順手清除即可，不影響判定。
