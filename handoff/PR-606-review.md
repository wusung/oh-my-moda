**Task ID:** PR-606-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #606（分支 `pr/backport-no-task-pr`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** fb80b92e99db90ef5a804fc3e52182a28bb2ff27
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-606/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-606/PR.diff | 178／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-606/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-606/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-606/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `fb80b92e99db90ef5a804fc3e52182a28bb2ff27`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-606-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fb80b92e99db90ef5a804fc3e52182a28bb2ff27
**Review：** PASS

前次退回（head 1125e29e8）的兩項均已修正。其一，backport_own 改以 HEAD 可達最近的該線 rc tag／同系列正式版 tag 為基底計算自有 commit，與 backport-register.sh base_of 的基底相符；rc 上不在 main 的 cherry-pick 不再計入，0 個自有 commit 時走既有 dev／decide，不會誤判 seal／wait 而關 tab；新增 BackportFromRcTag 三例涵蓋 Reply 空白、只有 Received、已有自有 commit。其二，herdr-prompt-guard.sh 的備份放行已納入 seal，拒絕訊息只引用 swe_facts 事實、不再要求合併單，hooks-test.sh 有對應案例。

其他核對：backport 分支不再提示 task_pr.py；已封存判 done、未提交改動仍判 dev、一般 swe 的 handoff 不變；pump.sh 的 seal 分支引號與冷卻 key 正確；automation.md、guards.md、scripts.md 已同步。checks.md 列出的疑似憑證為既有的防護路徑說明與測試字樣，本 PR 未新增憑證；無暫存檔、無無關改動、未放寬其他防護。

本次為靜態審查，未執行測試。
