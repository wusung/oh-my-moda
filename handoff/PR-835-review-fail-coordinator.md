**Task ID:** PR-835-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #835（`pr/tla-swe-lifecycle`，https://github.com/wusung/oh-my-moda/pull/835）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-835-review.md 的 Reply 區。
2. 要修：在原分支 `pr/tla-swe-lifecycle` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 39d9c9600b856c0f117e53f00826e99785738e3e）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `39d9c9600b856c0f117e53f00826e99785738e3e`；handoff/PR-835-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-835-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-835-review.md）]
> 
> **Head：** 39d9c9600b856c0f117e53f00826e99785738e3e
> **Review：** FAIL
> 
> - scripts/hooks/herdr-prompt-guard.sh｜實作缺陷｜`check_cap` 與 `check_rel_cap` 沒有區分 `SWE-SLOT FAIL` 與 `FULL`。重現：`herdr tab list` 失敗或輸出非 JSON（或 `.pump/swe-slot.json` 寫不進去）時執行 `herdr tab create --label swe-N`，`swe_slot` 回傳 rc 2 與 `SWE-SLOT FAIL <原因>`，`${n#SWE-SLOT FULL }` 去不掉任何字，hook 輸出「swe 已達上限 SWE-SLOT FAIL …，排隊等現有 swe…」（rel-swe 同樣）。檢查故障被報成排隊，lead 會等名額而不回報故障；這與 commit 39d9c9600「名額檢查失敗不再顯示為排隊」不符，目前只有 swe-fix-start.sh 與 swe-redo-start.sh 做了區分。修法：兩個函式比照腳本用 `case`，非 `SWE-SLOT FULL *` 時以「名額檢查失敗：…，請回報 coordinator」擋下（維持 fail-closed），並在 hooks-test.sh 補一個 FAIL 案例。
> 
> 其餘部分（關 tab 前複查 agent 狀態、兩支開 tab 腳本的名額預約、既有 swe_close／park_wait 測試替身的相容性）靜態閱讀未發現阻斷問題；本次未執行測試與 TLC。
> 
> **備註：**
> - `check_cap` 的 Redo 保留只看 label，分不出這個 tab 是否就是要做該 Redo：lead 手動派該 Redo 到最後一個名額也會被擋（規格 `TakesReserve` 有排除 `t \in RedoTasks`，hook 沒有）。`CAP=1` 且 swe-redo-start.sh 持續失敗（例如建 worktree 失敗）時，lead 無法以 hook 允許的方式開任何 swe tab。
> - hook 在 `check_slot` 預約後，若同一次 Bash 呼叫的後續指令被擋下，已預約的名額仍保留 60 秒。
> - swe-redo-start.sh 在預約後建 worktree 失敗時，預約同樣保留 60 秒，推進器每輪重試會反覆佔用。

## Reply

### Reply（coordinator 2026-12-26 03:31）
**Done（coordinator 2026-12-26 03:31）：** 修正並推上 pr/tla-swe-lifecycle（head dc022bec1，pr-open.sh 更新 #835，review 自動重審）。修正：herdr-prompt-guard.sh 的 check_cap／check_rel_cap 只把 `SWE-SLOT FULL` 當排隊；其他（`SWE-SLOT FAIL`）改以「名額檢查失敗」fail-closed 擋下，請回報 coordinator。hooks-test.sh 補 tab list 非 JSON 時開 swe tab → 擋、理由不含「排隊」的案例。驗證：hooks-test 750 通過、0 失敗；bash_lint OK。備註未修（留給 TLA 作者／lead 判定）：check_cap 的 Redo 保留對手動派該 Redo 的情況（規格 TakesReserve 有 RedoTasks 例外，hook 未同步）；預約後若後續指令被擋，名額保留 60 秒；swe-redo-start.sh 建 worktree 失敗時同樣保留 60 秒。合併由 pr-merge.sh 執行。
