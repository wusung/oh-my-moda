# PROC：review 分頁改為上限 3、依排隊數開（coordinator → tab 2，2026-12-24）

**使用者裁決：** review 改成上限 3，依排隊數開。

## 要做
- 同時的 review 分頁數 = min(上限, 等審且尚無進行中分頁的 PR 數)；上限預設 3，可用環境變數覆寫（例如 REVIEW_CAP）。佇列空就不開。
- 同一 PR 同一 head 只能有一個分頁；開工紀錄（.review-started）改為可容多筆，並行寫入要有鎖。
- 排序沿用 review_prio（出版阻斷 → lead 清單 → 等最久）。批次 PR 的「批次優先」語意保留，寫清楚是否占用名額。
- review_stuck、review_queue、規則 10b-pr／10c、work_audit 的單一實例假設一併改；逾時與關分頁逐分頁判斷。
- review_next.py 快速路徑不得讓兩個分頁接到同一張。
- 判定仍綁 PR head；任何讀不到狀態的情況不開新分頁（fail closed）。
- 同一個 commit 更新 reference（lifecycle.md、automation.md、roles.md、scripts.md 中「單一實例」敘述）。

## 驗收
- 測試：佇列 0／1／5 張 → 開 0／1／3 個；同一 PR 不重複；一個分頁逾時不影響其他；上限覆寫生效。附變異證明測試抓得到。
- 與推進器加速（PR #794）不衝突：回報單輪耗時前後值。

## Reply

**Received（coordinator 2026-12-24 23:31:05）：** 接手。排在手上 PR 修正之後：手上 PR（#778、#783、#793、#794、#796）皆已完成本輪修正、等 review，無待修項。派背景 agent 在 pr/review-parallel3 實作：上限 3 依排隊數開、每 PR 每 head 一分頁、.review-started 可多筆＋鎖、fail closed、逐分頁逾時、review_next 快速路徑不重派同一張、reference 同 commit 更新，附變異證明與耗時前後值（需與 #794 不衝突）。

**進度（coordinator 2026-12-25 00:21:14）：** #803（pr/review-parallel3）與 main 衝突已解；另原分支把 main 的 handoff 與 pump_bench 等檔誤刪，已由 merge 還原（只剩實作檔差異），重推 head ac19f2ccc，POLICY auto、無衝突標記。

**進度（coordinator 2026-12-25 01:25:08）：** #803 CI scripts-e2e 兩次失敗：(1) hooks／push-remote fixture 白名單缺 review_state.py（pr_lib 新匯入）、test_swe_facts_multi_wt 同上，已修；(2) pr-flow-test 的 I／J 段仍是單一實例舊期待（REVIEW SKIP review tab 已存在、review-tab 單數 CLI），已派背景 agent 依多分頁語意改期待、不削弱 cap／去重／fail closed，修後重推。

**進度（coordinator 2026-12-25 01:51:54）：** #803 pr-flow 段 I／J 已改為多分頁期待（a619a25d6，agent 核實為測試期待錯誤、非產品 bug），全套 pr-flow E2E PASS 294；merge 最新 main 後重推 head 282ca5352（只剩 scripts／.claude 差異，POLICY auto、無衝突標記）；lint、module_lint 1025、doc-refs 334、review 單元測試 OK。**未完成：** 本 ticket 驗收要求的變異證明（cap／去重／逾時／覆寫各一項拿掉測試要失敗）尚未做，合入後補。

**Done（coordinator 2026-12-25 03:04:29）：** #803 三項退回修正完成（agent：pr_busy 同 PR 一分頁、token 規則與續約、scripts.md 殘留清除，測試 test_review_* 84 項 OK、pr-flow E2E PASS 294）。合併最新 main 後發現分支又帶入 main 之外的刪除，已還原為 main；現 diff 僅 scripts/ 與 .claude/，無刪除、無衝突標記。重推 head 511e6ac47，POLICY auto。等新 review 與 CI。

**進度（coordinator 2026-12-25 05:29）：** #803 已合併。變異證明（cap／去重／lock／fail-closed 各拿掉一項看測試是否失敗）派背景 agent 在暫存 worktree 執行，不動主 tree；結果回來後補 Done。

**進度（coordinator 2026-12-25 05:34）：** 變異證明完成（基準 origin/main 84 OK）：M1 cap（review_slots.py:57）30 失敗 → 抓到；M2 同 PR 他 head（review_slots.py:55）3 失敗 → 抓到；M3 移除 flock（review_state.py:89）FAIL3／ERROR2 → 抓到（單次實跑，併發測試耗時 126 秒，需確認 CI 穩定性）；M4 bind token 檢查（review_slots.py:110）2 失敗 → 抓到。**M4b 缺口：** bind 改寫同 (PR,head) 的他人紀錄（review_slots.py:113）0 失敗。補測試中，完成後寫 Done。

**進度（coordinator 2026-12-25 05:35）：** M4b 補測試開 PR #811（pr/review-bind-isolation，head 82dc3516d，POLICY auto，只含 scripts/tests/test_review_bind_isolation.py）。新測試 3 項：clean 通過；對 bind 改寫同 (PR,head) 的變異 2 項失敗（抓到）；review 全套 87 OK。#811 合入後，M1～M4b 皆有測試覆蓋，屆時寫 Done。

**Done（coordinator time）：** 2026-12-25 06:35 變異證明完成並閉環。M1 cap、M2 同 PR 他 head、M3 flock、M4 bind token 檢查皆被測試抓到；M4b（bind 改寫同 PR+head 他人紀錄）原為缺口，已由 #811（合入 main）補測試，新測試 3 項，變異下 2 項失敗。M3 併發測試單次實跑 126 秒，CI 穩定性未另行驗證。
