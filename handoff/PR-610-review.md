**Task ID:** PR-610-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #610（分支 `pr/git-guard-backport-scope`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 504957175f854e6e32e72f0846a4198a8dcb1466
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/PR.diff | 203／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `504957175f854e6e32e72f0846a4198a8dcb1466`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-610-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 504957175f854e6e32e72f0846a4198a8dcb1466
**Review：** FAIL
- scripts/py/backport_branch_guard.py｜實作缺陷｜分支名經變數傳入時漏擋（防護回歸）：`BR=ZT-1-backport-v1.2.3; git worktree add -b "$BR" /w/x main`、`BR=…; git checkout -b "$BR"`。舊規則比對整段指令會擋；新版逐個簡單指令只比對字面，取得的名稱是 `$BR`，bp() 不成立 → exit 0 放行。這是 agent 常見寫法，不是刻意繞過；guards.md 也沒有列為殘餘風險。建議：以同一則指令內先前的 `NAME=值`（含 export）展開建立參數；建立參數含無法展開的 `$` 而整段又有 -backport-v<數字> 時擋下（--detach、merge 照舊放行），並補測試
- scripts/py/backport_branch_guard.py｜實作缺陷｜worktree_add 不認合併短旗標：`git worktree add -fb ZT-1-backport-v1.2.3 /w/x main`（git 接受 -f 與 -b 合併）。`-fb` 被當成一般選項略過，位置參數變成［分支名, 路徑, main］，只檢查第 2 個（路徑）→ 放行；舊規則對 `worktree add` 一律擋。建議解析合併短旗標（checkout／switch 的 `-qb`／`-qc` 一併處理），並補測試

摘要：原誤擋情境（--detach worktree 加 merge backport 分支）的修正方向正確；HCL 欄位索引與 lib-hook.sh 輸出相符，格式錯誤或腳本缺少時 fail-closed，guards.md／scripts.md 已同步。checks.md 的疑似憑證都是路徑字樣，沒有憑證值。以上為靜態追蹤程式碼的結論，本 tab 沒有 Bash，未實際執行測試。
