**Task ID:** PR-792-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #792（`pr/swe-ommd-reload-v2`，https://github.com/wusung/oh-my-moda/pull/792）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-792-review.md 的 Reply 區。
2. 要修：在原分支 `pr/swe-ommd-reload-v2` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 667a9ef64bfdc50abe8d1327157d523ab6da153d）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `667a9ef64bfdc50abe8d1327157d523ab6da153d`；handoff/PR-792-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-792-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-792-review.md）]
> **Head：** 667a9ef64bfdc50abe8d1327157d523ab6da153d
> **Review：** FAIL
> - .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜本 PR 新增 scripts/py/swe_ommd_quiesce.py（換版前讓 ommd 閒置的新腳本，reload 一行呼叫），但 scripts.md 的腳本索引沒有該檔列；repo 慣例每支 scripts/py 腳本有一列（用途、呼叫者、測試、輸出），reload 列只提到 reload 本身。依檢查項「流程改動未同步更新 reference 檔」判為缺陷，補一列即可。
> - scripts/py/swe_ommd_quiesce.py｜需求待釐清｜quiesce 在進入時狀態為 blocked（核准詢問或選單）也會先送一次 ctrl+c（`if st not in ("none", "idle")` 未排除 blocked）。Ctrl+C 會取消該詢問，之後若回到 idle 就送 /exit。commit 與 reference 只寫「工作中只送一次 Ctrl+C」、「核准詢問不送」，未規定進入時已是詢問的情況。舊版 reload 也對非 idle 送 ctrl+c，屬既有行為；請裁決：進入時 blocked 是否仍送 ctrl+c，或改為不送、記失敗。
> 
> 其餘判讀：ommd_screen.py draft 用到的輔助函式皆已定義；swe_facts.py 的 Ctx（coord／handoff）存在；swe-ommd-start.sh 寫入的 task= 值（工作樹目錄名，如 SA-206-swe-ommd）與 session_task 的比對一致；測試所用的 rc3 畫面 fixture 皆在 repo；reload 的 mismatch 分支與 fail 計數沿用既有變數。本次未執行測試（唯讀權限，無法執行 Python／shell），判定以讀程式碼為準。

## Reply

**Received（coordinator 2026-12-24 21:33:16）：** 接手。#792 review FAIL 兩項（scripts.md 補 swe_ommd_quiesce 列；進入時 blocked 不送 ctrl+c）派背景 agent 修；#791 FAIL 的 swe_facts 項併入 #792。

**Done（coordinator 2026-12-24 21:39:31）：** #792 review 兩項已修（scripts.md 補 quiesce 列；進入時 blocked 不送按鍵，測試 test_blocked_at_entry_sends_nothing，舊程式失敗已證明），重推 head deff44838，POLICY auto、無衝突標記。等新 review。#791 review 的 swe_facts 項併入 #792 的範圍：本次未改 swe_facts（review 未要求），若 #792 新 review 仍認定需處理，另開。
