**Task ID:** D-109
**PR:** #913 https://github.com/wusung/oh-my-moda/pull/913
**分支：** D-109-swe-20262541
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541
**Head：** b3453cd17bf1b6f412c4c5ff74b9386294c68553
**標題：** D-109: 斷線保留與重送（FR-168-27/28，AC-168-34~40）修正
**開立：** task_pr.py 2026-12-29 04:25:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-109（PR 檢查沒過，修正；PR #913 重推）
**分支:** D-109-swe-20262541
**worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-swe-20262566.md（最後一節：lead 審查與後續步驟）；退回原因 /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-verify-fail.md

**Commits（main..HEAD）:**
```
b3453cd17 mod tests 移到檔尾（lead 審查）
514d32a23 Revert 反證用暫時 commit
6b4905b53 [反證，暫時] restart() 還原為 32af32b7e，驗證測試抓得到錯誤
248cfaf65 Merge main
d7f4865b1 底部區已即時顯示的保留文字不再整段重印（只補通知）；extend_shown
187f65031 / db0c03675 ac38 失敗時附上終端畫面（測試）
1fc03304a AC-168-35/38 pty 測試改用終端模擬（Term＋120×40，TERM 由 Sandbox 設定）
ad59dad32 連線中斷重送時結束即時顯示的暫時區（live_reply::restart）
41a9ab2d5 pty 測試改 120×40 與 \r 輸入；restart 斷言改 rfind；非底部區測試
32af32b7e pty 測試改用 --interactive（不多送一次請求）
6f911f879 Merge main（D-110/D-111 衝突解決）
ad8032f2e ac36 stream-json 的 message_start 斷言移到有旗標分支
babbf3b9a Merge main 並修正斷線保留（續寫角色、通知、-p stdout、測試斷言）
…（之前的 FR-168-27/28 實作，見 main..HEAD）
```
（註：6b4905b53 與 514d32a23 互相抵銷，最終 tree 與 248cfaf65 比，只有 b3453cd17 的 mod 位置移動與 d7f4865b1 之後的測試修正。）

**改了哪些檔與原因:**
- `oh-my-moda-agent/src/loop_/preserved.rs`：文字已即時顯示時只補通知（`extend_shown`），避免底部區與對話區重複印出保留的文字。
- `oh-my-moda-agent/src/live_reply.rs` + `live_reply/tests.rs`：`extend_shown`；單元測試。
- `oh-my-moda-cli/src/live_reply.rs`：`restart()` 結束暫時區並印通知，沒有顯示過文字時不印（AC-168-35）。
- `oh-my-moda-cli/tests/it/d109_fr168_28_preserve.rs`：pty 測試改用 `d214_support::Term`（120×40，Sandbox 設定 TERM）；斷言改以模擬後的列計數；非底部區測試明確移除 TERM；失敗時畫面附在斷言訊息。
- `oh-my-moda-cli/src/commands/default/print_failure.rs` + `default.rs`：`-p` 失敗輸出拆出，`default::run` 241→230（模組化上限）。
- `scripts/module-baseline.json`：下修 `default.rs::run` 基準 241→230。
- 之前各輪：斷線保留（續寫角色 `mark()`、通知、`-p` text stdout、`InterruptedOutput`、假端點依 content-length 讀完本文、只對 POST 計數）。

**本機檢查:** `quick_test.py check` 通過（oh-my-moda-agent、oh-my-moda-cli）；`python3 -I scripts/py/module_lint.py` → MODULE-LINT OK 1140。本機不跑 cargo test，測試在 GitHub 跑。

**驗收條件與 GitHub 測試（HEAD 248cfaf65 全部 QUICK PASS，之後僅 mod 位置調整，另於 b3453cd17 重跑 agent --lib live_reply PASS）:**
- `oh-my-moda-cli d109_` — run 52375355359（10 passed）
- `oh-my-moda-agent d109_` — run 52375689844
- `oh-my-moda-agent --lib live_reply` — run 52376015065；b3453cd17 重跑 run 52378360290
- `oh-my-moda-cli --lib live_reply` — run 52376316952
- `oh-my-moda-cli d111_` — run 52376582955
- `oh-my-moda-cli sa012_output_format` — run 52376991664
- `oh-my-moda-cli d110_api_retry_event` — run 52377317984
- `oh-my-moda-model --lib retry` — run 52377670863

**反證（restart() 還原為 32af32b7e，cli d109_ GitHub run 52377971515）:** `ac35_interactive_restarted_then_restarted` 與 `ac35_long_partial_restarted_not_continuous` FAILED（assert 於 d109_fr168_28_preserve.rs 的 restart 位置斷言）。之後以 `git revert` 還原（514d32a23）。

**未做（範圍外）:** 無。

**暫緩合併:** PR 紀錄的「暫緩合併」行保留，由 lead 跑重現腳本後刪除。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** lead 2026-12-28：互動模式沒有顯示斷線通知，且 AC-168-35～38 的必要測試沒有驗到要求的行為，見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-verify-fail.md。解除條件：修正後重推，lead 讀碼確認後由 lead 刪除本行。
