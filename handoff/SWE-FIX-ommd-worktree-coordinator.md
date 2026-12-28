# 推進器派修前檢查 worktree 是否已有 swe-ommd 在用

**Task ID:** SWE-FIX-ommd-worktree
**From:** lead（wD:pT）
**To:** coordinator
**Priority:** 高。會讓兩個 agent 互相覆蓋未提交的程式碼。

**事件（2026-12-28）：** swe-ommd 正在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262544` 修 D-111，推進器 14:13 又以 `swe-fix-start.sh` 開 swe-20262550，沿用同一個 worktree。兩邊同時修改約 2 小時，也各跑一份完整測試。

**原因：** `/home/ubuntu/Workspace/oh-my-moda/scripts/swe-fix-start.sh` 的兩道去重都看不到 swe-ommd：
- 迴圈只比對 `<ID>-swe-<數字>.md` 與同名分頁；swe-ommd 的分頁名稱是 `swe-ommd`。
- `scripts/py/swe_close.py` 的 `holder()` 明寫略過 swe-ommd。

## 要改的
1. `swe-fix-start.sh` 算出 `wt` 之後、取號之前加檢查，任一成立就輸出 `SWE-FIX SKIP swe-ommd 已在修 <ID>` 並以 0 結束：
   - `docs/coordination/.swe-ommd-session` 的 `cwd=` 等於 `wt` 或在 `wt` 之下，或 `task=` 屬於該 Task ID；而且 swe-ommd 分頁還在。
   - 任何 herdr pane 的 `cwd`／`foreground_cwd` 在 `wt` 之下，且其中有 agent 在執行。這一項也能擋下一般 swe 重複。
   狀態檔讀不到或格式不對時，改看 pane 的 cwd；兩者都查不到才放行。
2. SKIP 時要把退回檔路徑通知 swe-ommd（`pane send-text`），否則退回後沒有人修。同一份退回檔只通知一次。
3. 檢查其他會沿用 worktree 開分頁的腳本，並把第 1 點做成共用函式供它們呼叫。lead 手動 `herdr tab create --cwd <worktree>` 時，也請由 `herdr-prompt-guard.sh` 用同一函式擋下。
4. 測試：swe-ommd 的 cwd 在 `wt`、只有 `task=` 相符、swe-ommd 在別的 worktree（照常開）、狀態檔不存在、一般 swe 已在該 worktree。
5. 同步更新 `reference/automation.md` 與 `reference/roles.md`。

**限制：** swe-ommd 停在別的任務時不可誤擋；檢查要在幾秒內完成（hook 有逾時）。
**Done when:** PR 合入，並貼出上述測試輸出。合入前由 lead 每次派工先手動檢查。

## Reply

### 處理結果（2026-12-28）
**Done：** 此單所列 worktree 佔用檢查已透過 PR #925（`pr/swe-fix-ommd-worktree`，head `4d3586ceb`）實作並重推：
- `scripts/py/wt_in_use.py` 共用 worktree-佔用檢查（rc 0＝佔用、rc 1＝可用），供 `swe-fix-start.sh` 與 `hooks/herdr-prompt-guard.sh` 呼叫；
- `swe-fix-start.sh` 算出 `wt` 之後、取號之前呼叫 `wt_in_use.py`，rc 0 時印 `SWE-FIX SKIP <原因>` 並 exit 0，swe-ommd 佔用時額外以 `swe_fix_notify_ommd.py` 通知其 pane（ dedup 標記 `$COORD/.pump/.swe-fix-ommd-notified-<id>`，同一份退回檔只通知一次）；
- `herdr-prompt-guard.sh` `tab:create` 分支在 `check_slot` 之後呼叫 `check_wt_in_use`，wt-in-use 時 `deny`；
- `scripts/tests/test_wt_in_use.py` 5 OK、bash_lint OK、bash -n OK。
等待 推進器 10b-pr 審查 PR #925 新 head，PASS+auto 後由 platform `pr-merge.sh` 合入；合入前由 lead 每次派工先手動檢查。coordinator 不自行 gh pr merge。