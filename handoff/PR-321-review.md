**Task ID:** PR-321-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #321（分支 `pr/disk-pressure-gc`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 66970b09109e6c48d59b91081e59a22db374ec14
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-321/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-321/PR.diff | 364／24 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-321/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-321/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-321/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `66970b09109e6c48d59b91081e59a22db374ec14`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-321-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 66970b09109e6c48d59b91081e59a22db374ec14
**Review：** PASS

判定摘要：pr/disk-pressure-gc（head 66970b09109e6c48d59b91081e59a22db374ec14）為推進器規則 16 續作：新增 scripts/py/disk_gc.py，以「本輪刪遠端分支、距上次 ≥ WT_CLEAN_EVERY（預設 21600s）、檔案系統 ≥ DISK_CLEAN_PCT（預設 85%）」任一觸發執行 wt-cleanup.sh --apply（刪除／分類完全由 wt-cleanup 決定，本檔不刪東西）；清理後仍 ≥ DISK_ALERT_PCT（預設 95%）即寫／覆寫 handoff/DISK-full-coordinator.md，每 DISK_ALERT_EVERY（預設 21600s）最多一次，由規則 15 推 coordinator，不自行呼叫 herdr。scripts/py/pr_gc.py 把 wt-cleanup 從 gc_apply 移出，改在 pump 的每小時區塊經 disk_gc.pump 執行（gh 失敗也跑；plan 只印 `DISK <pct>% wt-cleanup=<觸發|none>`，不執行、不寫狀態），due() 寫戳記於磁碟滿寫入失敗時不擋。reference/automation.md §16、lifecycle.md §7、scripts.md 已同步更新，門檻預設（21600s／6 小時、85%、95%）與腳本一致；新增 scripts/tests/test_disk_gc.py，test_pr_gc.py 補充 disk_gc 接線測試並以 WT_CLEAN_EVERY=10^12、DISK_CLEAN_PCT=101、DISK_ALERT_PCT=101 關閉預設觸發以免干擾既有測試。逐項核對：觸發條件、戳記節流與寫入失敗容忍、alert 6 小時去重、plan 不刪不寫狀態、gh 失敗時磁碟清理照跑，腳本／測試／文件三者一致；未發現正確性缺陷、錯誤被吞、引號／跳脫問題、刪除既有行為、無關改動、防護繞過、憑證外洩、備份暫存檔或 reference 未同步。PASS → platform 以 merge commit 合併；非資源／策略路徑（checks.md 已確認無），不須改由使用者在 GitHub 合併。
