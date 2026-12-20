**Task ID:** PR-496-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #496（分支 `pr/release-id-include`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** f4548b7935010d5b236036051b42247db36722f6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-496/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-496/PR.diff | 662／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-496/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-496/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-496/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f4548b7935010d5b236036051b42247db36722f6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-496-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f4548b7935010d5b236036051b42247db36722f6
**Review：** FAIL
- scripts/py/release_include.py｜實作缺陷｜run_plan_picks 不看 release.sh --plan-picks 的結束碼，也不檢查輸出是否完整。release.sh（set -uo pipefail）中途出錯、輸出缺了某條待正式線（例：0.8.0 只有 rc tag、還沒有正式 tag）時，judge 走到「v 不在 secs」分支；tag_versions 只認 vX.Y.Z 正式 tag，0.8.0 會大於所有 known，結果回 OK「尚未切分支、已含此合併」。release-plan.sh 照樣回 PLAN OK，正是本 PR 要消除的「靜默 PLAN OK」。另外 subprocess timeout（900 秒）丟出 TimeoutExpired 時沒有接住，只印 traceback，最後一行不是約定的「PLAN FAIL …」。修法：returncode≠0、逾時、或輸出沒有 PLAN-SOURCE 行都視為 PLAN FAIL（「無法確認納入生效：release.sh --plan-picks 失敗」）。

其餘改動已核對，與 commit 宣稱的目的相符。task_ids.py 是 Task ID 文法的唯一正本，TASK_RE、backlog_ids、in_backlog、check、key、backport-branch 都改成一行呼叫它。BACKLOG 由 lib-roles.sh 先定義，所以 TASK_RE 在 source 時就能取到。release.sh line_state 改成 MLINE 優先於任務歸線，較舊的線不挑；INBL、BPERR 都是既有變數。sha 鍵 backport 不再靜默 continue，改列 BPERR，出版時 FAIL。backport_cover.py picked 只處理已採用的 backport，取代對象也只限 PICKS 內的合併。hooks-test 沙盒補上 task_ids.py，lib-e2e 本來就複製整個 py/。reference/release.md 與 scripts.md 已同步更新。沒有繞過防護，也沒有新增憑證：checks.md 標出的 hooks-test.sh:717／718 不在本 diff 內。
