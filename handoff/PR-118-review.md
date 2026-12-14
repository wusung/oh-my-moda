**Task ID:** PR-118-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #118（分支 `pr/review-fifo`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 082c3019d87a5dd5297c390978f1969434be3d76
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-118/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-118/PR.diff | 17／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-118/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-118/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-118/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `082c3019d87a5dd5297c390978f1969434be3d76`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-118-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 082c3019d87a5dd5297c390978f1969434be3d76
**Review：** PASS

本 PR（pr/review-fifo）將 pr/* 的排隊審查由「依 PR 編號由小到大」改為「等最久者先審」（FIFO）：worker 為每個 WAIT 且無判定的 PR 建立 `review-wait-<n>-<head12>` 標記檔並記錄開始等候時間，每輪只開啟一張 review，優先選取等候最久者；600 秒同一 head 節流（review-try）與單一實例限制維持不變。三處改動彼此一致：`.claude/skills/oh-my-moda-workflow/reference/automation.md` 規則 10b-pr 已同步寫入 FIFO 與標記檔說明；`scripts/py/pr_lib.py` `state_cleanup` 已納入 `review-wait-*` 清理，避免標記檔殘留。未發現邏輯錯誤、被吞錯誤、引號／跳脫問題、既有行為刪除、無關改動、防護繞過（hooks、git-guard、merge-guard、權限設定）或憑證外洩；checks.md 標記的 scripts/py/pr_lib.py:100 為預先存在的註解文字，未被本 PR 觸及，非憑證亦不在本次改動範圍內。判定 PASS，可合入 main（platform 以 merge commit 合併）。
