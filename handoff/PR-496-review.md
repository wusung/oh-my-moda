**Task ID:** PR-496-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #496（分支 `pr/release-id-include`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 7522b8e7577e1297ec0d3ca0672b276177e63ccb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-496/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-496/PR.diff | 731／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-496/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-496/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-496/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7522b8e7577e1297ec0d3ca0672b276177e63ccb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-496-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 7522b8e7577e1297ec0d3ca0672b276177e63ccb
**Review：** PASS

摘要：三個 commit 宣稱的目的皆達成。Task ID 文法集中到 scripts/py/task_ids.py（lib-release.sh 的 TASK_RE／backlog_ids、release.sh in_backlog、release-plan.sh check、backport-register.sh key／backport-branch、blocker_backport.py BRANCH_RE 共用；BACKLOG 由先 source 的 lib-roles.sh 提供；backlog 讀不到時退回舊 LEGACY，不放寬）。release.sh line_state 改為 MLINE（sha 納入）優先於任務歸線；sha 鍵 backport 不再靜默 continue，改記 BPERR，出版時走既有的 fail 路徑（release.sh:611）；cherry-pick -x 帶進的待挑合併由 backport_cover.py picked 取代。release_include.py 以 PLAN 環境變數跑唯讀 release.sh --plan-picks（release.sh:63 在 RO 模式讀 $PLAN）；exit 非 0、逾時、缺 PLAN-SOURCE 都 fail-closed 成 PLAN FAIL，PLAN FAIL 時不改計畫檔（e2e 有 cmp 驗證）。reference 檔 release.md／scripts.md 已同步。hooks-test 沙盒補上 task_ids.py；lib-e2e.sh 複製整個 scripts/py/*.py，不受影響。checks.md 列出的 hooks-test.sh:717-718 不在本 PR 改動範圍內（本 PR 只改第 42 行）。沒有發現繞過防護、憑證外洩或備份檔。不阻擋合併的觀察：如果某個 sha 已經套用在待正式線上（APP），之後 main 又 revert 它，release.sh 會在本線把它 REVERT；但 release_include.judge 不看 REVERT 行，這種情況會回「已在 v<版號> 基底」OK。這是 PLAN OK 卻不生效的少見邊界，建議之後補上判斷。
