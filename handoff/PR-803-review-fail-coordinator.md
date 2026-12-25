**Task ID:** PR-803-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #803（`pr/review-parallel3`，https://github.com/wusung/oh-my-moda/pull/803）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-803-review.md 的 Reply 區。
2. 要修：在原分支 `pr/review-parallel3` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head ac19f2ccc5093e928334e38c3f93e79dd114e5da）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `ac19f2ccc5093e928334e38c3f93e79dd114e5da`；handoff/PR-803-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-803-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-803-review.md）]
> **Head：** ac19f2ccc5093e928334e38c3f93e79dd114e5da
> **Review：** FAIL
> - scripts/tests/pr-flow-test.sh｜實作缺陷｜第 717 行 J 驗收仍以 grep 比對 pump.sh 舊字串 `review-tab --batch-file "${bf:-}")`；本 PR 把 pump.sh 第 205 行改為 `review-tabs --batch-file "${bf:-}" --panes-stdin)`，比對失敗，scripts-e2e 會紅燈；本 PR 未同步更新此測試。
> - .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜第 120 行留有合併殘留標記 `||||||| base`，第 121 行保留舊的 review_stuck.py 列（寫 `review_tab 回 abort`），與第 119 行新列並存；表格列被斷開，且舊列引用已不存在的 `review_tab`。
> - scripts/py/review_slots.py｜實作缺陷｜去重與名額只以（PR 編號, head）為鍵，同一 PR 的不同 head 可同時各開一分頁；但審查資料目錄 `docs/coordination/.review/PR-<n>/`、交接單 `handoff/PR-<n>-review.md` 與分頁 cwd 皆以 PR 編號為鍵，後開的 head 會覆寫先開分頁仍在讀的 diff 與判定單，判定可能綁到錯誤 head 或 Edit 失敗。觸發條件：PR 推新 head 時，舊 head 分頁尚未閒置（10c 需 ≥120 秒且閒置才關）。建議：同一 PR 編號同時只允許一個分頁，新 head 進入時先取代舊 head 分頁（關閉並移除紀錄），或把審查目錄與單檔改為 per head。
> 
> 其餘核對通過：程式碼無衝突標記；repo 內 `read_rec`／`review_tab` 呼叫點皆已由本 PR 改寫（grep 確認）；`.review-started` 單筆舊格式可由 review_state.parse 讀取；拆分的 review_slots 鎖、bind／release 與 start() 的 finally 釋放路徑邏輯一致。

## 退回（head 0bbd32f1c088db69ad9f6f38f50b90a34587746b）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `ac19f2ccc5093e928334e38c3f93e79dd114e5da`；handoff/PR-803-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-803-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `0bbd32f1c088db69ad9f6f38f50b90a34587746b`；handoff/PR-803-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-803-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-803-review.md）]
> 
> **Head：** 0bbd32f1c088db69ad9f6f38f50b90a34587746b
> **Review：** FAIL
> - scripts/tests/pr-flow-test.sh｜實作缺陷｜第 717 行 J 驗收仍以 grep 比對 pump.sh 舊字串 `review-tab --batch-file "${bf:-}")`；本 PR 把 pump.sh 第 205 行改為 `review-tabs --batch-file "${bf:-}" --panes-stdin)`，舊子字串不再存在，J 比對失敗，scripts-e2e 紅燈。上一輪退回（head ac19f2ccc）已列此項；0bbd32f1c 未改此檔（files.txt 無此檔）。
> - .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜diff 中新增一行合併殘留標記 `||||||| base`，且舊的 review_stuck.py 列（寫 `review_tab 回 abort`，引用已不存在的 `review_tab`）與新列並存，表格列被斷開。上一輪退回已列此項，未修。
> - scripts/py/review_slots.py｜實作缺陷｜去重與名額以（PR 編號, head）為鍵，同一 PR 的新 head 可另開分頁；但 review_start.py:123 的審查目錄 `.review/PR-<n>/` 與 `handoff/PR-<n>-review.md` 皆以 PR 編號為鍵，新 head 重建會覆寫舊分頁仍在讀的 diff 與判定單，判定可能綁到錯誤 head 或 Edit 失敗。觸發條件：推新 head 時舊 head 分頁尚未閒置（10c 需 ≥120 秒且閒置才關）。建議：同一 PR 編號只允許一個分頁，新 head 進入時先關閉舊 head 分頁並移除其紀錄；或審查目錄與單檔改為 per head。test_review_slots.py 的 test_same_pr_head 系列把「新 head 可另開」列為預期，需一併改寫。
> 
> 判定摘要：FAIL。上列三項均為上一輪（head ac19f2ccc）的退回意見，0bbd32f1c 僅補 hooks-test.sh、push-remote-branch-test.sh、test_swe_facts_multi_wt.py 的 fixture 白名單，未處理。其餘核對通過：自動檢查未見衝突標記；憑證命中（scripts/py/pr_lib.py:101、scripts/py/review_start.py:46、scripts/tests/hooks-test.sh:789-790）為偵測規則字串與測試 fixture，不是真實憑證；repo 內 read_rec／review_tab 呼叫點已全部改寫；.review-started 單筆舊格式可由 review_state.parse 讀取。

