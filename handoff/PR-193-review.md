**Task ID:** PR-193-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #193（分支 `pr/round-limit-autocontinue`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 48551f505b3021611f7190ad2c1c564aeaa4b843
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-193/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-193/PR.diff | 142／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-193/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-193/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-193/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `48551f505b3021611f7190ad2c1c564aeaa4b843`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-193-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 48551f505b3021611f7190ad2c1c564aeaa4b843
**Review：** PASS

審查摘要：PR #193 將「輪數上限」從「達 ROUND_MAX（3）個其他 head 即停下交 lead」改為「第一次達上限自動續做（寫 lead 單知會但照常開 swe-fix），達 2×ROUND_MAX（6）個其他 head 才停下交 lead；lead 在 Reply 寫「續做／修到好」則從停下處再給 ROUND_MAX 輪；最新裁決為作廢／排除／Blocked 則從 ROUND_MAX 起一律停下」。改動涉及 pr_lib.py（round_limit／round_allow／round_decisions／round_waiting）、pr_merge.py（拒絕訊息文字）、lead_nudge.py（queued 僅列等待 lead 的單）、三個 reference 檔案（lifecycle／roles／scripts）與對應測試。邏輯經過追蹤驗證：首次達上限時 stop=False 回傳 None（呼叫端追加退回段、開 swe-fix）、達 2×ROUND_MAX 時 stop=True 回傳 lead 單路徑（不再開 swe-fix）、lead 續做後 lim 提高至 k0+ROUND_MAX 並回傳 None 放行該 head 追加一次退回段、作廢／排除後 last="stop" 導致 lim=ROUND_MAX 一律停下。reference 檔案與代碼行為一致；測試（test_lead_nudge、test_pr_per_task、test_task_merge）皆正確覆蓋自動續做、停下、續做後再輪、作廢停下等情境。未發現正確性 bug、未刪除既有行為、未見無關改動、未繞過防護、未見憑證外洩（checks.md 列出的 pr_lib.py:100 與 test_pr_per_task.py:116 為既有行，非本 PR 新增）。判定 PASS，可合入 main。
