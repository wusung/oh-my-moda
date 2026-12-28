**Task ID:** PR-925-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #925（`pr/swe-fix-ommd-worktree`，https://github.com/wusung/oh-my-moda/pull/925）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-925-review.md 的 Reply 區。
2. 要修：在原分支 `pr/swe-fix-ommd-worktree` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 3a6f4bada6d0ce2c0706ac0478ae8080ac05d6f2）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `3a6f4bada6d0ce2c0706ac0478ae8080ac05d6f2`；handoff/PR-925-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-925-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-925-review.md）]
> **Head：** 3a6f4bada6d0ce2c0706ac0478ae8080ac05d6f2
> **Review：** FAIL
> - scripts/hooks/herdr-prompt-guard.sh｜實作缺陷｜第 31–33 行 `check_wt_in_use`：`wt_in_use.py` 契約是 rc 0＝被佔用、rc 1＝可用，但這裡用 `ui=$(python3 ... wt_in_use.py ...) || { deny ...; }` 解讀反向。rc 0（worktree 已被佔用）時 `||` 分支不執行，不呼叫 deny，放行 `tab create --cwd <已佔用 worktree>`（兩個 agent 同時改同一 worktree，正是 PR 要防止的）；rc 1（空閒）時觸發 deny，誤擋空閒 worktree，且訊息謊稱「已有 agent 在使用」。可重現：swe-ommd 佔用的 worktree → tab create 放行；空閒 worktree → tab create 被拒。
> - scripts/swe-fix-start.sh｜實作缺陷｜第 25–26 行：相同退出碼倒置。rc 0（swe-ommd/其他 agent 已佔用）時繼續往下開 dev-N（被佔用的 worktree 不跳過，退回檔也不通知 swe-ommd pane，swe_fix_notify_ommd.py 不會在真正佔用時被呼叫）；rc 1（空閒）時印 `SWE-FIX SKIP`（原因欄空白）並 `exit 0`，正規修正派工被跳過。與 commit 訊息「防止 swe-fix-start 重開 swe-ommd 佔用的 worktree」（3a6f4bada）相反。
> **備註：**
> - .claude/skills/oh-my-moda-workflow/reference/automation.md 與 roles.md：僅為文件同步，無執行邏輯；描述的「被佔用→擋下」意圖正確，缺陷不在文件。
> - scripts/py/wt_in_use.py、scripts/py/swe_fix_notify_ommd.py、scripts/tests/test_wt_in_use.py：本身與其 docstring / 測試案例一致（rc 0＝佔用、rc 1＝可用）；五個測試皆直接呼叫 `run_main`，不受 `_call` 輔助函式（未被任何測試呼叫，且 `W.main() or None` 會把 rc 0 傳回 None）dead code 影響。

## Reply

### 處理結果（2026-12-28）
已在 pr/swe-fix-ommd-worktree 分支修正兩項 rc 倒置缺陷並 commit（head 613c5683d）：

1. scripts/hooks/herdr-prompt-guard.sh `check_wt_in_use`（第 31–35 行）：rc 0＝被佔用時呼叫 `deny wt-in-use`，rc 1＝可用放行；預設訊息改為 `${ui:-unknown}`（ASCII，避免 bash 5.3.9 全形字元導致 bash -n 失敗）。
2. scripts/swe-fix-start.sh（第 25–28 行）：rc 0＝被佔用時印 `SWE-FIX SKIP <原因>` 並 `exit 0`，rc 1＝可用繼續；swe-ommd 佔用時額外呼叫 `swe_fix_notify_ommd.py` 通知其 pane。

本地驗證：bash -n 通過、shellcheck 無錯誤、bash_lint BASH-LINT OK 2、test_wt_in_use.py 5 OK（5 case 全過）。

已將修正 commit 到 pr/swe-fix-ommd-worktree（head 613c5683d），請以 pr-open.sh 重推 PR #925（新 head 會自動重開 review tab 審查）。

### 補正（2026-12-28）
CI `scripts-e2e` 失敗原因：`scripts/tests/test_wt_in_use.py:21` 用了 `sys.path.insert(0, …)`，違反 `test_pr_policy.Paths.test_no_sys_path_insert_front`（scripts/py 只能 append，不得 insert(0) 遮蔽 stdlib）。已改為 `sys.path.append(str(SCRIPTS / "py"))`，並 commit（head 4d3586cebdfc04267e439e42421367e5d67b5752）。

本地驗證：test_wt_in_use.py 5 OK；test_pr_policy Paths.test_no_sys_path_insert_front OK；bash -n 與 py_compile 皆通過；bash_lint BASH-LINT OK。

已以 pr-open.sh 重推 PR #925（新 head 4d3586ceb），請推進器重開 review tab 審查新 head。
### 狀態（2026-12-28）
**Done：** PR #925（`pr/swe-fix-ommd-worktree`，head `4d3586ceb`）已重推，兩項 rc 倒置缺陷與 `sys.path.insert`→`append` 修正均已 commit 並驗證（test_wt_in_use.py 5 OK、bash_lint OK、bash -n OK）。等待 推進器 10b-pr 重開 review tab 審查新 head；PASS+auto 後由 platform `pr-merge.sh` 合入 main。coordinator 無須再作，不自行 gh pr merge。