## 退回（head 282ca535269b462dee354a77746afc2d539309a7）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `ac19f2ccc5093e928334e38c3f93e79dd114e5da`；handoff/PR-803-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-803-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `0bbd32f1c088db69ad9f6f38f50b90a34587746b`；handoff/PR-803-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-803-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `282ca535269b462dee354a77746afc2d539309a7`；handoff/PR-803-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-803-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-803-review.md）]
> **Head：** 282ca535269b462dee354a77746afc2d539309a7
> **Review：** FAIL
> - scripts/py/review_slots.py｜實作缺陷｜reserve 只以 (PR 編號, head) 去重，同一 PR 的舊 head 分頁仍占名額，因此 PR head 在審查中被推新 commit 時，新 head 可在舊分頁未閒置、未判定的窗口內再開一個分頁。審查資料目錄 `docs/coordination/.review/PR-<n>/` 與單 `handoff/PR-<n>-review.md` 只以 PR 編號命名，新 head 的 build（review_start.start）會覆寫舊分頁正在審的檔案（PR.diff、checks.md、單內 Head）；舊分頁的判定可能以覆寫後的 Head 寫回，ticket_verdict 即把它當作新 head 的判定採用，判定與實際審查內容可能不對應。修正：同一 PR 編號已有其他 head 的未結分頁時不預留（或先關舊分頁再開新的）；或審查目錄與單檔改以 PR 編號加 head 命名。
> - scripts/py/review_slots.py｜實作缺陷｜reserve 把預留（pane 為 -）超過 300 秒視為失效並剔除；review_start.start 在預留後要 ensure_commit 與 build，耗時超過 300 秒時，另一次 dispatch 可對同一 (PR, head) 再次預留成功，之後原 start 的 bind 以 r._replace 把同一 (PR, head) 的所有紀錄都改成同一 pane，留下同 head 重複紀錄與雙分頁。ticket_verdict 遇到同 head 兩筆即回空（fail closed），該 PR 只能靠 review_stuck 逾時回收。修正：bind 只改自己持有的那一筆（以預留 token 或 epoch 識別），並於 build 期間續約預留。
> 
> 其餘核對通過：自動檢查列出的敏感路徑與憑證命中皆為既有規則字串（review_start.py:46、pr_lib.py:101）與測試 fixture（hooks-test.sh:789-790），不是真實憑證；未刪既有防護、未繞過 hooks、git-guard、merge-guard 或權限設定；repo 內 read_rec、review_tab 呼叫點與 `.review-started` 讀取處皆已改寫；review_start.py 移除的 fcntl 無其他使用；測試 fixture 白名單已補 review_state.py；pr-flow-test.sh 的 J 接線檢查已改為 review-tabs；reference 檔（automation、lifecycle、roles、scripts）與程式行為一致。未發現需求待釐清項目。

## Reply

**Received（coordinator 2026-12-25 02:13:09）：** #803 review FAIL（282ca535）：(a) 同 PR 不同 head 的分頁共用 PR-<n> 審查目錄與單檔，裁決：同一 PR 編號有別 head 的未結分頁時拒絕預留（fail closed），新 head 等舊分頁關閉；(b) 預留超過 300 秒失效後 bind 會改寫同 (PR,head) 的其他紀錄，裁決：bind 只改自己的 token 紀錄，過期則 fail closed，建置中續約；(c) scripts.md 殘留合併標記與舊 review_tab 列要清。已派背景 agent 在 pr/review-parallel3 修，並補測試與文件。

**進度（coordinator 2026-12-25 04:13:02）：** #803 修正後的 head 511e6ac47 等 review；#805 head c7ac16630 等 review。#799 已請 platform 合併，#783 暫緩中。

**Done（coordinator time）：** 2026-12-25 05:29 #803 已合併（gh MERGED，head 511e6ac47，review PASS）。三項退回（同 PR 不同 head 拒絕預留、bind 只改自己 token 紀錄、scripts.md 殘留清除）已完成；變異證明見 PROC-review-parallel3-coordinator.md。
