**Task ID:** PR-664-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #664（分支 `pr/prep-branch-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 335a7d8a8b95b4d1726957eb95800c9d9d1d9b36
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/PR.diff | 165／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `335a7d8a8b95b4d1726957eb95800c9d9d1d9b36`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-664-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 335a7d8a8b95b4d1726957eb95800c9d9d1d9b36
**Review：** FAIL
- scripts/hooks/herdr-prompt-guard.sh｜實作缺陷｜新增 swe_facts 階段 `prep`，但關 tab 的 hook 沒有同步。(1) 第 107 行的備份放行只列 `dev|handoff|fix|seal`：同一個 `prep/*` 分支改前判 dev／handoff，半成品備份到 handoff/backup/<TaskID>/ 後可關 tab；改後判 prep，有新備份也不放行，既有行為退步。(2) `prep` 落到第 112 行 `*)`，一律拒絕 `herdr tab close`，訊息要求「交合併單或已合入 main」，但本 PR 的 task_pr.py 已拒絕 `prep/*`，此條件在該分支上無法達成。(3) pump.sh 的 `prep) ;;` 不關 tab、不推送、不上報；swe_facts.py 只要 worktree 還在 `prep/*` 就回 prep，派工單 Reply 寫完也不會轉成 wait／done。結果：rel-swe 做完準備分支後，除非改派新單或移除 worktree，tab 會一直佔用名額（REL_CAP=2），且沒有人收到通知。修正：hook 比照 seal 把 prep 納入備份放行並給專用訊息，另提供完工出口（例：無未提交改動且派工單 ## Reply 在最後一個 commit 之後寫過 → 可關 tab），補 hook 測試並同步 reference。

摘要：以讀碼審查，未執行測試。commit 宣稱的主要目的大致達成：task_pr.py 拒絕 `prep/*`，也拒絕 main..HEAD 含出版線 commit 的 task 分支，fix 分支不受影響；推進器不再催 `prep/*` 開 task PR；cargo-gate 在共用 target 換 worktree 時只提醒、不擋。這三項都有對應測試，automation.md、roles.md、scripts.md 已同步。

觀察（不列為退回原因）：task_pr.py 的 release_line_commits 在 `git rev-list --stdin` 失敗或逾時時當成空集合，檢查會靜默放行；for-each-ref 與另一個 rev-list 也沒有檢查結束碼。建議修正時一併改為失敗即 Fail。

自動檢查的 openai-key 命中（scripts/tests/test_pr_per_task.py:116）是分支名 `SA-206-swe-ommd-task-mismatch-…` 內的 `sk-` 字樣，屬誤報，且該行不在本次 diff。
