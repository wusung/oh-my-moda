**Task ID:** PR-606-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #606（分支 `pr/backport-no-task-pr`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 1125e29e87fd42805487143ac645f0d9da34c1c6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-606/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-606/PR.diff | 111／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-606/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-606/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-606/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1125e29e87fd42805487143ac645f0d9da34c1c6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-606-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1125e29e87fd42805487143ac645f0d9da34c1c6
**Review：** FAIL

- scripts/py/swe_facts.py｜實作缺陷｜backport_stage 用 `n = rev-list --count main..HEAD` > 0 當作「swe 已有 commit」，但 backport 分支從該線最新 rc tag 開出（backport-register.sh base_of、第 61 行），rc 上由 release.sh cherry-pick 產生的 commit 不在 main，所以 swe 尚未 commit 時 n 就可能 > 0。後果一：剛派工、0 個自有 commit 即判 seal，推送「已有 commit、尚未封存」並要求寫結果與封存。後果二（較嚴重）：HEAD 仍是舊的 rc commit，派工單 mtime 必然較新，只要 ## Reply 有任何文字（例如開工時先寫的「**Received：**」）就判 wait，推進器規則 2 在 pane 閒置時直接關 tab，工作還沒做就中斷；改動前這裡是 handoff，只會誤推、不會關 tab。修正：以該線基底（rc tag／正式版 tag／切點 commit，與 backport-register.sh base_of 同一來源）計算自有 commit 數，為 0 時走既有 dev／decide 判斷；補測試：基底 commit 不在 main、分支無自有 commit、Reply 空白與只有 Received 兩種情形都不得為 seal／wait（現有測試的 backport 分支都從 main 開出，測不到）。
- scripts/hooks/herdr-prompt-guard.sh｜實作缺陷｜新增 seal 階段但未同步關 tab 防護：第 107 行的備份放行只列 `dev|handoff|fix`。backport 分支原本判 handoff，有較新備份即可關 tab；改判 seal 後即使已備份也會落到 `*) deny`，且拒絕訊息要求「交合併單 <TaskID>-merge-platform.md」，與 backport 不開 task PR 的規則相反。修正：第 107 行加入 seal，並讓 seal 的拒絕訊息只引用 $fact（寫 Reply、通知派工者 --seal）。

已核對、無問題：不再對 backport 分支提示 task_pr.py；已封存且 head＝tip 判 done；有未提交改動仍判 dev；一般 swe 的 handoff 行為不變；pump.sh 的 seal 分支引號正確；automation.md、scripts.md 已同步；未見憑證、暫存檔或無關改動。本次為靜態審查，未執行測試。
