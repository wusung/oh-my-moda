**Task ID:** PR-511-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #511（分支 `pr/deployed-backport`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 492715e1ff895316bc4491dd1564fda5aba3a0cd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-511/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-511/PR.diff | 435／53 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-511/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-511/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-511/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `492715e1ff895316bc4491dd1564fda5aba3a0cd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-511-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 492715e1ff895316bc4491dd1564fda5aba3a0cd
**Review：** PASS

摘要：兩個 commit 宣稱的目的都已達成。部署核對抽成共用模組 scripts/py/deploy_picks.py，判定方式如下。cherry-pick 用 regex `cherry picked from commit <7～40 位>(?![0-9a-f])` 比對，所以短 sha 加附註也認得，被 revert 的 pick commit 會扣掉。有合併清單時，清單沒有的合併仍可由 pick 或 backport 認定在部署內，但此時不採祖先判定，原本的 revert／排除語意沒變。backport 登記檔的欄位順序（分支 鍵 版號 head 登記時main 旗標）、版號不帶 v、未封存時 head 為「-」，都與 scripts/backport-register.sh 第 42、47、58 行一致。以 ID 對應只認登記時 main（第 5 欄）已含的 commit。分支 commit 只取本線基底 tag 之後的部分，並扣掉以 sha 或 `Revert "<標題>"` 撤回的 commit。acc_stale.py 與 deploy_contains.py 都改用 deploy_picks.Deploy；repo 內沒有其他呼叫端使用被移除的 picked_into／contains／舊版 Deploy.has 簽名，pump.sh 第 365 行的呼叫方式不受影響。lib-roles.sh is_deployed 只在 task_in_tag 回 1 或祖先判定失敗時，才改用 `deploy_contains.py --strict`；--strict 只有全部 DEPLOY-IN 才回 0，非預期錯誤時 safe_main 回 1，沒有放寬原本的判定。reference 的 automation.md 規則 6、lifecycle.md、scripts.md 都已同步更新，新增的測試涵蓋短 sha 附註、清單外的 pick、pick 被 revert、登記未封存或 head 不在部署內、sha12 鍵、登記後 main 才合入的同 ID 修正判 MISSING、forward-merge pick、只取分支自己的 commit、標題 revert，以及 --strict。改動沒有碰到 hooks、guard 或權限設定，也沒有憑證或備份檔。有一個不擋合併的邊界情況：check() 在任務沒有程式 commit 時走 by_key_only，只比對鍵＝ID，沒有檢查分支 commit 是否已全部被 revert；如果整條 backport 在 release 線被撤回，該任務仍會判成 DEPLOY-IN。可以之後再補上「live 分支 commit 不為空」的條件。
